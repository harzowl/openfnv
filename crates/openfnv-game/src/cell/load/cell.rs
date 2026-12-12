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
use super::model::CellCounts;
use super::terrain::{TerrainSpawn, load_landscape, parse_terrain, spawn_terrain};
use super::{AssetWorld, CellOutput, LoadSources};

mod spawning;

pub(super) use spawning::{PendingCell, SpawnState, SpawningCell};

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
    pub(super) fn records(&mut self, plugin: &EsmPlugin, form_id: FormId) -> Arc<[RecordInfo]> {
        if let Some(records) = self.by_cell.get(&form_id) {
            return Arc::clone(records);
        }

        let records: Arc<[RecordInfo]> = query::cell_records(plugin, form_id).into();
        self.by_cell.insert(form_id, Arc::clone(&records));

        records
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

    let mut spawn = SpawnState::new(sources, output, assets, persistent.seen);

    while pending.spawn_next_reference(commands, &mut spawn, None) {}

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

    build_spawning_cell(root, prepared, records, cell, sources, persistent_root)
}

/// Builds the incremental spawn state around one prepared cell.
fn build_spawning_cell(
    root: Entity,
    prepared: PreparedTerrain,
    records: Arc<[RecordInfo]>,
    cell: &query::LocatedCell,
    sources: &LoadSources<'_>,
    persistent_root: Entity,
) -> (Option<Terrain>, SpawningCell) {
    let PreparedTerrain {
        terrain,
        textures,
        colliders,
        materials,
        weights,
    } = prepared;

    let pending = SpawningCell {
        root,
        colliders,
        textures,
        terrain_materials: materials,
        terrain_weights: weights,
        editor_id: cell.editor_id.clone(),
        never_reset: cell_never_reset(sources, cell),
        records,
        next: 0,
        deferred: Vec::new(),
        counts: CellCounts::default(),
        persistent_root,
    };

    (terrain, pending)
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
pub(super) const DEFAULT_LAND_HEIGHT: f32 = -2048.0;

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
