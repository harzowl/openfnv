//! Loading one exterior cell's terrain and references.

use std::collections::{BTreeSet, HashMap};
use std::sync::Arc;

use bevy::prelude::*;
use openfnv_engine::{ColliderHandle, LandscapeTextures, TerrainMaterial};
use openfnv_formats::FormId;
use openfnv_formats::esm::{Landscape, LoadOrder, Plugin as EsmPlugin, RecordInfo, Worldspace};
use openfnv_formats::terrain::Terrain;

use super::super::query;
use super::super::target::{CellCoord, CellSpace};
use super::loaded::LoadedCell;
use super::model::{CellCounts, ReferenceFilter, ReferenceSpawn, spawn_reference};
use super::terrain::{TerrainSpawn, load_landscape, parse_terrain, spawn_terrain};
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

    /// Landscape materials owned by this cell.
    pub(super) terrain_materials: Vec<Handle<TerrainMaterial>>,

    /// Weight textures owned by this cell's landscape materials.
    pub(super) terrain_weights: Vec<Handle<Image>>,

    /// Editor ID for the overlay.
    pub(super) editor_id: Option<String>,

    /// Whether the cell's encounter zone vetoes resets.
    pub(super) never_reset: bool,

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
            terrain_materials: self.terrain_materials,
            terrain_weights: self.terrain_weights,
            editor_id: self.editor_id,
            never_reset: self.never_reset,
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
        .spawn((Transform::default(), Visibility::Hidden))
        .id();
    let records = output.records.records(sources.plugin, cell.form_id);
    let prepared = prepare_terrain(
        commands,
        sources,
        cell,
        TerrainInput {
            worldspace,
            records: &records,
        },
        output,
        assets,
        root,
    );
    super::water::spawn(
        commands,
        assets,
        sources,
        cell,
        &records,
        super::water::WaterContext {
            terrain: prepared.terrain.as_ref(),
            worldspace,
        },
        root,
    );

    let pending = SpawningCell {
        root,
        colliders: prepared.colliders,
        textures: prepared.textures,
        terrain_materials: prepared.materials,
        terrain_weights: prepared.weights,
        editor_id: cell.editor_id.clone(),
        never_reset: cell_never_reset(sources, cell),
        records,
        next: 0,
        counts: CellCounts::default(),
        persistent_root,
    };

    (prepared.terrain, pending)
}

/// Returns whether the cell's encounter zone vetoes resets.
fn cell_never_reset(sources: &LoadSources<'_>, cell: &query::LocatedCell) -> bool {
    let Some(zone) = cell.encounter_zone else {
        return false;
    };
    let Some((plugin, id)) = query::resolve_record(sources.order, sources.plugin, zone) else {
        return false;
    };

    match plugin.record(id) {
        Ok(Some(openfnv_formats::esm::Record::EncounterZone { encounter_zone })) => {
            encounter_zone.never_resets()
        }
        _ => false,
    }
}

/// Inputs for preparing one cell's terrain.
struct TerrainInput<'a> {
    /// Worldspace supplying the default land height.
    worldspace: Option<&'a Worldspace>,

    /// Cell records searched for `LAND`.
    records: &'a [RecordInfo],
}

/// Terrain, textures, colliders, and owned assets for one cell.
struct PreparedTerrain {
    /// Decoded or default-height terrain.
    terrain: Option<Terrain>,

    /// Landscape texture FormIDs contributed by the cell.
    textures: BTreeSet<FormId>,

    /// Terrain collider handle.
    colliders: Vec<ColliderHandle>,

    /// Landscape materials owned by the cell.
    materials: Vec<Handle<TerrainMaterial>>,

    /// Weight textures owned by the cell.
    weights: Vec<Handle<Image>>,
}

/// Fallback land height when the worldspace has no `DNAM`.
const DEFAULT_LAND_HEIGHT: f32 = -2048.0;

/// Prepares the cell's terrain and initial collider set.
fn prepare_terrain(
    commands: &mut Commands,
    sources: &LoadSources<'_>,
    cell: &query::LocatedCell,
    input: TerrainInput<'_>,
    output: &mut CellOutput,
    assets: &mut AssetWorld,
    root: Entity,
) -> PreparedTerrain {
    if let CellSpace::Exterior { coord } = cell.space {
        let (terrain, textures) = load_cell_landscape(
            sources.plugin,
            sources.order,
            input.records,
            &mut output.textures,
            coord,
            input.worldspace,
        );
        let mut materials = Vec::new();
        let mut weights = Vec::new();
        let collider = terrain.as_ref().and_then(|terrain| {
            spawn_terrain(
                commands,
                output,
                assets,
                sources.source,
                TerrainSpawn {
                    terrain,
                    coord,
                    hidden_quadrants: cell.hidden_quadrants,
                    parent: root,
                    materials: &mut materials,
                    weights: &mut weights,
                },
            )
        });
        let colliders = collider.into_iter().collect();

        PreparedTerrain {
            terrain,
            textures,
            colliders,
            materials,
            weights,
        }
    } else {
        PreparedTerrain {
            terrain: None,
            textures: BTreeSet::new(),
            colliders: Vec::new(),
            materials: Vec::new(),
            weights: Vec::new(),
        }
    }
}

/// Loads a cell's landscape and terrain, falling back to a flat patch.
fn load_cell_landscape(
    plugin: &EsmPlugin,
    order: &LoadOrder,
    records: &[RecordInfo],
    textures: &mut LandscapeTextures,
    coord: CellCoord,
    worldspace: Option<&Worldspace>,
) -> (Option<Terrain>, BTreeSet<FormId>) {
    let landscape = load_landscape(plugin, order, records, textures, coord);
    let default_height = worldspace
        .and_then(|worldspace| worldspace.default_land_height)
        .unwrap_or(DEFAULT_LAND_HEIGHT);
    let terrain = landscape
        .as_ref()
        .and_then(parse_terrain)
        .filter(|terrain| terrain.heights.is_some())
        .or_else(|| Some(Terrain::flat(default_height)));
    let ids = landscape
        .as_ref()
        .map(landscape_textures)
        .unwrap_or_default();

    (terrain, ids)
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
