//! The startup system that loads and spawns the target cell.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use openfnv_engine::{
    AssetConversion, AssetSourceResource, CellOverlay, ConvertedTerrain, GamePhysics,
    LandscapeTextures, RenderPlaceholder, spawn_converted_nif, to_bevy,
};
use openfnv_formats::asset::{AssetPath, AssetSource};
use openfnv_formats::esm::{Landscape, LoadOrder, Plugin as EsmPlugin, Record, RecordInfo};
use openfnv_formats::nif::{NifFile, Vector3 as NifVector3};
use openfnv_formats::terrain::Terrain;
use tracing::{info, warn};

use super::PluginLoadOrder;
use super::query;
use super::spawn_point::place_spawn;
use super::static_models::{PlacedModel, reference_models};
use super::target::{CellCoord, CellTarget};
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
    let records = query::cell_records(plugin, cell.form_id);
    let landscape = load_landscape(plugin, &order.order, &records, &mut output.textures);
    let terrain = landscape.as_ref().and_then(parse_terrain);
    let source: &AssetSource = source.source.as_ref();

    if let Some(terrain) = &terrain {
        spawn_terrain(
            &mut commands,
            &mut output,
            &mut assets,
            source,
            terrain,
            cell.coord,
        );
    }

    let counts = spawn_references(
        &mut commands,
        plugin,
        &order.order,
        source,
        &records,
        &mut output,
        &mut assets,
    );

    finish_cell(&mut commands, &mut output, &terrain, &cell, counts);
}

/// Converts and spawns every static model selected from the cell references.
fn spawn_references(
    commands: &mut Commands,
    plugin: &EsmPlugin,
    order: &LoadOrder,
    source: &AssetSource,
    records: &[RecordInfo],
    output: &mut CellOutput,
    assets: &mut AssetWorld,
) -> CellCounts {
    let mut counts = CellCounts::default();

    for reference in query::collect_references(plugin, records) {
        let models = reference_models(order, plugin, &reference);
        if models.is_empty() {
            continue;
        }

        counts.static_references += 1;
        for model in &models {
            counts.colliders += spawn_model(
                commands,
                source,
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
) {
    place_spawn(&mut output.spawn, &output.movement, terrain, cell.coord);
    describe_cell(commands, cell);
    info!(
        cell = cell.editor_id.as_deref().unwrap_or("<unnamed>"),
        x = cell.coord.x,
        y = cell.coord.y,
        static_references = counts.static_references,
        colliders = counts.colliders,
        "loaded target cell"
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

/// Resolves landscape textures and parses the cell's `LAND` record.
fn load_landscape(
    plugin: &EsmPlugin,
    order: &LoadOrder,
    records: &[RecordInfo],
    textures: &mut LandscapeTextures,
) -> Option<Landscape> {
    let Some(form_id) = query::find_landscape_form(records) else {
        warn!("target cell has no landscape record");
        return None;
    };
    let landscape = match plugin.record(form_id) {
        Ok(Some(Record::Landscape { landscape })) => landscape,
        Ok(_) => {
            warn!(form_id = ?form_id, "landscape record is missing");

            return None;
        }
        Err(error) => {
            warn!(form_id = ?form_id, %error, "landscape record could not be parsed");

            return None;
        }
    };
    let loaded = query::load_landscape_textures(plugin, order, &landscape, textures);
    info!(textures = loaded, "landscape textures resolved");

    Some(landscape)
}

/// Decodes a typed landscape record, logging a failure.
fn parse_terrain(landscape: &Landscape) -> Option<Terrain> {
    match Terrain::from_landscape(landscape) {
        Ok(terrain) => Some(terrain),
        Err(error) => {
            warn!(%error, "landscape could not be decoded");

            None
        }
    }
}

/// Converts and spawns the four terrain quadrants at the cell centre.
fn spawn_terrain(
    commands: &mut Commands,
    output: &mut CellOutput,
    assets: &mut AssetWorld,
    source: &AssetSource,
    terrain: &Terrain,
    coord: CellCoord,
) {
    if output
        .physics
        .add_terrain(terrain, coord.origin())
        .is_none()
    {
        warn!("terrain has no height data for collision");
    }

    let converted = output.conversion.convert_terrain(
        terrain,
        &output.textures,
        source,
        &mut assets.meshes,
        &mut assets.materials,
        &mut assets.images,
    );
    let centre = coord.centre();
    let translation = to_bevy(NifVector3::new(centre.x, centre.y, 0.0));
    let root = commands
        .spawn((
            Transform::from_translation(translation),
            Visibility::Inherited,
        ))
        .id();

    spawn_quadrants(commands, &converted, root);
}

/// Spawns each converted terrain quadrant under the cell terrain root.
fn spawn_quadrants(commands: &mut Commands, converted: &ConvertedTerrain, root: Entity) {
    for quadrant in &converted.quadrants {
        commands.spawn((
            Mesh3d(quadrant.mesh.clone()),
            MeshMaterial3d(quadrant.material.clone()),
            Transform::default(),
            ChildOf(root),
        ));
    }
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
