//! The startup system that loads and spawns the target cell.

use std::collections::BTreeSet;

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use openfnv_engine::{
    AssetConversion, AssetSourceResource, CellOverlay, ColliderHandle, GamePhysics,
    LandscapeTextures, RenderPlaceholder,
};
use openfnv_formats::FormId;
use openfnv_formats::asset::AssetSource;
use openfnv_formats::esm::{Landscape, LoadOrder, Plugin as EsmPlugin, RecordInfo, Worldspace};
use openfnv_formats::terrain::Terrain;
use tracing::{info, warn};

mod model;
mod ring;
mod stream;
mod terrain;

use model::{CellCounts, ReferenceFilter, ReferencePass, spawn_references};
use ring::RingCounts;
use stream::{CellRingState, LoadedCell, find_ring_cell, stream_cell_ring};
use terrain::{load_landscape, parse_terrain, spawn_terrain};

use super::PluginLoadOrder;
use super::query;
use super::spawn_point::place_spawn;
use super::target::{CellCoord, CellTarget};
use crate::{MovementConfig, PlayerSpawn};

/// Registers the target-cell loader.
pub struct CellLoaderPlugin;

impl Plugin for CellLoaderPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<CellTarget>()
            .init_resource::<AssetConversion>()
            .init_resource::<LandscapeTextures>()
            .init_resource::<CellRingState>()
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

/// Loads the configured cell once, before the player spawns.
fn load_target_cell(
    mut commands: Commands,
    input: CellInput,
    mut output: CellOutput,
    mut assets: AssetWorld,
) {
    let (Some(order), Some(source)) = (input.order.as_deref(), input.source.as_deref()) else {
        warn!("cell loader needs a plugin load order and an asset source");

        return;
    };
    let Some(plugin) = order.order.plugins().first() else {
        warn!("cell loader has an empty load order");

        return;
    };

    let Some(cell) = locate_cell(plugin, &input.target) else {
        return;
    };
    let worldspace = match query::find_worldspace(plugin, &input.target) {
        Ok(worldspace) => worldspace,
        Err(error) => {
            warn!(%error, "worldspace lookup failed for the cell ring");

            None
        }
    };
    let sources = LoadSources {
        plugin,
        order: &order.order,
        source: source.source.as_ref(),
    };
    let mut state = CellRingState::default();
    let (target_terrain, target_counts, ring) = load_ring(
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
    finish_cell(
        &mut commands,
        &mut output,
        &target_terrain,
        &cell,
        target_counts,
        ring,
    );
}

/// Loads every cell in the bounded ring and returns the target cell's state.
fn load_ring(
    commands: &mut Commands,
    sources: &LoadSources<'_>,
    target: &query::LocatedCell,
    worldspace: Option<&Worldspace>,
    output: &mut CellOutput,
    assets: &mut AssetWorld,
    state: &mut CellRingState,
) -> (Option<Terrain>, CellCounts, RingCounts) {
    let mut target_terrain = None;
    let mut target_counts = CellCounts::default();
    let mut ring = RingCounts::default();
    let persistent_root = stream::persistent_root(commands, state);

    for coord in ring::coords(target.coord, ring::RADIUS) {
        let Some(neighbour) = find_ring_cell(sources.plugin, worldspace, coord) else {
            continue;
        };

        let (terrain, counts, loaded) = load_cell(
            commands,
            sources,
            &neighbour,
            output,
            assets,
            persistent_root,
            &mut state.persistent,
        );
        state.loaded.insert(coord, loaded);
        ring.cells += 1;
        ring.static_references += counts.static_references;
        ring.colliders += counts.colliders;

        if coord == target.coord {
            target_terrain = terrain;
            target_counts = counts;
        }
    }

    state.center = Some(target.coord);

    (target_terrain, target_counts, ring)
}

/// Loads one cell's terrain and static references.
fn load_cell(
    commands: &mut Commands,
    sources: &LoadSources<'_>,
    cell: &query::LocatedCell,
    output: &mut CellOutput,
    assets: &mut AssetWorld,
    persistent_root: Entity,
    persistent_seen: &mut BTreeSet<FormId>,
) -> (Option<Terrain>, CellCounts, LoadedCell) {
    let root = commands
        .spawn((Transform::default(), Visibility::Inherited))
        .id();
    let records = query::cell_records(sources.plugin, cell.form_id);
    let landscape = load_landscape(
        sources.plugin,
        sources.order,
        &records,
        &mut output.textures,
        cell.coord,
    );
    let terrain = landscape.as_ref().and_then(parse_terrain);
    let textures = landscape
        .as_ref()
        .map(landscape_textures)
        .unwrap_or_default();
    let mut colliders: Vec<ColliderHandle> = spawn_cell_terrain(
        commands,
        output,
        assets,
        sources.source,
        terrain.as_ref(),
        cell.coord,
        root,
    )
    .into_iter()
    .collect();
    let roots = CellRoots {
        temporary: root,
        persistent: persistent_root,
    };
    let (counts, mut reference_colliders) = spawn_cell_references(
        commands,
        sources,
        &records,
        output,
        assets,
        roots,
        persistent_seen,
    );
    colliders.append(&mut reference_colliders);
    let loaded = LoadedCell {
        root,
        colliders,
        textures,
        editor_id: cell.editor_id.clone(),
    };

    (terrain, counts, loaded)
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

/// The temporary and persistent roots for one cell's references.
struct CellRoots {
    /// Parent of references unloaded with the cell.
    temporary: Entity,

    /// Parent of references that outlive the cell.
    persistent: Entity,
}

/// Spawns both reference passes and returns the temporary colliders.
fn spawn_cell_references(
    commands: &mut Commands,
    sources: &LoadSources<'_>,
    records: &[RecordInfo],
    output: &mut CellOutput,
    assets: &mut AssetWorld,
    roots: CellRoots,
    persistent_seen: &mut BTreeSet<FormId>,
) -> (CellCounts, Vec<ColliderHandle>) {
    let mut colliders = Vec::new();
    let mut counts = spawn_references(
        commands,
        output,
        assets,
        &mut colliders,
        persistent_seen,
        ReferencePass {
            sources,
            records,
            filter: ReferenceFilter::Temporary,
            parent: roots.temporary,
        },
    );
    let mut persistent_colliders = Vec::new();
    let persistent = spawn_references(
        commands,
        output,
        assets,
        &mut persistent_colliders,
        persistent_seen,
        ReferencePass {
            sources,
            records,
            filter: ReferenceFilter::Persistent,
            parent: roots.persistent,
        },
    );
    counts.static_references += persistent.static_references;
    counts.colliders += persistent.colliders;

    (counts, colliders)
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

/// Places the player, removes placeholders, and publishes the cell label.
fn finish_cell(
    commands: &mut Commands,
    output: &mut CellOutput,
    terrain: &Option<Terrain>,
    cell: &query::LocatedCell,
    counts: CellCounts,
    ring: RingCounts,
) {
    place_spawn(&mut output.spawn, &output.movement, terrain, cell.coord);
    describe_cell(commands, cell);
    info!(
        cell = cell.editor_id.as_deref().unwrap_or("<unnamed>"),
        x = cell.coord.x,
        y = cell.coord.y,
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
    let label = format!("{name} ({}, {})", cell.coord.x, cell.coord.y);

    commands.insert_resource(CellOverlay { label: Some(label) });
}
