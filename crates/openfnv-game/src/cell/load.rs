//! The startup system that loads and spawns the target cell.

use std::sync::Arc;

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use openfnv_engine::{
    AssetConversion, AssetSourceResource, CellOverlay, GamePhysics, LandscapeTextures,
    RenderPlaceholder, SkyWeather,
};
use openfnv_formats::asset::AssetSource;
use openfnv_formats::esm::{LoadOrder, Plugin as EsmPlugin, Worldspace};
use openfnv_formats::terrain::Terrain;
use tracing::{info, warn};

mod cell;
mod model;
mod ring;
mod stream;
mod terrain;
mod water;
mod weather;

use cell::{CellRecordCache, PersistentRefs, load_cell};
use model::{CellCounts, NifCache};
use ring::RingCounts;
use stream::{CellRingState, find_ring_cell, stream_cell_ring};

use super::PluginLoadOrder;
use super::query;
use super::spawn_point::{interior_marker, place_interior_spawn, place_spawn};
use super::target::{CellSpace, CellTarget};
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
            .init_resource::<SkyWeather>()
            .add_systems(
                PreStartup,
                load_target_cell.run_if(super::render_assets_available),
            )
            .add_systems(
                Update,
                stream_cell_ring.run_if(super::render_assets_available),
            )
            .add_systems(PostStartup, remove_placeholders_after_load);
    }
}

/// Inputs that identify the target and its plugin data.
#[derive(SystemParam)]
struct CellInput<'w> {
    /// The configured worldspace and cell editor IDs.
    target: Res<'w, CellTarget>,

    /// The validated plugin load order.
    order: Option<Res<'w, PluginLoadOrder>>,

    /// The synchronous asset source.
    source: Option<Res<'w, AssetSourceResource>>,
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

/// Plugin data shared by the ring loader.
struct LoadSources<'a> {
    /// The base plugin.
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

/// Bevy asset collections the conversion writes into.
#[derive(SystemParam)]
struct AssetWorld<'w> {
    /// Mesh assets.
    meshes: ResMut<'w, Assets<Mesh>>,

    /// Material assets.
    materials: ResMut<'w, Assets<StandardMaterial>>,

    /// Image assets.
    images: ResMut<'w, Assets<Image>>,
}

fn ring_sources<'a>(input: &'a CellInput<'_>) -> Option<LoadSources<'a>> {
    let order = input.order.as_deref()?;
    let source = input.source.as_deref()?;
    let plugin = order.order.plugins().first()?;

    Some(LoadSources::new(
        plugin,
        &order.order,
        source.source.as_ref(),
    ))
}

/// Loads the configured cell once, before the player spawns.
fn load_target_cell(
    mut commands: Commands,
    input: CellInput,
    mut output: CellOutput,
    mut assets: AssetWorld,
    mut sky: ResMut<SkyWeather>,
) {
    let Some(sources) = ring_sources(&input) else {
        warn!("cell loader needs a plugin load order and an asset source");
        return;
    };
    let Some(cell) = locate_cell(sources.plugin, &input.target) else {
        return;
    };
    let worldspace = target_worldspace(sources.plugin, &input.target);
    apply_target_weather(&sources, &cell, worldspace.as_ref(), &mut sky);

    let index = cell_index(sources.plugin, worldspace.as_ref());
    output.records.build(sources.plugin);

    let mut state = CellRingState {
        cells: index,
        space: Some(cell.space),
        ..CellRingState::default()
    };
    let (target_terrain, target_counts, ring) = load_dispatch(
        &mut commands,
        &sources,
        &cell,
        worldspace.as_ref(),
        &mut output,
        &mut assets,
        &mut state,
    );
    commands.insert_resource(state);
    info!(
        textures = output.textures.len(),
        "landscape textures resolved"
    );

    let marker = interior_spawn_marker(&sources, &cell);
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
    space: Option<&Worldspace>,
    output: &mut CellOutput,
    assets: &mut AssetWorld,
    state: &mut CellRingState,
) -> (Option<Terrain>, CellCounts, RingCounts) {
    if located.space.is_interior() {
        load_interior(commands, sources, located, output, assets, state)
    } else {
        load_ring(commands, sources, located, space, output, assets, state)
    }
}

/// Applies the target worldspace climate to the render sky.
fn apply_target_weather(
    sources: &LoadSources<'_>,
    cell: &query::LocatedCell,
    worldspace: Option<&Worldspace>,
    sky: &mut SkyWeather,
) {
    if cell.space.is_interior() {
        return;
    }

    weather::apply(sources.order, sources.plugin, worldspace, sky);
}

/// Returns an interior cell's spawn marker, if it has one.
fn interior_spawn_marker(sources: &LoadSources<'_>, cell: &query::LocatedCell) -> Option<Vec3> {
    if !cell.space.is_interior() {
        return None;
    }

    let records = query::cell_records(sources.plugin, cell.form_id);

    interior_marker(sources.plugin, sources.order, &records)
}

/// Finds the target worldspace, logging a failure.
fn target_worldspace(plugin: &EsmPlugin, target: &CellTarget) -> Option<Worldspace> {
    match query::find_worldspace(plugin, target) {
        Ok(worldspace) => worldspace,
        Err(error) => {
            warn!(%error, "worldspace lookup failed for the cell ring");

            None
        }
    }
}

/// Builds a worldspace cell index, logging a failure.
fn cell_index(
    plugin: &EsmPlugin,
    worldspace: Option<&Worldspace>,
) -> Option<Arc<query::CellIndex>> {
    match query::CellIndex::build(plugin, worldspace) {
        Ok(index) => Some(Arc::new(index)),
        Err(error) => {
            warn!(%error, "cell grid index failed for the cell ring");

            None
        }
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
    let persistent_root = stream::persistent_root(commands, state);
    let (terrain, counts, loaded) = load_cell(
        commands,
        sources,
        target,
        None,
        output,
        assets,
        PersistentRefs {
            root: persistent_root,
            seen: &mut state.persistent,
        },
    );
    state.interior = Some(loaded);

    (terrain, counts, RingCounts::default())
}

/// Loads every cell in the bounded ring and returns the target cell's state.
#[tracing::instrument(
    level = "debug",
    skip_all,
    fields(x = target.space.coord().map(|coord| coord.x), y = target.space.coord().map(|coord| coord.y))
)]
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

    for coord in ring::coords(target_coord, ring::RADIUS) {
        let Some(neighbour) = find_ring_cell(sources.plugin, worldspace, index.as_deref(), coord)
        else {
            continue;
        };

        let (terrain, counts, loaded) = load_cell(
            commands,
            sources,
            &neighbour,
            worldspace,
            output,
            assets,
            PersistentRefs {
                root: persistent_root,
                seen: &mut state.persistent,
            },
        );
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

/// Finds the worldspace and cell, logging a missing target.
fn locate_cell(plugin: &EsmPlugin, target: &CellTarget) -> Option<query::LocatedCell> {
    let worldspace = match query::find_worldspace(plugin, target) {
        Ok(worldspace) => worldspace,
        Err(error) => {
            warn!(%error, "worldspace lookup failed");
            return None;
        }
    };
    let cell = match query::find_cell(plugin, target, worldspace.as_ref()) {
        Ok(cell) => cell,
        Err(error) => {
            warn!(%error, "cell lookup failed");
            return None;
        }
    };

    if cell.is_none() {
        warn!(
            worldspace = target.worldspace.as_str(),
            cell = target.cell.as_str(),
            "target cell is not in the load order"
        );
    }

    cell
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

    commands.insert_resource(CellOverlay { label: Some(label) });
}

/// Opens the retail base master when the data directory is configured.
#[cfg(test)]
fn retail_order() -> Option<LoadOrder> {
    let directory = std::env::var("OPENFNV_GAME_DATA_DIR").ok()?;
    let bytes = std::fs::read(std::path::PathBuf::from(directory).join("FalloutNV.esm")).ok()?;
    let plugin = EsmPlugin::open("FalloutNV.esm", bytes).ok()?;

    LoadOrder::new(vec![plugin]).ok()
}
