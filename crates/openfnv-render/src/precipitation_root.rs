//! Spawning and releasing weather precipitation roots and meshes.

use std::collections::HashMap;

use bevy::camera::visibility::{NoCpuCulling, NoFrustumCulling};
use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use openfnv_assets::AssetSource;
use openfnv_formats_nif::{Nif, PrecipitationModel, PrecipitationTransform};

use crate::precipitation_geometry::{
    PrecipitationGeometry, PrecipitationVertex, build_model_geometry,
};
use crate::precipitation_material::PrecipitationMaterial;
use crate::scene_assets::{from_bevy, to_bevy};
use crate::sky_dome::sky_texture;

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
}

/// Loads weather precipitation models and spawns their systems under a new
/// root.
pub(crate) fn spawn_root(
    assets: &mut PrecipitationAssets<'_, '_>,
    source: &AssetSource,
    weather_root: Entity,
    paths: &[&str],
    snow: bool,
    root_placement: PrecipitationTransform,
    textures: &mut HashMap<String, Handle<Image>>,
) -> Option<PrecipitationRoot> {
    let models: Vec<PrecipitationModel> = paths
        .iter()
        .filter_map(|path| load_model(source, path))
        .collect();

    if models.is_empty() {
        return None;
    }

    let entity = assets
        .commands
        .spawn((
            Transform::IDENTITY,
            Visibility::Hidden,
            ChildOf(weather_root),
            PrecipitationRootMarker,
        ))
        .id();
    let mut systems = Vec::new();

    for model in &models {
        systems.extend(spawn_systems(
            assets,
            source,
            entity,
            model,
            snow,
            root_placement,
            textures,
        ));
    }

    Some(PrecipitationRoot { entity, systems })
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
    root_placement: PrecipitationTransform,
    textures: &mut HashMap<String, Handle<Image>>,
) -> Vec<PrecipitationSystemVisual> {
    let mut visuals = Vec::new();

    for (index, system) in model.systems.iter().enumerate() {
        let Some(mut geometry) = build_model_geometry(system, index) else {
            continue;
        };
        geometry.placement = root_placement.then_child(&geometry.placement);

        let Some(texture) = load_texture(
            source,
            &mut assets.images,
            textures,
            system.texture.as_deref(),
        ) else {
            continue;
        };
        let mesh = assets.meshes.add(geometry_mesh(&geometry));
        let material =
            assets
                .materials
                .add(PrecipitationMaterial::new(&geometry, Some(texture), snow));
        let entity = assets
            .commands
            .spawn((
                Mesh3d(mesh.clone()),
                MeshMaterial3d(material.clone()),
                system_transform(&geometry.placement),
                Visibility::Inherited,
                NoFrustumCulling,
                NoCpuCulling,
                ChildOf(root),
            ))
            .id();

        visuals.push(PrecipitationSystemVisual {
            entity,
            mesh,
            material,
            particle_count: geometry.particle_count,
        });
    }

    visuals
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

    crate::scene_assets::triangle_mesh(positions, seeds, uvs, particles, &geometry.indices)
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
mod tests {
    use super::*;

    fn assert_close(actual: Vec3, expected: Vec3) {
        assert!(
            (actual - expected).length() < 1e-4,
            "{actual} != {expected}"
        );
    }

    #[test]
    fn converts_identity_and_rotated_placement_into_bevy_space() {
        let identity = PrecipitationTransform {
            translation: [0.0, 0.0, 1024.0],
            ..PrecipitationTransform::IDENTITY
        };
        let transform = system_transform(&identity);

        assert_close(transform.translation, Vec3::new(0.0, 1024.0, 0.0));
        assert_close(transform.rotation * Vec3::Y, Vec3::Y);
        assert_close(transform.rotation * Vec3::X, Vec3::X);

        let rotated = PrecipitationTransform {
            rotation: [[0.0, 1.0, 0.0], [-1.0, 0.0, 0.0], [0.0, 0.0, 1.0]],
            ..PrecipitationTransform::IDENTITY
        };
        let transform = system_transform(&rotated);

        assert_close(transform.rotation * Vec3::X, Vec3::Z);
    }

    #[test]
    fn composes_the_scripted_feet_offset_before_system_placement() {
        let root = PrecipitationTransform {
            translation: [0.0, 0.0, -120.0],
            ..PrecipitationTransform::IDENTITY
        };
        let model = PrecipitationTransform {
            translation: [0.0, 0.0, 1024.0],
            ..PrecipitationTransform::IDENTITY
        };
        let placement = root.then_child(&model);
        let transform = system_transform(&placement);

        assert_close(transform.translation, Vec3::new(0.0, 904.0, 0.0));
        assert_close(
            Vec3::from_array(placement.inverse().apply_point([0.0; 3])),
            Vec3::new(0.0, 0.0, -904.0),
        );
    }
}
