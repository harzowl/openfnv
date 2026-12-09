//! The startup system that loads and spawns the target cell.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use openfnv_engine::{
    AssetConversion, AssetSourceResource, CellOverlay, GamePhysics, LandscapeTextures,
    RenderPlaceholder, spawn_converted_nif,
};
use openfnv_formats::asset::{AssetPath, AssetSource};
use openfnv_formats::esm::{LoadOrder, Plugin as EsmPlugin, RecordInfo, Worldspace};
use openfnv_formats::nif::NifFile;
use openfnv_formats::terrain::Terrain;
use tracing::{info, warn};

mod ring;
mod terrain;

use ring::RingCounts;
use terrain::{load_landscape, parse_terrain, spawn_terrain};

use super::PluginLoadOrder;
use super::query;
use super::spawn_point::place_spawn;
use super::static_models::{PlacedModel, reference_models};
use super::target::CellTarget;
use crate::{MovementConfig, PlayerSpawn};

/// Registers the target-cell loader.
pub struct CellLoaderPlugin;

impl Plugin for CellLoaderPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<CellTarget>()
            .init_resource::<AssetConversion>()
            .init_resource::<LandscapeTextures>()
            .add_systems(
                PreStartup,
                load_target_cell.run_if(super::render_assets_available),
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
    let (target_terrain, target_counts, ring) = load_ring(
        &mut commands,
        &sources,
        &cell,
        worldspace.as_ref(),
        &mut output,
        &mut assets,
    );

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
) -> (Option<Terrain>, CellCounts, RingCounts) {
    let mut target_terrain = None;
    let mut target_counts = CellCounts::default();
    let mut ring = RingCounts::default();

    for coord in ring::coords(target.coord, ring::RADIUS) {
        let neighbour = match query::find_cell_at(sources.plugin, worldspace, coord) {
            Ok(cell) => cell,
            Err(error) => {
                warn!(x = coord.x, y = coord.y, %error, "cell lookup failed in the ring");

                continue;
            }
        };
        let Some(neighbour) = neighbour else {
            continue;
        };

        let (terrain, counts) = load_cell(commands, sources, &neighbour, output, assets);
        ring.cells += 1;
        ring.static_references += counts.static_references;
        ring.colliders += counts.colliders;

        if coord == target.coord {
            target_terrain = terrain;
            target_counts = counts;
        }
    }

    (target_terrain, target_counts, ring)
}

/// Loads one cell's terrain and static references.
fn load_cell(
    commands: &mut Commands,
    sources: &LoadSources<'_>,
    cell: &query::LocatedCell,
    output: &mut CellOutput,
    assets: &mut AssetWorld,
) -> (Option<Terrain>, CellCounts) {
    let records = query::cell_records(sources.plugin, cell.form_id);
    let landscape = load_landscape(
        sources.plugin,
        sources.order,
        &records,
        &mut output.textures,
        cell.coord,
    );
    let terrain = landscape.as_ref().and_then(parse_terrain);

    if let Some(terrain) = &terrain {
        spawn_terrain(
            commands,
            output,
            assets,
            sources.source,
            terrain,
            cell.coord,
        );
    }

    let counts = spawn_references(commands, sources, &records, output, assets);

    (terrain, counts)
}

/// Converts and spawns every static model selected from the cell references.
fn spawn_references(
    commands: &mut Commands,
    sources: &LoadSources<'_>,
    records: &[RecordInfo],
    output: &mut CellOutput,
    assets: &mut AssetWorld,
) -> CellCounts {
    let mut counts = CellCounts::default();

    for reference in query::collect_references(sources.plugin, records) {
        let models = reference_models(sources.order, sources.plugin, &reference);
        if models.is_empty() {
            continue;
        }

        counts.static_references += 1;
        for model in &models {
            counts.colliders += spawn_model(
                commands,
                sources.source,
                &mut output.conversion,
                &mut output.physics,
                assets,
                model,
            )
            .unwrap_or(0);
        }
    }

    counts
}

/// Counts produced by one cell load.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct CellCounts {
    /// Visible static references selected from the cell.
    static_references: usize,

    /// Rapier colliders added for static models.
    colliders: usize,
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

/// Loads one NIF, converts its render tree, and adds its collision bodies.
fn spawn_model(
    commands: &mut Commands,
    source: &AssetSource,
    conversion: &mut AssetConversion,
    physics: &mut GamePhysics,
    assets: &mut AssetWorld,
    model: &PlacedModel,
) -> Option<usize> {
    let path = match AssetPath::model(&model.path) {
        Ok(path) => path,
        Err(error) => {
            warn!(model = model.path.as_str(), %error, "static model path is invalid");

            return None;
        }
    };
    let bytes = match source.open(&path) {
        Ok(Some(bytes)) => bytes,
        Ok(None) => {
            warn!(model = %path, "static model is missing");

            return None;
        }
        Err(error) => {
            warn!(model = %path, %error, "static model could not be read");

            return None;
        }
    };
    let nif = match NifFile::parse(bytes.to_vec()) {
        Ok(nif) => nif,
        Err(error) => {
            warn!(model = %path, %error, "static model could not be parsed");

            return None;
        }
    };
    let converted = conversion.convert_nif(
        &path,
        nif.scene(),
        source,
        &mut assets.meshes,
        &mut assets.materials,
        &mut assets.images,
    );
    spawn_converted_nif(commands, &converted, model.transform);

    match nif.collision() {
        Ok(collision) => Some(physics.add_nif_collision(&collision, model.transform).len()),
        Err(error) => {
            warn!(model = %path, %error, "static collision could not be parsed");

            Some(0)
        }
    }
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
