//! Spawning and releasing weather precipitation roots and meshes.

use std::collections::HashMap;

use bevy::camera::visibility::{NoCpuCulling, NoFrustumCulling};
use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use openfnv_assets::AssetSource;
use openfnv_formats_nif::{Nif, PrecipitationModel, PrecipitationTransform, is_snow_model};

use super::geometry::{
    PrecipitationGeometry, PrecipitationVertex, Random, build_geometry_with_random,
};
use super::material::PrecipitationMaterial;
use super::simulation::{FrameHistory, StandardSimulation};
use crate::scene::assets::{from_bevy, to_bevy};
use crate::sky::dome::sky_texture;

/// Marker for one current or previous weather precipitation root.
#[derive(Component)]
pub(crate) struct PrecipitationRootMarker;

/// Assets used while spawning and releasing precipitation roots.
#[derive(SystemParam)]
pub(crate) struct PrecipitationAssets<'w, 's> {
    /// Spawns and despawns precipitation entities.
    pub(crate) commands: Commands<'w, 's>,

    /// Particle meshes.
    pub(crate) meshes: ResMut<'w, Assets<Mesh>>,

    /// Precipitation materials.
    pub(crate) materials: ResMut<'w, Assets<PrecipitationMaterial>>,

    /// Decoded precipitation textures.
    pub(crate) images: ResMut<'w, Assets<Image>>,
}

/// One spawned precipitation root and its system visuals.
pub(crate) struct PrecipitationRoot {
    /// Root entity parented under the camera-relative weather root.
    pub(crate) entity: Entity,

    /// Particle systems in model order.
    pub(crate) systems: Vec<PrecipitationSystemVisual>,

    /// Model-root placement relative to the camera-relative weather root.
    pub(crate) placement: PrecipitationTransform,

    /// Model paths that produced this root.
    pub(crate) models: Vec<String>,
}

/// One spawned particle system entity and its assets.
pub(crate) struct PrecipitationSystemVisual {
    /// Mesh entity parented under the precipitation root.
    pub(crate) entity: Entity,

    /// Generated particle mesh asset.
    pub(crate) mesh: Handle<Mesh>,

    /// Per-system precipitation material asset.
    pub(crate) material: Handle<PrecipitationMaterial>,

    /// Capped particle count used for fade scaling.
    pub(crate) particle_count: u16,

    /// System node placement relative to the model root.
    pub(crate) system_placement: PrecipitationTransform,

    /// CPU simulator for gravity-driven standard particles.
    pub(crate) simulation: Option<StandardSimulation>,
}

/// Shared spawn inputs for precipitation geometry and simulations.
#[derive(Clone, Copy)]
pub(crate) struct RootSpawn<'a> {
    /// Model paths to load in spawn order.
    pub(crate) paths: &'a [&'a str],

    /// Model-root placement relative to the weather root.
    pub(crate) placement: PrecipitationTransform,

    /// Shared process random stream.
    pub(crate) random: &'a Random,

    /// Recorded frame-step history before this root spawned.
    pub(crate) history: &'a FrameHistory,
}

/// Loads weather precipitation models and spawns their systems under a new
/// root.
pub(crate) fn spawn_root(
    assets: &mut PrecipitationAssets<'_, '_>,
    source: &AssetSource,
    weather_root: Entity,
    textures: &mut HashMap<String, Handle<Image>>,
    spawn: RootSpawn<'_>,
) -> Option<PrecipitationRoot> {
    let models: Vec<PrecipitationModel> = spawn
        .paths
        .iter()
        .filter_map(|path| load_model(source, path))
        .collect();

    if models.is_empty() {
        return None;
    }

    let snow = is_snow_model(spawn.paths.first().copied().unwrap_or_default());
    let entity = assets
        .commands
        .spawn((
            system_transform(&spawn.placement),
            Visibility::Hidden,
            ChildOf(weather_root),
            PrecipitationRootMarker,
        ))
        .id();
    let mut systems = Vec::new();

    for model in &models {
        systems.extend(spawn_systems(
            assets, source, entity, model, snow, textures, spawn,
        ));
    }

    Some(PrecipitationRoot {
        entity,
        systems,
        placement: spawn.placement,
        models: spawn.paths.iter().map(|path| (*path).to_string()).collect(),
    })
}

/// Parses one weather precipitation model from the archive source.
fn load_model(source: &AssetSource, path: &str) -> Option<PrecipitationModel> {
    let Some(bytes) = source.read_model(path) else {
        tracing::warn!(model = path, "precipitation model missing");

        return None;
    };
    let nif = match Nif::from_bytes(bytes) {
        Ok(nif) => nif,
        Err(error) => {
            tracing::warn!(model = path, error = %error, "precipitation model unreadable");

            return None;
        }
    };

    match nif.parse_precipitation_model() {
        Ok(model) => Some(model),
        Err(error) => {
            tracing::warn!(model = path, error = %error, "precipitation model parse failed");

            None
        }
    }
}

/// Builds and spawns every renderable system in a precipitation model.
fn spawn_systems(
    assets: &mut PrecipitationAssets<'_, '_>,
    source: &AssetSource,
    root: Entity,
    model: &PrecipitationModel,
    snow: bool,
    textures: &mut HashMap<String, Handle<Image>>,
    spawn: RootSpawn<'_>,
) -> Vec<PrecipitationSystemVisual> {
    let mut visuals = Vec::new();

    for system in &model.systems {
        if let Some(visual) = spawn_system(assets, source, root, system, snow, textures, spawn) {
            visuals.push(visual);
        }
    }

    visuals
}

/// Builds and spawns one renderable system.
fn spawn_system(
    assets: &mut PrecipitationAssets<'_, '_>,
    source: &AssetSource,
    root: Entity,
    system: &openfnv_formats_nif::PrecipitationSystem,
    snow: bool,
    textures: &mut HashMap<String, Handle<Image>>,
    spawn: RootSpawn<'_>,
) -> Option<PrecipitationSystemVisual> {
    let mut stream = spawn.random.fork();
    let mut geometry = build_geometry_with_random(system, &mut stream)?;
    let system_placement = geometry.placement;
    geometry.placement = spawn.placement.then_child(&system_placement);

    let texture = load_texture(
        source,
        &mut assets.images,
        textures,
        system.texture.as_deref(),
    )?;
    let simulation = simulation_for(system, &geometry, spawn);
    let mesh = assets.meshes.add(geometry_mesh(&geometry));
    let material = assets
        .materials
        .add(PrecipitationMaterial::new(&geometry, Some(texture), snow));
    let entity = assets
        .commands
        .spawn((
            Mesh3d(mesh.clone()),
            MeshMaterial3d(material.clone()),
            system_transform(&system_placement),
            Visibility::Inherited,
            NoFrustumCulling,
            NoCpuCulling,
            ChildOf(root),
        ))
        .id();

    Some(PrecipitationSystemVisual {
        entity,
        mesh,
        material,
        particle_count: geometry.particle_count,
        system_placement,
        simulation,
    })
}

/// Advances every simulated system under one root for the current frame.
pub(crate) fn update_root_simulations(
    meshes: &mut Assets<Mesh>,
    root: &mut PrecipitationRoot,
    frame_seconds: f32,
    camera_forward: [f32; 3],
) {
    let root_placement = root.placement;

    for visual in &mut root.systems {
        let composed = root_placement.then_child(&visual.system_placement);
        let view_direction = composed.inverse().apply_rotation(camera_forward);

        if let Some(simulation) = visual.simulation.as_mut()
            && let Some(mut mesh) = meshes.get_mut(&visual.mesh)
        {
            simulation.update(frame_seconds, view_direction, &mut mesh);
        }
    }
}

/// Builds the CPU simulation for a gravity-driven system.
fn simulation_for(
    system: &openfnv_formats_nif::PrecipitationSystem,
    geometry: &PrecipitationGeometry,
    spawn: RootSpawn<'_>,
) -> Option<StandardSimulation> {
    (geometry.gravity.iter().any(|value| *value != 0.0) && geometry.life_span > 0.0)
        .then(|| StandardSimulation::new(system, geometry, spawn.random.fork()))
        .flatten()
        .map(|mut simulation| {
            simulation.prewarm(spawn.history);
            simulation
        })
}

/// Loads a system texture and warns when the path is absent or unreadable.
fn load_texture(
    source: &AssetSource,
    images: &mut Assets<Image>,
    textures: &mut HashMap<String, Handle<Image>>,
    path: Option<&str>,
) -> Option<Handle<Image>> {
    let Some(path) = path else {
        tracing::warn!("precipitation system has no texture path");

        return None;
    };
    let texture = sky_texture(source, images, textures, path);

    if texture.is_none() {
        tracing::warn!(texture = path, "precipitation texture missing");
    }

    texture
}

/// Converts generated precipitation geometry to a Bevy mesh.
pub(crate) fn geometry_mesh(geometry: &PrecipitationGeometry) -> Mesh {
    let positions = geometry
        .vertices
        .iter()
        .map(|vertex| vertex.position)
        .collect();
    let seeds = geometry.vertices.iter().map(|vertex| vertex.seed).collect();
    let uvs = geometry.vertices.iter().map(|vertex| vertex.uv).collect();
    let particles = geometry.vertices.iter().map(particle_color).collect();

    crate::scene::assets::triangle_mesh(positions, seeds, uvs, particles, &geometry.indices)
}

/// Encodes one vertex's particle index and lifetime phase in the colour
/// attribute.
fn particle_color(vertex: &PrecipitationVertex) -> [f32; 4] {
    [f32::from(vertex.particle), vertex.phase, 0.0, 1.0]
}

/// Converts the particle system's game-space placement into Bevy's frame.
pub(crate) fn system_transform(placement: &PrecipitationTransform) -> Transform {
    let column = |index: usize| {
        let bevy_axis = match index {
            0 => [1.0, 0.0, 0.0],
            1 => [0.0, 1.0, 0.0],
            _ => [0.0, 0.0, 1.0],
        };
        let game_axis = from_bevy(bevy_axis);
        let rotated = [
            placement.rotation[0][0] * game_axis[0]
                + placement.rotation[0][1] * game_axis[1]
                + placement.rotation[0][2] * game_axis[2],
            placement.rotation[1][0] * game_axis[0]
                + placement.rotation[1][1] * game_axis[1]
                + placement.rotation[1][2] * game_axis[2],
            placement.rotation[2][0] * game_axis[0]
                + placement.rotation[2][1] * game_axis[1]
                + placement.rotation[2][2] * game_axis[2],
        ];
        Vec3::from_array(to_bevy(rotated))
    };
    let rotation = Mat3::from_cols(column(0), column(1), column(2));

    Transform {
        translation: Vec3::from_array(to_bevy(placement.translation)),
        rotation: Quat::from_mat3(&rotation),
        scale: Vec3::splat(placement.scale),
    }
}

/// Despawns a precipitation root and releases its mesh and material assets.
pub(crate) fn despawn_root(assets: &mut PrecipitationAssets<'_, '_>, root: PrecipitationRoot) {
    for visual in root.systems {
        assets.commands.entity(visual.entity).despawn();

        let mesh = visual.mesh;
        let material = visual.material;

        assets.commands.queue(move |world: &mut World| {
            world.resource_mut::<Assets<Mesh>>().remove(mesh.id());
            world
                .resource_mut::<Assets<PrecipitationMaterial>>()
                .remove(material.id());
        });
    }

    assets.commands.entity(root.entity).despawn();
}

#[cfg(test)]
mod tests;
