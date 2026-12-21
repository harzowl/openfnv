//! Lazy per-cell payload loading over an eagerly indexed world.
//!
//! Form headers, load order, FormID resolution, shared components and cell
//! metadata stay eager. Each cell's `LAND` terrain and `REFR` placements are
//! recorded as compact record ranges and decoded only when the cell enters a
//! requested window.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use openfnv_core::FormId;
use openfnv_data::{Landscape, Reference as ReferenceData, ScriptReference};
use openfnv_formats_esm::{PluginLibrary, RecordInfo};
use openfnv_world::{CellHandle, World};

use crate::LoadStats;
use crate::error::Result;

mod load;
mod worker;

/// Maximum cells materialised by one window request before the loader warns.
const WINDOW_LOAD_WARN_CELLS: usize = 256;

pub use worker::DeferredCellWorker;

/// One deferred cell payload record and its plugin source location.
#[derive(Debug, Clone, Copy)]
pub(super) struct DeferredRecord {
    /// Load-order index of the plugin that owns this record.
    plugin: usize,

    /// Indexed header and byte range needed to read the record again.
    info: RecordInfo,

    /// Decode path selected by the record kind.
    kind: DeferredKind,

    /// Resolved owning cell FormID.
    cell: FormId,

    /// Resolved record FormID.
    form: FormId,
}

/// Kind of payload deferred until its cell is needed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DeferredKind {
    /// A `LAND` terrain record.
    Landscape,

    /// A placed `REFR` record.
    Reference,
}

/// One decoded deferred payload ready to apply to the world.
pub(super) enum DecodedPayload {
    /// A decoded landscape for one cell.
    Landscape {
        /// Owning cell FormID.
        cell: FormId,

        /// Decoded and resolved landscape data.
        data: Landscape,
    },

    /// A decoded reference placement for one cell.
    Reference {
        /// Load-order plugin index for origin filtering is resolved on apply.
        plugin: usize,

        /// Owning cell FormID.
        cell: FormId,

        /// Resolved reference FormID.
        form: FormId,

        /// Decoded and resolved reference data.
        data: ReferenceData,
    },
}

/// Decoded records and counts staged before applying one cell batch.
#[derive(Default)]
pub(super) struct DecodedBatch {
    /// Payloads in load order.
    pub(super) payloads: Vec<DecodedPayload>,

    /// Placed references ready to count after commit.
    pub(super) references: usize,

    /// Placed landscapes ready to count after commit.
    pub(super) landscapes: usize,

    /// Corrupt landscapes skipped during decode or apply.
    pub(super) skipped_landscapes: usize,

    /// References skipped during decode or apply.
    pub(super) skipped_references: usize,
}

/// Deferred cell store paired with the counts from eager library indexing.
pub struct DeferredLoad {
    /// Cell payload store used to materialise windows after startup.
    pub cells: DeferredCells,

    /// Counts accumulated while indexing forms, components and references.
    pub stats: LoadStats,
}

/// Lazy cell payload source paired with an eagerly discovered [`World`].
pub struct DeferredCells {
    /// Header-validated plugin library used to reopen record ranges on demand.
    library: Arc<PluginLibrary>,

    /// Deferred records in plugin and file order.
    records: Vec<DeferredRecord>,

    /// Deferred record indices grouped by owning cell FormID.
    by_cell: HashMap<FormId, Vec<usize>>,

    /// Latest deferred reference record for each resolved reference FormID.
    latest_references: HashMap<FormId, usize>,

    /// Plugin index that first introduced each form header, preserving eager
    /// base/cell availability checks when a cell is loaded later.
    form_origins: HashMap<FormId, usize>,

    /// Cells whose deferred payload has already been materialised.
    loaded_cells: HashSet<FormId>,

    /// Cells holding persistent-child references for a worldspace.
    persistent_cells: HashSet<FormId>,

    /// Counts accumulated as cells are materialised.
    stats: LoadStats,
}

impl DeferredCells {
    /// Starts a deferred cell store over a validated plugin library.
    pub(crate) fn new(library: PluginLibrary) -> Self {
        Self {
            library: Arc::new(library),
            records: Vec::new(),
            by_cell: HashMap::new(),
            latest_references: HashMap::new(),
            form_origins: HashMap::new(),
            loaded_cells: HashSet::new(),
            persistent_cells: HashSet::new(),
            stats: LoadStats::default(),
        }
    }

    /// Returns the plugin library used to open deferred record ranges.
    pub(crate) fn library(&self) -> &PluginLibrary {
        &self.library
    }

    /// Returns a shared handle to the plugin library.
    pub(super) fn library_handle(&self) -> Arc<PluginLibrary> {
        Arc::clone(&self.library)
    }

    /// Records the first plugin that introduced a form header.
    pub(crate) fn note_form(&mut self, id: FormId, plugin: usize) {
        self.form_origins.entry(id).or_insert(plugin);
    }

    /// Queues one landscape record for its owning cell.
    pub(crate) fn record_landscape(
        &mut self,
        plugin: usize,
        info: RecordInfo,
        cell: FormId,
        form: FormId,
    ) {
        self.push_record(DeferredRecord {
            plugin,
            info,
            kind: DeferredKind::Landscape,
            cell,
            form,
        });
    }

    /// Queues one reference placement and marks it as the latest override.
    pub(crate) fn record_reference(
        &mut self,
        plugin: usize,
        info: RecordInfo,
        cell: FormId,
        form: FormId,
        persistent: bool,
    ) {
        if persistent {
            self.persistent_cells.insert(cell);
        }

        let index = self.push_record(DeferredRecord {
            plugin,
            info,
            kind: DeferredKind::Reference,
            cell,
            form,
        });
        self.latest_references.insert(form, index);
    }

    /// Appends one deferred record and indexes it by owning cell.
    fn push_record(&mut self, record: DeferredRecord) -> usize {
        let index = self.records.len();
        let cell = record.cell;
        self.records.push(record);
        self.by_cell.entry(cell).or_default().push(index);

        index
    }

    /// Returns the number of deferred records still waiting for a cell load.
    #[must_use]
    pub fn pending_records(&self) -> usize {
        self.records
            .iter()
            .filter(|record| !self.loaded_cells.contains(&record.cell))
            .count()
    }

    /// Returns counts accumulated by materialised cell payloads.
    #[must_use]
    pub const fn stats(&self) -> LoadStats {
        self.stats
    }

    /// Returns how many cells have had their payload materialised.
    #[must_use]
    pub fn loaded_cell_count(&self) -> usize {
        self.loaded_cells.len()
    }

    /// Returns the owning cell FormID of the latest deferred reference record.
    ///
    /// Load-door lookup uses this to materialise a destination cell before
    /// resolving the destination reference.
    #[must_use]
    pub fn reference_cell(&self, reference: FormId) -> Option<FormId> {
        let index = *self.latest_references.get(&reference)?;

        self.records.get(index).map(|record| record.cell)
    }

    /// Materialises every unloaded cell needed by a window around `center`.
    ///
    /// Exterior windows also load gridless persistent cells in the same
    /// worldspace because their references can sit anywhere in the window.
    pub fn ensure_window(
        &mut self,
        world: &mut World,
        center: CellHandle,
        radius: i32,
    ) -> Result<LoadStats> {
        let _span =
            tracing::debug_span!("load_cell_window", cells = tracing::field::Empty).entered();
        let wanted = self.wanted_cells(world, center, radius);

        self.ensure_cells(world, wanted)
    }

    /// Collects the unloaded cells needed by one window around `center`.
    ///
    /// Exterior windows also include the west, south and south-west neighbour
    /// cells of every window cell so terrain layer blending can read boundary
    /// owners before a cell chunk is built. Without those neighbours, crossing
    /// into new cells would change an already-visible cell's boundary digest
    /// and rebuild nearby chunks.
    pub(super) fn wanted_cells(
        &self,
        world: &World,
        center: CellHandle,
        radius: i32,
    ) -> HashSet<FormId> {
        let mut wanted = HashSet::new();

        for handle in world.cells_around(center, radius) {
            let Some(cell) = world.cell(handle) else {
                continue;
            };
            let Some(id) = world.form_data(cell.form()).map(openfnv_world::Form::id) else {
                continue;
            };

            wanted.insert(id);

            let (Some(worldspace), Some(grid)) = (cell.worldspace(), cell.grid()) else {
                continue;
            };

            for (offset_x, offset_y) in [(-1, 0), (0, -1), (-1, -1)] {
                let Some(neighbor) =
                    world.cell_in_grid(worldspace, grid.x + offset_x, grid.y + offset_y)
                else {
                    continue;
                };
                let Some(neighbor_id) = world
                    .cell(neighbor)
                    .and_then(|cell| world.form_data(cell.form()))
                    .map(openfnv_world::Form::id)
                else {
                    continue;
                };

                wanted.insert(neighbor_id);
            }
        }

        if let Some(worldspace) = world.cell(center).and_then(|cell| cell.worldspace()) {
            for entry in world.cells() {
                let cell = entry.cell;

                if cell.worldspace() != Some(worldspace) {
                    continue;
                }

                let Some(id) = world.form_data(cell.form()).map(openfnv_world::Form::id) else {
                    continue;
                };

                if cell.grid().is_none() || self.persistent_cells.contains(&id) {
                    wanted.insert(id);
                }
            }
        }

        if wanted.len() > WINDOW_LOAD_WARN_CELLS {
            tracing::warn!(
                cells = wanted.len(),
                radius,
                "cell window exceeds expected bounded size"
            );
        }

        wanted
    }

    /// Copies pending records for wanted cells without loading their payloads.
    pub(super) fn pending_records_for(&self, wanted: &HashSet<FormId>) -> Vec<DeferredRecord> {
        let mut pending = Vec::new();

        for (index, record) in self.records.iter().enumerate() {
            if !wanted.contains(&record.cell) || self.loaded_cells.contains(&record.cell) {
                continue;
            }

            if record.kind == DeferredKind::Reference
                && self.latest_references.get(&record.form) != Some(&index)
            {
                continue;
            }

            pending.push(*record);
        }

        pending
    }

    /// Marks loaded cells after their batch has been applied successfully.
    pub(super) fn mark_loaded(&mut self, wanted: &HashSet<FormId>) {
        for cell in wanted {
            if self.by_cell.contains_key(cell) {
                self.loaded_cells.insert(*cell);
            }
        }
    }

    /// Materialises payloads for cells named by active quest script references.
    ///
    /// Only scripts attached to start-game-enabled quests are screened, so a
    /// reference an enabled script can enable or move resolves even when its
    /// cell is outside the player window without eagerly loading every script
    /// in the load order.
    pub fn preload_script_references(&mut self, world: &mut World) -> Result<()> {
        let mut forms = Vec::new();

        for entry in world.start_game_scripts() {
            let script = entry.script;

            for reference in &script.references {
                if let ScriptReference::Form { form } = reference {
                    forms.push(*form);
                }
            }
        }

        self.ensure_reference_cells(world, &forms)
    }

    /// Materialises cells holding far-side door references needed by entry spawn.
    ///
    /// Exterior entry selection follows a load door from the loaded window or
    /// persistent references into its linked cell, which is often an interior
    /// outside the window. Only those linked target cells are loaded; script
    /// preloading stays limited to start-game-enabled quests.
    pub fn preload_spawn_references(
        &mut self,
        world: &mut World,
        center: CellHandle,
    ) -> Result<()> {
        let targets = world.entry_spawn_door_targets(center);

        self.ensure_reference_cells(world, &targets)
    }

    /// Materialises the deferred cells owning a set of referenced forms.
    fn ensure_reference_cells(&mut self, world: &mut World, forms: &[FormId]) -> Result<()> {
        let wanted: HashSet<FormId> = forms
            .iter()
            .filter_map(|id| self.reference_cell(*id))
            .collect();

        if wanted.is_empty() {
            return Ok(());
        }

        self.ensure_cells(world, wanted).map(|_| ())
    }

    /// Loads every unloaded cell in one requested FormID set.
    fn ensure_cells(&mut self, world: &mut World, wanted: HashSet<FormId>) -> Result<LoadStats> {
        let span = tracing::trace_span!(
            "load_cell_payload",
            cells = tracing::field::Empty,
            loaded_cells = tracing::field::Empty,
            pending_records = tracing::field::Empty
        );
        let _enter = span.enter();
        let pending: Vec<usize> = self
            .records
            .iter()
            .enumerate()
            .filter(|(_, record)| {
                wanted.contains(&record.cell) && !self.loaded_cells.contains(&record.cell)
            })
            .map(|(index, _)| index)
            .collect();
        span.record("cells", pending.len());

        let batch = self.decode_records(&pending)?;
        self.apply_decoded(world, batch)?;
        self.mark_loaded(&wanted);

        span.record("loaded_cells", self.loaded_cells.len());
        span.record("pending_records", self.pending_records());

        Ok(self.stats)
    }
}
