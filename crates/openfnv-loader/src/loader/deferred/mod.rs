//! Lazy per-cell payload loading over an eagerly indexed world.
//!
//! Form headers, load order, FormID resolution, shared components and cell
//! metadata stay eager. Each cell's `LAND` terrain and `REFR` placements are
//! recorded as compact record ranges and decoded only when the cell enters a
//! requested window.

use std::collections::{HashMap, HashSet};

use openfnv_core::FormId;
use openfnv_data::{RecordKind, ScriptReference};
use openfnv_formats_esm::{PluginLibrary, RecordInfo};
use openfnv_world::{CellHandle, World};

use crate::LoadStats;
use crate::error::Result;

mod load;

/// Maximum cells materialised by one window request before the loader warns.
const WINDOW_LOAD_WARN_CELLS: usize = 256;

/// One deferred cell payload record and its plugin source location.
struct DeferredRecord {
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

/// Result of decoding one deferred payload record.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum RecordOutcome {
    /// The record attached terrain or a reference.
    Placed,

    /// A corrupt landscape was skipped and counted.
    SkippedLandscape,

    /// A reference without a usable base or transform was skipped and counted.
    SkippedReference,
}

/// Lazy cell payload source paired with an eagerly discovered [`World`].
pub struct DeferredCells {
    /// Header-validated plugin library used to reopen record ranges on demand.
    library: PluginLibrary,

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
            library,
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
    pub(crate) const fn library(&self) -> &PluginLibrary {
        &self.library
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
        let mut wanted = HashSet::new();

        for handle in world.cells_around(center, radius) {
            if let Some(id) = world
                .cell(handle)
                .and_then(|cell| world.form_data(cell.form()))
                .map(openfnv_world::Form::id)
            {
                wanted.insert(id);
            }
        }

        if let Some(worldspace) = world.cell(center).and_then(|cell| cell.worldspace()) {
            for (_, cell) in world.cells() {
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

        self.ensure_cells(world, wanted)
    }

    /// Materialises payloads for cells named by active script form references.
    ///
    /// Script screening is eager, so references an enabled script can enable
    /// or move must resolve even when their cell is outside the player window.
    pub fn preload_script_references(&mut self, world: &mut World) -> Result<()> {
        let mut forms = Vec::new();

        for (handle, form) in world.forms() {
            if form.kind() != RecordKind::Script {
                continue;
            }

            let Some(script) = world.script_data(handle) else {
                continue;
            };

            for reference in &script.references {
                if let ScriptReference::Form { form } = reference {
                    forms.push(*form);
                }
            }
        }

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
        self.load_records(world, &pending)?;

        for cell in wanted {
            if self.by_cell.contains_key(&cell) {
                self.loaded_cells.insert(cell);
            }
        }

        span.record("loaded_cells", self.loaded_cells.len());
        span.record("pending_records", self.pending_records());

        Ok(self.stats)
    }
}
