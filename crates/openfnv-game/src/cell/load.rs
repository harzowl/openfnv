//! The startup system that loads and spawns the target cell.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use openfnv_engine::{
    AssetConversion, AssetSourceResource, CellOverlay, GamePhysics, LandscapeTextures,
    RenderPlaceholder, SkyWeather, TerrainMaterial,
};
use openfnv_formats::esm::{LoadOrder, Plugin as EsmPlugin, Worldspace};
use openfnv_formats::{asset::AssetSource, terrain::Terrain};
use tracing::{info, warn};

mod cell;
mod fade;
mod loaded;
mod lod;
mod lod_stream;
mod model;
mod model_spawn;
mod overlay;
mod region;
mod ring;
mod startup;
mod state;
mod stream;
mod terrain;
mod transition;
mod water;
mod weather;

use cell::{CellRecordCache, PersistentRefs, load_cell};
use model::{CellCounts, NifCache};
pub(crate) use model_spawn::ModelSpawner;
pub(crate) use query::resolve_record;
use ring::RingCounts;
pub use ring::{CellRingSettings, DEFAULT_RADIUS, MAX_RADIUS};
use stream::{CellRingState, find_ring_cell, stream_cell_ring};

use super::PluginLoadOrder;
use super::query;
use super::spawn_point::{place_interior_spawn, place_spawn};
use super::target::{CellCoord, CellSpace, CellTarget};
use crate::{MovementConfig, PlayerSpawn};

/// Registers the target-cell loader.
pub struct CellLoaderPlugin;

impl Plugin for CellLoaderPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<CellTarget>()
            .init_resource::<AssetConversion>()
            .init_resource::<LandscapeTextures>()
            .init_resource::<NifCache>()
            .init_resource::<CellRecordCache>()
            .init_resource::<CellRingState>()
            .init_resource::<ring::CellRingSettings>()
            .init_resource::<SkyWeather>()
            .init_resource::<region::RegionCatalog>()
            .init_resource::<region::RegionState>()
            .init_resource::<lod::LodPending>()
            .init_resource::<lod::LodTransition>()
            .add_message::<crate::doors::DoorActivation>()
            .add_message::<crate::CellReloadRequest>()
            .add_systems(
                PreStartup,
                load_target_cell.run_if(super::render_assets_available),
            )
            .add_systems(
                Update,
                (
                    transition::reload_cells,
                    transition::activate_doors,
                    stream_cell_ring,
                    fade::start_cell_leaving,
                    fade::persist_containers,
                    fade::fade_cells,
                    lod_stream::refresh,
                    lod_stream::pump,
                    lod_stream::fade_lod,
                )
                    .chain()
                    .run_if(super::render_assets_available),
            )
            .add_systems(
                Update,
                region::update.run_if(super::render_assets_available),
            )
            .add_systems(PostStartup, remove_placeholders_after_load);
    }
}

/// Inputs that identify the target and its plugin data.
#[derive(SystemParam)]
struct CellInput<'w> {
    target: Res<'w, CellTarget>,

    /// The validated plugin load order.
    order: Option<Res<'w, PluginLoadOrder>>,

    /// The synchronous asset source.
    source: Option<Res<'w, AssetSourceResource>>,

    ring: Res<'w, CellRingSettings>,
}

/// Resources the loader writes.
#[derive(SystemParam)]
struct CellOutput<'w> {
    /// Shared mesh, material, and image conversion caches.
    conversion: ResMut<'w, AssetConversion>,

    /// Resolved `LTEX` paths for terrain materials.
    textures: ResMut<'w, LandscapeTextures>,

    /// Parsed NIF files shared by placed instances.
    nif: ResMut<'w, NifCache>,

    /// Cached record lists keyed by cell.
    records: ResMut<'w, CellRecordCache>,

    /// Static collision world.
    physics: ResMut<'w, GamePhysics>,

    /// Where the player capsule spawns.
    spawn: ResMut<'w, PlayerSpawn>,

    /// Capsule dimensions used by the spawn height.
    movement: Res<'w, MovementConfig>,
}

struct LoadSources<'a> {
    plugin: &'a EsmPlugin,

    /// The validated load order.
    order: &'a LoadOrder,

    /// The synchronous asset source.
    source: &'a AssetSource,
}

impl<'a> LoadSources<'a> {
    /// Builds the sources for a normal world cell.
    pub(super) fn new(
        plugin: &'a EsmPlugin,
        order: &'a LoadOrder,
        source: &'a AssetSource,
    ) -> Self {
        Self {
            plugin,
            order,
            source,
        }
    }
}

#[derive(SystemParam)]
struct AssetWorld<'w> {
    /// Mesh assets.
    meshes: ResMut<'w, Assets<Mesh>>,

    /// Material assets.
    materials: ResMut<'w, Assets<StandardMaterial>>,

    /// Landscape material assets.
    terrain_materials: ResMut<'w, Assets<TerrainMaterial>>,

    /// Image assets.
    images: ResMut<'w, Assets<Image>>,
}

fn ring_sources<'a>(input: &'a CellInput<'_>) -> Option<LoadSources<'a>> {
    lod_stream::sources_for(input).map(|(sources, _, _)| sources)
}

/// Loads the configured cell once, before the player spawns.
fn load_target_cell(
    mut commands: Commands,
    input: CellInput,
    mut output: CellOutput,
    mut assets: AssetWorld,
    mut sky: ResMut<SkyWeather>,
    mut lod_pending: ResMut<lod::LodPending>,
) {
    let Some(sources) = ring_sources(&input) else {
        warn!("cell loader needs a plugin load order and an asset source");
        return;
    };
    let Some(cell) = startup::locate_cell(sources.plugin, &input.target) else {
        return;
    };
    let worldspace = startup::target_worldspace(sources.plugin, &input.target);
    weather::apply_for_cell(&sources, &cell, worldspace.as_ref(), &mut sky);
    commands.insert_resource(region::RegionCatalog::build(
        sources.order,
        sources.plugin,
        worldspace.as_ref(),
    ));

    let (state, target_terrain, target_counts, ring) = startup::initial_state(
        &mut commands,
        &sources,
        &cell,
        &mut output,
        &mut assets,
        startup::InitialRing {
            worldspace: worldspace.as_ref(),
            pending: &mut lod_pending,
            radius: input.ring.radius.clamp(1, ring::MAX_RADIUS),
        },
    );
    commands.insert_resource(state);
    info!(
        textures = output.textures.len(),
        "landscape textures resolved"
    );

    let marker = startup::interior_spawn_marker(&sources, &cell);
    finish_cell(
        &mut commands,
        &mut output,
        &target_terrain,
        &cell,
        target_counts,
        ring,
        marker,
    );
}

/// Loads the target as an interior cell or an exterior ring.
fn load_dispatch(
    commands: &mut Commands,
    sources: &LoadSources<'_>,
    located: &query::LocatedCell,
    state: &mut CellRingState,
    space: Option<&Worldspace>,
    output: &mut CellOutput,
    assets: &mut AssetWorld,
) -> (Option<Terrain>, CellCounts, RingCounts) {
    if located.space.is_interior() {
        load_interior(commands, sources, located, output, assets, state)
    } else {
        load_ring(commands, sources, located, space, output, assets, state)
    }
}

/// Loads one interior cell and returns its state without a ring.
fn load_interior(
    commands: &mut Commands,
    sources: &LoadSources<'_>,
    target: &query::LocatedCell,
    output: &mut CellOutput,
    assets: &mut AssetWorld,
    state: &mut CellRingState,
) -> (Option<Terrain>, CellCounts, RingCounts) {
    let persistent = PersistentRefs {
        root: stream::persistent_root(commands, state),
        seen: &mut state.persistent,
    };
    let (terrain, counts, loaded) =
        load_cell(commands, sources, target, None, output, assets, persistent);
    commands.entity(loaded.root).insert(Visibility::Inherited);
    state.interior = Some(loaded);

    (terrain, counts, RingCounts::default())
}

/// Loads every cell in the bounded ring and returns the target cell's state.
#[tracing::instrument(level = "debug", skip_all)]
fn load_ring(
    commands: &mut Commands,
    sources: &LoadSources<'_>,
    target: &query::LocatedCell,
    worldspace: Option<&Worldspace>,
    output: &mut CellOutput,
    assets: &mut AssetWorld,
    state: &mut CellRingState,
) -> (Option<Terrain>, CellCounts, RingCounts) {
    let index = state.cells.clone();
    let mut target_terrain = None;
    let mut target_counts = CellCounts::default();
    let mut ring = RingCounts::default();
    let persistent_root = stream::persistent_root(commands, state);
    let Some(target_coord) = target.space.coord() else {
        return (target_terrain, target_counts, ring);
    };
    load_world_persistent(
        commands,
        output,
        assets,
        sources,
        worldspace,
        state,
        target_coord,
    );

    for coord in ring::coords(target_coord, state.radius) {
        let Some(neighbour) = find_ring_cell(sources.plugin, worldspace, index.as_deref(), coord)
        else {
            continue;
        };

        let persistent = PersistentRefs {
            root: persistent_root,
            seen: &mut state.persistent,
        };
        let (terrain, counts, loaded) = load_cell(
            commands, sources, &neighbour, worldspace, output, assets, persistent,
        );
        commands.entity(loaded.root).insert(Visibility::Inherited);
        state.loaded.insert(coord, loaded);
        ring.cells += 1;
        ring.static_references += counts.static_references;
        ring.colliders += counts.colliders;

        if coord == target_coord {
            target_terrain = terrain;
            target_counts = counts;
        }
    }

    state.center = Some(target_coord);

    (target_terrain, target_counts, ring)
}

/// Spawns the worldspace's persistent cell references once.
fn load_world_persistent(
    commands: &mut Commands,
    output: &mut CellOutput,
    assets: &mut AssetWorld,
    sources: &LoadSources<'_>,
    worldspace: Option<&Worldspace>,
    state: &mut CellRingState,
    center: CellCoord,
) {
    let Some(persistent_cell) = query::find_persistent_cell(sources.plugin, worldspace)
        .ok()
        .flatten()
    else {
        return;
    };
    let persistent_root = stream::persistent_root(commands, state);
    let radius = state.radius;

    model::spawn_persistent_cell(
        commands,
        output,
        assets,
        sources,
        model::PersistentCellSpawn {
            cell: persistent_cell,
            parent: persistent_root,
            center,
            radius,
        },
        &mut state.persistent,
    );
}

/// Places the player, removes placeholders, and publishes the cell label.
fn finish_cell(
    commands: &mut Commands,
    output: &mut CellOutput,
    terrain: &Option<Terrain>,
    cell: &query::LocatedCell,
    counts: CellCounts,
    ring: RingCounts,
    marker: Option<Vec3>,
) {
    match cell.space {
        CellSpace::Exterior { coord } => {
            place_spawn(&mut output.spawn, &output.movement, terrain, coord)
        }
        CellSpace::Interior => place_interior_spawn(&mut output.spawn, &output.movement, marker),
    }

    describe_cell(commands, cell);

    let coord = cell.space.coord();
    info!(
        cell = cell.editor_id.as_deref().unwrap_or("<unnamed>"),
        x = coord.map(|coord| coord.x),
        y = coord.map(|coord| coord.y),
        static_references = counts.static_references,
        colliders = counts.colliders,
        ring_cells = ring.cells,
        ring_static_references = ring.static_references,
        ring_colliders = ring.colliders,
        "loaded target cell and ring"
    );
}

/// Removes the render shell's placeholder ground and cube after a cell loads.
///
/// The render shell creates its placeholders in `Startup`, after the loader's
/// `PreStartup` pass, so the removal waits for `PostStartup` and checks the
/// label the loader published.
fn remove_placeholders_after_load(
    mut commands: Commands,
    cell: Option<Res<CellOverlay>>,
    placeholders: Query<Entity, With<RenderPlaceholder>>,
) {
    let loaded = cell.as_deref().is_some_and(|cell| cell.label.is_some());

    if !loaded {
        return;
    }

    remove_placeholders(&mut commands, &placeholders);
}

/// Removes every placeholder entity.
fn remove_placeholders(
    commands: &mut Commands,
    placeholders: &Query<Entity, With<RenderPlaceholder>>,
) {
    for entity in placeholders {
        commands.entity(entity).despawn();
    }
}

/// Publishes the loaded cell label for the `F4` overlay.
fn describe_cell(commands: &mut Commands, cell: &query::LocatedCell) {
    let name = cell.editor_id.as_deref().unwrap_or("<unnamed>");
    let label = match cell.space {
        CellSpace::Exterior { coord } => format!("{name} ({}, {})", coord.x, coord.y),
        CellSpace::Interior => format!("{name} (interior)"),
    };

    commands.insert_resource(super::CurrentCell::from_cell(cell));
    commands.insert_resource(CellOverlay {
        label: Some(label),
        region: None,
        loot: None,
        combat: None,
        inventory: 0,
        seen: None,
        markers: 0,
        pending_cells: 0,
    });
}

/// Opens the retail base master when the data directory is configured.
#[cfg(test)]
fn retail_order() -> Option<LoadOrder> {
    let directory = std::env::var("OPENFNV_GAME_DATA_DIR").ok()?;
    let bytes = std::fs::read(std::path::PathBuf::from(directory).join("FalloutNV.esm")).ok()?;
    let plugin = EsmPlugin::open("FalloutNV.esm", bytes).ok()?;

    LoadOrder::new(vec![plugin]).ok()
}
