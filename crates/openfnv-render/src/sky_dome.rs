//! Retail atmosphere and cloud dome rendering.

use std::collections::HashMap;
use std::sync::Arc;

use bevy::ecs::system::SystemParam;
use bevy::math::Affine2;
use bevy::mesh::Mesh;
use bevy::pbr::{MeshMaterial3d, StandardMaterial};
use bevy::prelude::*;
use openfnv_assets::AssetSource;
use openfnv_formats_dds::Dds;
use openfnv_formats_nif::Scene;

use crate::SessionHost;
use crate::Vertex;
use crate::celestial::{SunBillboards, apply_sun_materials, spawn_sun_billboards};
use crate::color::{retail_color, srgb_rgba};
use crate::render::{GameAssets, active_look};
use crate::scene_assets::{image_from_dds, mesh_from_vertices};
use crate::sky::{Sky, SkyLook};
use crate::sky_billboard::SkyBillboardMaterial;
use crate::world_scene::load_scene;

/// Radius of the atmosphere dome in world units.
///
/// The retail dome is a shallow cap, not a full sphere: its top sits at a
/// fraction of its radius. The dome is depth-tested against opaque terrain, so
/// it must sit well beyond the loaded cells at every elevation, not just at the
/// horizon.
pub(crate) const SKY_RADIUS: f32 = 100_000.0;

/// Atmosphere model path inside the mesh archive.
const ATMOSPHERE_MODEL: &str = "Sky\\Atmosphere.nif";

/// Cloud model path inside the mesh archive.
const CLOUDS_MODEL: &str = "Sky\\Clouds.nif";

/// Cloud layers the retail cloud model carries.
const CLOUD_LAYERS: usize = 4;

/// Sort bias for the atmosphere, before every cloud layer.
///
/// Bevy uses `StandardMaterial::depth_bias` both as an additive transparent
/// sort bias and as the GPU depth-bias constant. A large negative bias keeps
/// the atmosphere and clouds behind every other transparent; the dome meshes
/// sit at the sky radius, so opaque world geometry depth-tests in front of them.
const ATMOSPHERE_DEPTH_BIAS: f32 = -2_000_000.0;

/// Sort and depth bias for the first cloud layer.
const CLOUD_DEPTH_BIAS: f32 = -1_000_000.0;

/// Bias step between consecutive cloud layers.
///
/// This exceeds the vertical offset between layer bounds, so model order is
/// kept at every camera pitch.
const CLOUD_DEPTH_STEP: f32 = 100_000.0;

/// The sky dome entity.
#[derive(Component)]
pub(crate) struct SkyDome;

/// The loaded atmosphere and cloud layers.
#[derive(Resource, Default)]
pub(crate) struct SkyDomeState {
    /// Atmosphere geometry, when the model loaded.
    atmosphere: Option<AtmosphereDome>,

    /// Cloud layers in model order.
    clouds: Vec<CloudDome>,

    /// Cloud texture paths already decoded, keyed by archive path.
    textures: HashMap<String, Handle<Image>>,

    /// Game archive source kept for weather texture lookups.
    source: Option<Arc<AssetSource>>,

    /// Palette and weather inputs the current materials were built from.
    pub(crate) last: Option<SkyLook>,

    /// Sun disc and glare billboards, when spawned.
    pub(crate) sun: Option<SunBillboards>,
}

/// Assets updated while rebuilding the sky dome palette.
#[derive(SystemParam)]
pub(crate) struct SkyAssets<'w> {
    /// Shared mesh assets.
    pub(crate) meshes: ResMut<'w, Assets<Mesh>>,

    /// Shared image assets.
    pub(crate) images: ResMut<'w, Assets<Image>>,

    /// Standard sky dome materials.
    pub(crate) materials: ResMut<'w, Assets<StandardMaterial>>,

    /// Sky billboard materials.
    pub(crate) sky_billboards: ResMut<'w, Assets<SkyBillboardMaterial>>,
}

/// One atmosphere mesh and the vertex masks it was built from.
struct AtmosphereDome {
    /// Bevy mesh whose colour attribute is rebuilt per palette.
    mesh: Handle<Mesh>,

    /// Source horizon, lower, upper and fade masks in vertex order.
    masks: Vec<[f32; 4]>,
}

/// One cloud layer and its per-frame scroll state.
struct CloudDome {
    /// Layer material.
    material: Handle<StandardMaterial>,

    /// Texture from the NIF, used when the weather names none.
    default_texture: Option<String>,

    /// UV scroll offset in turns, wrapped to one.
    scroll: f32,
}

/// Spawns the retail atmosphere, clouds and sun under one camera-relative root.
pub(crate) fn spawn_sky_dome(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut sky_billboards: ResMut<Assets<SkyBillboardMaterial>>,
    assets: Option<Res<GameAssets>>,
    mut dome: ResMut<SkyDomeState>,
) {
    let root = commands
        .spawn((Transform::IDENTITY, Visibility::Visible, SkyDome))
        .id();
    let Some(assets) = assets else {
        return;
    };
    dome.source = Some(assets.source.clone());
    dome.sun = Some(spawn_sun_billboards(
        &mut commands,
        &mut meshes,
        &mut sky_billboards,
        root,
    ));

    spawn_sky_models(
        &mut commands,
        &mut meshes,
        &mut materials,
        &assets.source,
        root,
        &mut dome,
    );
}

/// Spawns the atmosphere and cloud models and records the shared sky scale.
fn spawn_sky_models(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    source: &AssetSource,
    root: Entity,
    dome: &mut SkyDomeState,
) {
    let Some(atmosphere) = load_scene(source, ATMOSPHERE_MODEL) else {
        tracing::warn!(model = ATMOSPHERE_MODEL, "atmosphere model missing");
        return;
    };
    let radius = scene_radius(&atmosphere);

    if radius <= 0.0 {
        tracing::warn!(model = ATMOSPHERE_MODEL, "atmosphere model has no radius");
        return;
    }

    let scale = SKY_RADIUS / radius;
    dome.atmosphere = spawn_atmosphere(commands, meshes, materials, &atmosphere, scale, root);

    let Some(clouds) = load_scene(source, CLOUDS_MODEL) else {
        tracing::warn!(model = CLOUDS_MODEL, "cloud model missing");
        return;
    };
    dome.clouds = spawn_clouds(&clouds, commands, meshes, materials, scale, root);

    tracing::info!(
        clouds = dome.clouds.len(),
        atmosphere = dome.atmosphere.is_some(),
        "sky dome ready"
    );
}

/// Spawns the atmosphere mesh with the neutral palette baked in.
fn spawn_atmosphere(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    scene: &Scene,
    scale: f32,
    root: Entity,
) -> Option<AtmosphereDome> {
    let neutral = Sky::neutral();
    let mut result = None;

    for source in &scene.meshes {
        let vertices = sky_vertices(source, scale);
        let masks: Vec<[f32; 4]> = vertices.iter().map(|vertex| vertex.color).collect();
        let Some(bevy_mesh) = mesh_from_vertices(&vertices, &source.geometry.indices, |color| {
            srgb_rgba(neutral.dome_color(color))
        }) else {
            continue;
        };
        let mesh = meshes.add(bevy_mesh);
        let material = materials.add(sky_material(
            Color::WHITE,
            None,
            ATMOSPHERE_DEPTH_BIAS,
            AlphaMode::Blend,
        ));

        commands.spawn((
            Mesh3d(mesh.clone()),
            MeshMaterial3d(material),
            Transform::IDENTITY,
            ChildOf(root),
        ));
        result = Some(AtmosphereDome { mesh, masks });
    }

    result
}

/// Spawns the four cloud layers in model order.
fn spawn_clouds(
    scene: &Scene,
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    scale: f32,
    root: Entity,
) -> Vec<CloudDome> {
    let mut layers = Vec::new();

    for (index, source) in scene.meshes.iter().take(CLOUD_LAYERS).enumerate() {
        let vertices = sky_vertices(source, scale);
        let Some(bevy_mesh) = mesh_from_vertices(&vertices, &source.geometry.indices, |color| {
            [1.0, 1.0, 1.0, color[3]]
        }) else {
            continue;
        };
        let mesh = meshes.add(bevy_mesh);
        let default_texture = source
            .material
            .sky
            .as_ref()
            .map(|sky| sky.texture.as_str())
            .filter(|texture| !texture.is_empty())
            .map(str::to_string);
        let depth_bias = CLOUD_DEPTH_BIAS + index as f32 * CLOUD_DEPTH_STEP;
        let material = materials.add(sky_material(
            Color::WHITE,
            None,
            depth_bias,
            AlphaMode::Blend,
        ));

        commands.spawn((
            Mesh3d(mesh),
            MeshMaterial3d(material.clone()),
            Transform::IDENTITY,
            Visibility::Visible,
            ChildOf(root),
        ));
        layers.push(CloudDome {
            material,
            default_texture,
            scroll: 0.0,
        });
    }

    layers
}

/// Scrolls cloud UVs and rebuilds the dome and cloud materials on palette change.
pub(crate) fn update_sky_dome(
    host: Option<Res<SessionHost>>,
    time: Res<Time>,
    mut assets: SkyAssets,
    mut dome: ResMut<SkyDomeState>,
    mut root: Query<&mut Visibility, With<SkyDome>>,
) {
    let Some(host) = host else {
        return;
    };
    let _span = tracing::trace_span!("update_sky_dome").entered();
    let look = active_look(&host).unwrap_or_else(SkyLook::neutral);
    let delta = time.delta_secs();

    scroll_clouds(&mut dome, &look, delta, &mut assets.materials);

    if dome.last.as_ref() == Some(&look) {
        return;
    }

    if let Ok(mut visibility) = root.single_mut() {
        *visibility = if look.interior {
            Visibility::Hidden
        } else {
            Visibility::Visible
        };
    }

    apply_palette(&mut assets.meshes, &dome, &look);

    if let Some(source) = dome.source.clone() {
        apply_cloud_materials(
            &source,
            &mut assets.images,
            &mut assets.materials,
            &mut dome,
            &look,
        );

        let SkyDomeState { sun, textures, .. } = &mut *dome;
        apply_sun_materials(
            &source,
            &mut assets.images,
            &mut assets.sky_billboards,
            textures,
            sun,
            &look,
        );
    }

    dome.last = Some(look);
}

/// Advances each cloud layer's UV offset by its weather speed.
fn scroll_clouds(
    dome: &mut SkyDomeState,
    look: &SkyLook,
    delta: f32,
    materials: &mut Assets<StandardMaterial>,
) {
    for (index, cloud) in dome.clouds.iter_mut().enumerate() {
        let layer = &look.clouds[index];
        cloud.scroll = (cloud.scroll + layer.speed * delta).rem_euclid(1.0);

        if let Some(mut material) = materials.get_mut(&cloud.material) {
            material.uv_transform = Affine2::from_translation(Vec2::new(cloud.scroll, 0.0));
        }
    }
}

/// Rebuilds the atmosphere vertex colours from the blended palette.
fn apply_palette(meshes: &mut Assets<Mesh>, dome: &SkyDomeState, look: &SkyLook) {
    if let Some(atmosphere) = dome.atmosphere.as_ref()
        && let Some(mut mesh) = meshes.get_mut(&atmosphere.mesh)
    {
        let colors: Vec<[f32; 4]> = atmosphere
            .masks
            .iter()
            .map(|mask| srgb_rgba(look.sky.dome_color(*mask)))
            .collect();
        mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
    }
}

/// Rebuilds each cloud layer's colour and texture from the weather record.
fn apply_cloud_materials(
    source: &AssetSource,
    images: &mut Assets<Image>,
    materials: &mut Assets<StandardMaterial>,
    dome: &mut SkyDomeState,
    look: &SkyLook,
) {
    let SkyDomeState {
        clouds, textures, ..
    } = dome;

    for (index, cloud) in clouds.iter_mut().enumerate() {
        let layer = &look.clouds[index];
        let path = layer
            .texture
            .as_deref()
            .or(cloud.default_texture.as_deref());
        let texture = path.and_then(|path| sky_texture(source, images, textures, path));

        if let Some(mut material) = materials.get_mut(&cloud.material) {
            material.base_color = retail_color(layer.color);
            material.base_color_texture = texture;
        }
    }
}

/// Builds one unlit, double-sided, alpha-blended sky material.
pub(crate) fn sky_material(
    base_color: Color,
    texture: Option<Handle<Image>>,
    depth_bias: f32,
    alpha_mode: AlphaMode,
) -> StandardMaterial {
    StandardMaterial {
        base_color,
        base_color_texture: texture,
        unlit: true,
        alpha_mode,
        cull_mode: None,
        double_sided: true,
        depth_bias,
        perceptual_roughness: 1.0,
        metallic: 0.0,
        reflectance: 0.0,
        ..StandardMaterial::default()
    }
}

/// Returns the largest horizontal radius in a sky scene, in game units.
pub(crate) fn scene_radius(scene: &Scene) -> f32 {
    scene
        .meshes
        .iter()
        .flat_map(Vertex::from_mesh)
        .map(|vertex| vertex.position[0].hypot(vertex.position[1]))
        .fold(0.0, f32::max)
}

/// Returns a model's world-space vertices scaled into the sky radius.
fn sky_vertices(mesh: &openfnv_formats_nif::Mesh, scale: f32) -> Vec<Vertex> {
    Vertex::from_mesh(mesh)
        .into_iter()
        .map(|mut vertex| {
            vertex.position = vertex.position.map(|channel| channel * scale);

            vertex
        })
        .collect()
}

/// Decodes a cloud texture once and returns its image handle.
///
/// Weather paths are relative to `Data\Textures`; NIF fallback paths already
/// name the archive folder, so both lookups are tried.
pub(crate) fn sky_texture(
    source: &AssetSource,
    images: &mut Assets<Image>,
    cache: &mut HashMap<String, Handle<Image>>,
    path: &str,
) -> Option<Handle<Image>> {
    if let Some(handle) = cache.get(path) {
        return Some(handle.clone());
    }

    let bytes = source
        .read_texture(path)
        .or_else(|| source.read_archive_path(path))?;
    let dds = Dds::from_bytes(bytes).ok()?;
    let image = image_from_dds(&dds)?;
    let handle = images.add(image);

    cache.insert(path.to_string(), handle.clone());

    Some(handle)
}
