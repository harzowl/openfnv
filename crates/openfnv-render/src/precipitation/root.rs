//! Spawning and releasing weather precipitation roots and meshes.

use crate::math::shader_vec4;
use std::collections::HashMap;

use bevy::camera::visibility::{NoCpuCulling, NoFrustumCulling};
use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use openfnv_assets::AssetSource;
use openfnv_core::{Direction, TransformRow};
use openfnv_formats_nif::{Nif, PrecipitationModel, PrecipitationTransform, is_snow_model};

use super::geometry::{ParticleCount, PrecipitationGeometry, PrecipitationVertex, Random};
use super::material::PrecipitationMaterial;
use super::simulation::{FrameHistory, StandardSimulation};
use crate::scene::assets::{from_bevy_direction, to_bevy_direction, to_bevy_offset};
use crate::scene::mesh::triangle_mesh;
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

/// Spawned precipitation entity handle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct PrecipitationEntity {
    /// Spawned Bevy entity handle.
    entity: Entity,
}

impl PrecipitationEntity {
    /// Wraps a spawned precipitation entity handle.
    #[must_use]
    pub(crate) const fn new(entity: Entity) -> Self {
        Self { entity }
    }

    /// Returns the spawned Bevy entity handle.
    #[must_use]
    pub(crate) const fn entity(self) -> Entity {
        self.entity
    }
}

/// One spawned precipitation root and its system visuals.
pub(crate) struct PrecipitationRoot {
    /// Root entity parented under the camera-relative weather root.
    pub(crate) entity: PrecipitationEntity,

    /// Particle systems in model order.
    pub(crate) systems: Vec<PrecipitationSystemVisual>,

    /// Model-root placement relative to the camera-relative weather root.
    pub(crate) placement: PrecipitationTransform,

    /// Model paths that produced this root.
    pub(crate) models: Vec<String>,
}

impl PrecipitationRoot {
    /// Returns the spawned root entity handle.
    #[must_use]
    pub(crate) const fn entity(&self) -> Entity {
        self.entity.entity()
    }
}

/// One spawned particle system entity and its assets.
pub(crate) struct PrecipitationSystemVisual {
    /// Mesh entity parented under the precipitation root.
    pub(crate) entity: PrecipitationEntity,

    /// Generated particle mesh asset.
    pub(crate) mesh: Handle<Mesh>,

    /// Per-system precipitation material asset.
    pub(crate) material: Handle<PrecipitationMaterial>,

    /// Capped particle count used for fade scaling.
    pub(crate) particle_count: ParticleCount,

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

impl<'w, 's> PrecipitationAssets<'w, 's> {
    /// Loads weather precipitation models and spawns their systems under a new
    /// root.
    pub(crate) fn spawn_root(
        &mut self,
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
        let entity = self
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
                self, source, entity, model, snow, textures, spawn,
            ));
        }

        Some(PrecipitationRoot {
            entity: PrecipitationEntity::new(entity),
            systems,
            placement: spawn.placement,
            models: spawn.paths.iter().map(|path| (*path).to_string()).collect(),
        })
    }
}

/// Parses one weather precipitation model from the archive source.
fn load_model(source: &AssetSource, path: &str) -> Option<PrecipitationModel> {
    let Some(bytes) = source.read_model(path) else {
        tracing::warn!(model = path, "precipitation model missing");

        return None;
    };
    let nif = match Nif::from_shared_bytes(bytes) {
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
    let mut geometry = PrecipitationGeometry::from_random(system, &mut stream)?;
    let system_placement = geometry.placement;
    geometry.placement = spawn.placement.then_child(&system_placement);

    let texture = load_texture(
        source,
        &mut assets.images,
        textures,
        system.texture.as_deref(),
    )?;
    let simulation = simulation_for(system, &geometry, spawn);
    let mesh = assets.meshes.add(geometry.bevy_mesh());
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
        entity: PrecipitationEntity::new(entity),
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
    camera_forward: Direction,
) {
    let root_placement = root.placement;

    for visual in &mut root.systems {
        let composed = root_placement.then_child(&visual.system_placement);
        let view_direction = composed.inverse().apply_direction(camera_forward);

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
    geometry
        .motion
        .gravity_driven()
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

impl PrecipitationGeometry {
    /// Converts this generated precipitation geometry to a Bevy mesh.
    pub(crate) fn bevy_mesh(&self) -> Mesh {
        let positions: Vec<Vec3> = self
            .vertices
            .iter()
            .map(|vertex| {
                let value = vertex.position;

                Vec3::new(value.x, value.y, value.z)
            })
            .collect();
        let seeds: Vec<Vec3> = self
            .vertices
            .iter()
            .map(|vertex| {
                let value = vertex.seed;

                Vec3::new(value.x, value.y, value.z)
            })
            .collect();
        let uvs: Vec<Vec2> = self
            .vertices
            .iter()
            .map(|vertex| Vec2::new(vertex.uv.x, vertex.uv.y))
            .collect();
        let particles: Vec<Vec4> = self.vertices.iter().map(particle_color).collect();

        triangle_mesh(positions, seeds, uvs, particles, &self.indices)
    }
}

/// Encodes one vertex's particle index and lifetime phase in the colour
/// attribute.
fn particle_color(vertex: &PrecipitationVertex) -> Vec4 {
    let seed = vertex.particle_seed;

    shader_vec4(f32::from(seed.particle()), seed.phase(), 0.0, 1.0)
}

/// Converts the particle system's game-space placement into Bevy's frame.
pub(crate) fn system_transform(placement: &PrecipitationTransform) -> Transform {
    let column = |axis: TransformRow| {
        let game_axis = from_bevy_direction(Vec3::new(axis.x, axis.y, axis.z));
        let rotated = placement.rotation.apply_direction(game_axis);

        to_bevy_direction(rotated)
    };
    let rotation = Mat3::from_cols(
        column(TransformRow::x_row(1.0, 0.0)),
        column(TransformRow::y_row(1.0, 0.0)),
        column(TransformRow::z_row(1.0, 0.0)),
    );

    Transform {
        translation: to_bevy_offset(placement.translation),
        rotation: Quat::from_mat3(&rotation),
        scale: Vec3::splat(placement.scale.value()),
    }
}

impl<'w, 's> PrecipitationAssets<'w, 's> {
    /// Despawns a precipitation root and releases its mesh and material assets.
    pub(crate) fn despawn_root(&mut self, root: PrecipitationRoot) {
        let entity = root.entity();

        for visual in root.systems {
            self.commands.entity(visual.entity.entity()).despawn();

            let mesh = visual.mesh;
            let material = visual.material;

            self.commands.queue(move |world: &mut World| {
                world.resource_mut::<Assets<Mesh>>().remove(mesh.id());
                world
                    .resource_mut::<Assets<PrecipitationMaterial>>()
                    .remove(material.id());
            });
        }

        self.commands.entity(entity).despawn();
    }
}

#[cfg(test)]
mod tests;
