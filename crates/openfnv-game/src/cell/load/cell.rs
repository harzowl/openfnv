//! Loading one exterior cell's terrain and references.

use std::collections::{BTreeSet, HashMap};
use std::sync::Arc;

use bevy::prelude::*;
use openfnv_engine::{ColliderHandle, LandscapeTextures};
use openfnv_formats::FormId;
use openfnv_formats::asset::AssetSource;
use openfnv_formats::esm::{Landscape, LoadOrder, Plugin as EsmPlugin, RecordInfo, Worldspace};
use openfnv_formats::terrain::Terrain;

use super::super::query;
use super::super::target::{CellCoord, CellSpace};
use super::model::{CellCounts, ReferenceFilter, ReferenceSpawn, spawn_reference};
use super::stream::LoadedCell;
use super::terrain::{load_landscape, parse_terrain, spawn_terrain};
use super::{AssetWorld, CellOutput, LoadSources};

/// Parsed cell record lists reused when a cell re-enters the ring.
#[derive(Resource, Default)]
pub(super) struct CellRecordCache {
    by_cell: HashMap<FormId, Arc<[RecordInfo]>>,
}

impl CellRecordCache {
    /// Builds every cell's record list in one pass.
    pub(super) fn build(&mut self, plugin: &EsmPlugin) {
        self.by_cell = query::build_cell_records(plugin)
            .into_iter()
            .map(|(cell, records)| (cell, Arc::from(records)))
            .collect();
    }

    /// Returns a cell's record list, scanning the plugin on a cache miss.
    #[tracing::instrument(level = "debug", skip_all, fields(cell = ?form_id))]
    fn records(&mut self, plugin: &EsmPlugin, form_id: FormId) -> Arc<[RecordInfo]> {
        if let Some(records) = self.by_cell.get(&form_id) {
            return Arc::clone(records);
        }

        let records: Arc<[RecordInfo]> = query::cell_records(plugin, form_id).into();
        self.by_cell.insert(form_id, Arc::clone(&records));

        records
    }
}

/// A cell that is queued or partially spawned.
pub(super) enum PendingCell {
    /// The cell is located but has no entities yet.
    Waiting {
        /// The located cell.
        cell: query::LocatedCell,
    },

    /// Terrain is spawned and references are being processed.
    Spawning {
        /// The incremental spawn state.
        cell: SpawningCell,
    },
}

impl PendingCell {
    /// Returns the editor ID for the overlay.
    pub(super) fn editor_id(&self) -> Option<&str> {
        match self {
            Self::Waiting { cell } => cell.editor_id.as_deref(),
            Self::Spawning { cell } => cell.editor_id.as_deref(),
        }
    }

    /// Returns the loaded cell when entities exist, or `None` while waiting.
    pub(super) fn into_loaded(self) -> Option<LoadedCell> {
        match self {
            Self::Waiting { .. } => None,
            Self::Spawning { cell } => Some(cell.finish().1),
        }
    }
}

/// One cell's incremental spawn state.
pub(super) struct SpawningCell {
    /// Root entity for terrain and temporary references.
    pub(super) root: Entity,

    /// Temporary colliders spawned so far.
    pub(super) colliders: Vec<ColliderHandle>,

    /// Landscape textures this cell contributed.
    pub(super) textures: BTreeSet<FormId>,

    /// Editor ID for the overlay.
    pub(super) editor_id: Option<String>,

    /// Records still to visit.
    records: Arc<[RecordInfo]>,

    /// Next record index.
    next: usize,

    /// Counts produced so far.
    counts: CellCounts,

    /// Parent for persistent references.
    persistent_root: Entity,
}

impl SpawningCell {
    /// Spawns at most one reference and returns whether work was available.
    pub(super) fn spawn_next_reference(
        &mut self,
        commands: &mut Commands,
        sources: &LoadSources<'_>,
        output: &mut CellOutput,
        assets: &mut AssetWorld,
        persistent_seen: &mut BTreeSet<FormId>,
    ) -> bool {
        while let Some(info) = self.records.get(self.next).copied() {
            self.next += 1;

            let Some(reference) = query::parse_reference(sources.plugin, &info) else {
                continue;
            };

            if let Some(teleport) = reference.teleport {
                match query::teleport_destination(sources.order, sources.plugin, &teleport) {
                    Some(destination) => tracing::info!(
                        reference = ?reference.form_id,
                        cell = ?destination.cell.editor_id,
                        "teleport destination resolved"
                    ),
                    None => tracing::warn!(
                        reference = ?reference.form_id,
                        door = ?teleport.door,
                        "teleport destination could not be resolved"
                    ),
                }
            }

            let persistent = reference.flags.is_persistent();
            let filter = if persistent {
                ReferenceFilter::Persistent
            } else {
                ReferenceFilter::Temporary
            };
            let parent = if persistent {
                self.persistent_root
            } else {
                self.root
            };
            let spawn = ReferenceSpawn {
                sources,
                filter,
                parent,
            };
            let mut ignored = Vec::new();
            let colliders = if persistent {
                &mut ignored
            } else {
                &mut self.colliders
            };
            let counts = spawn_reference(
                commands,
                output,
                assets,
                &reference,
                colliders,
                persistent_seen,
                spawn,
            );
            self.counts.static_references += counts.static_references;
            self.counts.colliders += counts.colliders;

            return true;
        }

        false
    }

    /// Returns whether every record has been visited.
    pub(super) fn done(&self) -> bool {
        self.next >= self.records.len()
    }

    /// Finishes the cell and returns its counts and loaded state.
    pub(super) fn finish(self) -> (CellCounts, LoadedCell) {
        let loaded = LoadedCell {
            root: self.root,
            colliders: self.colliders,
            textures: self.textures,
            editor_id: self.editor_id,
        };

        (self.counts, loaded)
    }
}

/// The parent and dedup set used while spawning persistent references.
pub(super) struct PersistentRefs<'a> {
    /// Parent entity for persistent references.
    pub(super) root: Entity,

    /// Persistent references already spawned.
    pub(super) seen: &'a mut BTreeSet<FormId>,
}

/// Loads one cell's terrain and static references.
#[tracing::instrument(
    level = "debug",
    skip_all,
    fields(space = ?cell.space)
)]
pub(super) fn load_cell(
    commands: &mut Commands,
    sources: &LoadSources<'_>,
    cell: &query::LocatedCell,
    worldspace: Option<&Worldspace>,
    output: &mut CellOutput,
    assets: &mut AssetWorld,
    persistent: PersistentRefs<'_>,
) -> (Option<Terrain>, CellCounts, LoadedCell) {
    let (terrain, mut pending) = prepare_cell(
        commands,
        sources,
        cell,
        worldspace,
        persistent.root,
        output,
        assets,
    );

    while pending.spawn_next_reference(commands, sources, output, assets, persistent.seen) {}

    let (counts, loaded) = pending.finish();

    (terrain, counts, loaded)
}

/// Creates a cell's root, terrain, and record list without spawning its models.
#[tracing::instrument(
    level = "debug",
    skip_all,
    fields(space = ?cell.space)
)]
pub(super) fn prepare_cell(
    commands: &mut Commands,
    sources: &LoadSources<'_>,
    cell: &query::LocatedCell,
    worldspace: Option<&Worldspace>,
    persistent_root: Entity,
    output: &mut CellOutput,
    assets: &mut AssetWorld,
) -> (Option<Terrain>, SpawningCell) {
    let root = commands
        .spawn((Transform::default(), Visibility::Inherited))
        .id();
    let records = output.records.records(sources.plugin, cell.form_id);
    let (terrain, textures, colliders) =
        prepare_terrain(commands, sources, cell, &records, output, assets, root);

    super::water::spawn(
        commands,
        assets,
        sources,
        cell,
        &records,
        super::water::WaterContext {
            terrain: terrain.as_ref(),
            worldspace,
        },
        root,
    );

    let pending = SpawningCell {
        root,
        colliders,
        textures,
        editor_id: cell.editor_id.clone(),
        records,
        next: 0,
        counts: CellCounts::default(),
        persistent_root,
    };

    (terrain, pending)
}

/// Prepares the cell's terrain and initial collider set.
fn prepare_terrain(
    commands: &mut Commands,
    sources: &LoadSources<'_>,
    cell: &query::LocatedCell,
    records: &[RecordInfo],
    output: &mut CellOutput,
    assets: &mut AssetWorld,
    root: Entity,
) -> (
    Option<Terrain>,
    BTreeSet<FormId>,
    Vec<openfnv_engine::ColliderHandle>,
) {
    if let CellSpace::Exterior { coord } = cell.space {
        let (terrain, textures) = load_cell_landscape(
            sources.plugin,
            sources.order,
            records,
            &mut output.textures,
            coord,
        );
        let colliders = spawn_cell_terrain(
            commands,
            output,
            assets,
            sources.source,
            terrain.as_ref(),
            coord,
            root,
        )
        .into_iter()
        .collect();

        (terrain, textures, colliders)
    } else {
        (None, BTreeSet::new(), Vec::new())
    }
}

/// Loads a cell's landscape, terrain, and texture set.
fn load_cell_landscape(
    plugin: &EsmPlugin,
    order: &LoadOrder,
    records: &[RecordInfo],
    textures: &mut LandscapeTextures,
    coord: CellCoord,
) -> (Option<Terrain>, BTreeSet<FormId>) {
    let landscape = load_landscape(plugin, order, records, textures, coord);
    let terrain = landscape.as_ref().and_then(parse_terrain);
    let ids = landscape
        .as_ref()
        .map(landscape_textures)
        .unwrap_or_default();

    (terrain, ids)
}

/// Spawns a cell's terrain and returns its collider.
fn spawn_cell_terrain(
    commands: &mut Commands,
    output: &mut CellOutput,
    assets: &mut AssetWorld,
    source: &AssetSource,
    terrain: Option<&Terrain>,
    coord: CellCoord,
    root: Entity,
) -> Option<ColliderHandle> {
    let terrain = terrain?;

    spawn_terrain(commands, output, assets, source, terrain, coord, root)
}

/// Collects the landscape texture FormIDs one cell uses.
fn landscape_textures(landscape: &Landscape) -> BTreeSet<FormId> {
    let base = landscape.base_textures.iter().map(|layer| layer.texture);
    let alpha = landscape
        .alpha_layers
        .iter()
        .map(|layer| layer.texture.texture);

    base.chain(alpha).collect()
}
