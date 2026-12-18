//! Retail atmosphere and cloud dome rendering.

use std::collections::HashMap;
use std::sync::Arc;

use bevy::{
    ecs::system::SystemParam,
    mesh::Mesh,
    pbr::{MeshMaterial3d, StandardMaterial},
    prelude::*,
};
use openfnv_assets::AssetSource;
use openfnv_core::Rgba;
use openfnv_formats_dds::Dds;
use openfnv_formats_nif::Scene;

use crate::SessionHost;
use crate::Vertex;
use crate::color::{scale_color, srgb_rgba};
use crate::render::{GameAssets, SkyLookFrame};
use crate::scene::assets::{image_from_dds, mesh_from_vertices};
use crate::scene::world::load_scene;
use crate::sky::billboard::SkyBillboardMaterial;
use crate::sky::celestial::{SunBillboards, apply_sun_materials, spawn_sun_billboards};
use crate::sky::cloud::SkyCloudMaterial;
use crate::sky::cloud_dome::{
    CloudDome, CloudLayerMarker, apply_cloud_materials, scroll_clouds, spawn_clouds,
};
use crate::sky::{Sky, SkyLook};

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

/// Sort bias for the atmosphere, before every cloud layer.
///
/// Bevy uses `StandardMaterial::depth_bias` both as an additive transparent
/// sort bias and as the GPU depth-bias constant. A large negative bias keeps
/// the atmosphere and clouds behind every other transparent; the dome meshes
/// sit at the sky radius, so opaque world geometry depth-tests in front of them.
const ATMOSPHERE_DEPTH_BIAS: f32 = -2_000_000.0;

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

    /// Whether the last sky materials used the HDR glare selection.
    last_hdr: bool,
}

/// Assets updated while rebuilding the sky dome palette.
#[derive(SystemParam)]
pub(crate) struct SkyAssets<'w> {
    /// Shared mesh assets.
    pub(crate) meshes: ResMut<'w, Assets<Mesh>>,

    /// Shared image assets.
    pub(crate) images: ResMut<'w, Assets<Image>>,

    /// Sky billboard materials.
    pub(crate) sky_billboards: ResMut<'w, Assets<SkyBillboardMaterial>>,

    /// Cloud layer materials.
    pub(crate) cloud_materials: ResMut<'w, Assets<SkyCloudMaterial>>,
}

/// Per-frame resources read by the sky dome update.
#[derive(SystemParam)]
pub(crate) struct SkyDomeInputs<'w> {
    /// Walking session host.
    host: Option<Res<'w, SessionHost>>,

    /// Frame timing.
    time: Res<'w, Time>,

    /// Live renderer settings.
    settings: Res<'w, crate::settings::RenderSettings>,

    /// Per-frame resolved sky look from the host world state.
    sky_frame: Res<'w, SkyLookFrame>,
}

/// One atmosphere mesh and the vertex masks it was built from.
struct AtmosphereDome {
    /// Bevy mesh whose colour attribute is rebuilt per palette.
    mesh: Handle<Mesh>,

    /// Source horizon, lower, upper and fade masks in vertex order.
    masks: Vec<Rgba>,
}

/// Spawns the retail atmosphere, clouds and sun under one camera-relative root.
pub(crate) fn spawn_sky_dome(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut sky_billboards: ResMut<Assets<SkyBillboardMaterial>>,
    mut cloud_materials: ResMut<Assets<SkyCloudMaterial>>,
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
        &mut cloud_materials,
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
    cloud_materials: &mut Assets<SkyCloudMaterial>,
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
    dome.clouds = spawn_clouds(&clouds, commands, meshes, cloud_materials, scale, root);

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
        let masks: Vec<Rgba> = vertices.iter().map(|vertex| vertex.color).collect();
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

/// Scrolls cloud UVs and rebuilds the dome and cloud materials on palette change.
pub(crate) fn update_sky_dome(
    inputs: SkyDomeInputs,
    mut assets: SkyAssets,
    mut dome: ResMut<SkyDomeState>,
    mut root: Query<&mut Visibility, (With<SkyDome>, Without<CloudLayerMarker>)>,
    mut cloud_visibility: Query<&mut Visibility, With<CloudLayerMarker>>,
) {
    if inputs.host.is_none() {
        return;
    }

    let _span = tracing::trace_span!("update_sky_dome").entered();
    let look = inputs.sky_frame.look_or_neutral();
    let hdr = inputs.settings.settings().graphics.auto_exposure;
    let delta = inputs.time.delta_secs();

    scroll_clouds(&mut dome.clouds, look, delta, &mut assets.cloud_materials);

    if dome.last.as_ref() == Some(look) && dome.last_hdr == hdr {
        return;
    }

    if let Ok(mut visibility) = root.single_mut() {
        *visibility = if look.interior {
            Visibility::Hidden
        } else {
            Visibility::Visible
        };
    }

    apply_palette(&mut assets.meshes, &dome, look);
    apply_sky_materials(&mut assets, &mut dome, &mut cloud_visibility, look, hdr);

    dome.last = Some(look.clone());
    dome.last_hdr = hdr;
}

/// Rebuilds cloud and sun materials after the palette or HDR mode changes.
fn apply_sky_materials(
    assets: &mut SkyAssets,
    dome: &mut SkyDomeState,
    cloud_visibility: &mut Query<&mut Visibility, With<CloudLayerMarker>>,
    look: &SkyLook,
    hdr: bool,
) {
    let Some(source) = dome.source.clone() else {
        return;
    };
    let SkyDomeState {
        clouds,
        textures,
        sun,
        ..
    } = dome;
    apply_cloud_materials(
        &source,
        &mut assets.images,
        &mut assets.cloud_materials,
        cloud_visibility,
        clouds,
        textures,
        look,
    );
    apply_sun_materials(
        &source,
        &mut assets.images,
        &mut assets.sky_billboards,
        textures,
        sun,
        look,
        hdr,
    );
}

/// Rebuilds the atmosphere vertex colours from the blended palette.
fn apply_palette(meshes: &mut Assets<Mesh>, dome: &SkyDomeState, look: &SkyLook) {
    if let Some(atmosphere) = dome.atmosphere.as_ref()
        && let Some(mut mesh) = meshes.get_mut(&atmosphere.mesh)
    {
        let brightness = look.image_space.sky_brightness;
        let colors: Vec<[f32; 4]> = atmosphere
            .masks
            .iter()
            .map(|mask| srgb_rgba(scale_color(look.sky.dome_color(*mask), brightness)))
            .map(|color| [color.red, color.green, color.blue, color.alpha])
            .collect();
        mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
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
        .map(|vertex| vertex.position.x.hypot(vertex.position.y))
        .fold(0.0, f32::max)
}

/// Returns a model's world-space vertices scaled into the sky radius.
pub(crate) fn sky_vertices(mesh: &openfnv_formats_nif::Mesh, scale: f32) -> Vec<Vertex> {
    Vertex::from_mesh(mesh)
        .into_iter()
        .map(|mut vertex| {
            vertex.position = vertex.position.scaled(scale);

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
    let dds = Dds::from_shared_bytes(bytes).ok()?;
    let image = image_from_dds(&dds)?;
    let handle = images.add(image);

    cache.insert(path.to_string(), handle.clone());

    Some(handle)
}
