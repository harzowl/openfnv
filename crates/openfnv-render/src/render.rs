//! Bevy scene, camera, lighting and sky for the world.

use std::sync::Arc;

use bevy::camera::Exposure;
use bevy::ecs::query::QueryData;
use bevy::ecs::system::SystemParam;
use bevy::light::{DirectionalLight, GlobalAmbientLight};
use bevy::pbr::{DistanceFog, FogFalloff};
use bevy::prelude::*;
use bevy::window::{PrimaryWindow, Window};
use openfnv_assets::AssetSource;
use openfnv_core::{Basis, Direction, Position, Rgb};
use openfnv_models::ModelCache;

use crate::SessionHost;
use crate::camera::{spawn_camera, update_camera};
use crate::color::retail_color;
use crate::image_space::post::{ImageSpacePostPlugin, ImageSpaceUniform};
use crate::material::world::WorldMaterial;
use crate::precipitation::PrecipitationMaterialPlugin;
use crate::precipitation::{
    PrecipitationState, WeatherRoot, spawn_weather_root, update_precipitation,
};
use crate::scene::assets::{from_bevy_direction, to_bevy};
pub(crate) use crate::sky::SkyLookFrame;
use crate::sky::atmosphere::fog::FogValues;
use crate::sky::celestial::update_sun_billboards;
use crate::sky::dome::{SkyDomeState, spawn_sky_dome, update_sky_dome};
use crate::sky::{Sky, SkyLook, resolve_sky_look};
use crate::terrain::material::{TerrainMaterial, TerrainUniform};

pub(crate) use crate::camera::PlayerCamera;

/// Bevy's Lambert diffuse factor at perceptual roughness one.
const LAMBERT_DIFFUSE_SCALE: f32 = 1.0 / core::f32::consts::PI;

/// The game archives, inserted by the app.
#[derive(Resource)]
pub struct GameAssets {
    /// The archive source, shared with the background scene and collision workers.
    pub source: Arc<AssetSource>,

    /// Parsed model cache shared by scene and collision streaming.
    models: Arc<ModelCache>,
}

impl GameAssets {
    /// Wraps the game archives so app systems can reach them as a resource.
    #[must_use]
    pub fn new(source: AssetSource) -> Self {
        Self {
            source: Arc::new(source),
            models: Arc::new(ModelCache::default()),
        }
    }

    /// Returns a handle that the scene or collision worker can own.
    #[must_use]
    pub fn source_handle(&self) -> Arc<AssetSource> {
        Arc::clone(&self.source)
    }

    /// Returns the parsed model cache shared by scene and collision workers.
    #[must_use]
    pub fn model_cache_handle(&self) -> Arc<ModelCache> {
        Arc::clone(&self.models)
    }
}

/// Installs the scene worker and the per-frame camera, weather and sky updates.
pub struct OpenFnvRenderPlugin;

impl Plugin for OpenFnvRenderPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<SkyLookFrame>()
            .init_resource::<SkyDomeState>()
            .init_resource::<PrecipitationState>()
            .init_resource::<crate::sky::celestial::stars::StarsState>()
            .init_resource::<crate::sky::celestial::moons_render::MoonsState>()
            .init_resource::<GlobalAmbientLight>()
            .init_resource::<crate::settings::RenderSettings>()
            .init_resource::<crate::appearance::AppearancePreviewState>()
            .insert_resource(ClearColor(Color::BLACK))
            .add_plugins(crate::material::world::WorldMaterialPlugin)
            .add_plugins(crate::sky::atmosphere::SkyAtmospherePlugin)
            .add_plugins(crate::sky::dome::billboard::SkyBillboardPlugin)
            .add_plugins(crate::sky::clouds::cloud::SkyCloudPlugin)
            .add_plugins(crate::sky::celestial::occlusion::SunOcclusionPlugin)
            .add_plugins(PrecipitationMaterialPlugin)
            .add_plugins(ImageSpacePostPlugin)
            .add_plugins(crate::actors::ActorsPlugin)
            .add_plugins(crate::scene::stream::SceneStreamPlugin)
            .add_plugins(crate::terrain::material::TerrainMaterialPlugin)
            .add_plugins(crate::terrain_lod::TerrainLodPlugin)
            .add_systems(
                Startup,
                (
                    spawn_camera,
                    spawn_light,
                    spawn_sky_dome,
                    spawn_weather_root,
                    crate::appearance::setup,
                ),
            )
            .add_systems(Update, crate::appearance::update)
            .add_systems(
                PostUpdate,
                (
                    resolve_sky_look,
                    update_camera,
                    update_weather_root,
                    update_weather,
                    update_terrain_materials,
                    update_sky_dome,
                    update_precipitation,
                    crate::sky::celestial::stars::update_stars,
                    crate::sky::celestial::moons_render::update_moons,
                    update_sun_billboards,
                    update_render_settings,
                    update_present_mode,
                )
                    .chain(),
            );
    }
}

/// Builds the unshadowed directional sun light shared by world and preview cameras.
pub(crate) fn sun_light() -> DirectionalLight {
    DirectionalLight {
        color: Color::WHITE,
        illuminance: sun_illuminance(Exposure::default().exposure()),
        shadow_maps_enabled: false,
        ..DirectionalLight::default()
    }
}

/// Spawns the unshadowed directional light that stands in for the sun.
fn spawn_light(mut commands: Commands) {
    commands.spawn((
        sun_light(),
        crate::sky::celestial::sun::sun_transform(Direction::z_axis()),
    ));
}

/// Places the camera-relative weather root at the camera eye.
fn update_weather_root(
    host: Option<Res<SessionHost>>,
    mut weather: Query<&mut Transform, With<WeatherRoot>>,
) {
    let Some(host) = host else {
        return;
    };
    let Some(pose) = host.pose() else {
        return;
    };
    let eye = to_bevy(eye_position(&pose));

    if let Ok(mut weather) = weather.single_mut() {
        weather.translation = eye;
    }
}

/// Returns the game-space camera eye for a session pose.
pub(crate) fn eye_position(pose: &openfnv_game::Pose) -> Position {
    Position::new(
        pose.transform.position.x,
        pose.transform.position.y,
        pose.transform.position.z + pose.eye_height,
    )
}

/// Returns the camera basis in game axes.
pub(crate) fn camera_axes(rotation: Quat) -> Basis {
    let right = rotation * Vec3::X;
    let up = rotation * Vec3::Y;
    let forward = rotation * Vec3::NEG_Z;

    Basis::new(
        from_bevy_direction(right),
        from_bevy_direction(up),
        from_bevy_direction(forward),
    )
}

/// Directional light component of the weather sun entity.
#[derive(QueryData)]
#[query_data(mutable)]
struct SunLightComponent {
    /// Unshadowed directional light colour and illuminance.
    light: &'static mut DirectionalLight,
}

/// Directional light and transform components of the weather sun entity.
#[derive(QueryData)]
#[query_data(mutable)]
struct SunLightQuery {
    /// Unshadowed directional light colour and illuminance.
    light: SunLightComponent,

    /// World transform placing the directional light.
    transform: &'static mut Transform,
}

/// Bevy targets updated from the active cell's weather.
#[derive(SystemParam)]
struct WeatherOutputs<'w, 's> {
    /// Background clear colour.
    clear: ResMut<'w, ClearColor>,

    /// Global ambient light.
    ambient: ResMut<'w, GlobalAmbientLight>,

    /// Unshadowed directional sun light.
    sun: Query<'w, 's, SunLightQuery>,

    /// Camera distance fog.
    distance_fog: Query<'w, 's, &'static mut DistanceFog, With<PlayerCamera>>,

    /// Camera image-space uniform.
    image_space: Query<'w, 's, &'static mut ImageSpaceUniform, With<PlayerCamera>>,
}

/// Updates the clear colour, distance fog and lights from the active cell.
fn update_weather(
    host: Option<Res<SessionHost>>,
    time: Res<Time>,
    settings: Res<crate::settings::RenderSettings>,
    sky_frame: Res<SkyLookFrame>,
    mut adaptation: Local<crate::image_space::bloom::AdaptationState>,
    mut outputs: WeatherOutputs,
) {
    let Some(host) = host else {
        return;
    };
    let has_session = host.session.is_some();
    let adapt_seconds = adaptation.frame_seconds(has_session, time.delta_secs());

    if !has_session {
        return;
    }

    let _span = tracing::trace_span!("update_weather").entered();
    let look = sky_frame.look();
    let sky = look.map_or_else(Sky::neutral, |look| look.sky);
    let sunlight = look.map_or_else(|| Sky::neutral().sunlight, SkyLook::sunlight);
    let sun_direction = look.map_or(Direction::z_axis(), |look| look.sun_look.light);

    let exposure = Exposure::default().exposure();

    outputs.clear.0 = retail_color(sky.fog);
    outputs.ambient.color = linear_color(sky.ambient);
    outputs.ambient.brightness = ambient_brightness(exposure);

    if let Ok(mut fog) = outputs.distance_fog.single_mut() {
        apply_distance_fog(&mut fog, look.and_then(|look| look.fog));
    }

    if let Ok(mut sun) = outputs.sun.single_mut() {
        sun.light.light.color = linear_color(sunlight);
        sun.light.light.illuminance = sun_illuminance(exposure);
        *sun.transform = crate::sky::celestial::sun::sun_transform(sun_direction);
    }

    apply_image_space_uniform(
        &mut outputs.image_space,
        look,
        adapt_seconds,
        &settings.settings().graphics,
        &settings.settings().debug,
    );
}

/// Applies the current sky lighting to every terrain material.
fn update_terrain_materials(
    sky_frame: Res<SkyLookFrame>,
    mut materials: ResMut<Assets<TerrainMaterial>>,
) {
    let uniform = TerrainUniform::from_look(sky_frame.look_or_neutral());
    let changed: Vec<_> = materials
        .iter()
        .filter(|(_, material)| material.uniform() != uniform)
        .map(|(id, _)| id)
        .collect();

    for id in changed {
        if let Some(mut material) = materials.get_mut(id) {
            material.set_uniform(uniform);
        }
    }
}

/// Writes the resolved image-space grade and frame adaptation time to the camera.
fn apply_image_space_uniform(
    query: &mut Query<&mut ImageSpaceUniform, With<PlayerCamera>>,
    look: Option<&SkyLook>,
    adapt_seconds: f32,
    graphics: &openfnv_settings::Graphics,
    debug: &openfnv_settings::Debug,
) {
    if let Ok(mut uniform) = query.single_mut() {
        let mut next = look.map_or_else(ImageSpaceUniform::default, |look| {
            ImageSpaceUniform::from_look_with_debug(look.image_space, graphics, debug)
        });
        let seconds = if graphics.effects.auto_exposure {
            adapt_seconds
        } else {
            -1.0
        };
        next.set_adapt_seconds(seconds);
        *uniform = next;
    }
}

/// Builds a light colour from normalized retail weather channels.
///
/// Ambient and sunlight are light multipliers rather than display samples, so
/// they stay un-decoded like the original stored-value lighting path.
pub(crate) fn linear_color(channels: Rgb) -> Color {
    Color::linear_rgb(channels.red, channels.green, channels.blue)
}

/// Returns the disabled distance fog used by exterior views.
pub(crate) fn exterior_fog() -> DistanceFog {
    DistanceFog {
        color: Color::NONE,
        falloff: FogFalloff::Linear {
            start: 0.0,
            end: 1.0,
        },
        directional_light_color: Color::NONE,
        directional_light_exponent: 1.0,
    }
}

/// Writes one frame's distance fog into the camera fog uniform.
///
/// Bevy's distance fog cannot apply the falloff exponent, so its colour alpha
/// stays clear and [`WorldMaterial`] applies the retail fog formula from the
/// same uniform. A non-clear directional-light alpha marks fog active for that
/// shader.
pub(crate) fn apply_distance_fog(fog: &mut DistanceFog, interior: Option<FogValues>) {
    let Some(value) = interior else {
        *fog = exterior_fog();

        return;
    };

    let color = value.color();

    fog.color = Color::srgba(color.red, color.green, color.blue, 0.0);
    fog.falloff = FogFalloff::Linear {
        start: value.near(),
        end: value.far(),
    };
    fog.directional_light_color = Color::linear_rgba(0.0, 0.0, 0.0, 1.0);
    fog.directional_light_exponent = value.power();
}

/// Returns the ambient light brightness that maps one normalized retail
/// ambient colour to Bevy's PBR ambient response.
pub(crate) fn ambient_brightness(exposure: f32) -> f32 {
    if exposure <= f32::EPSILON {
        return 0.0;
    }

    (exposure * ambient_diffuse_scale()).recip()
}

/// Returns the directional illuminance that maps one normalized retail
/// sunlight colour to Bevy's Lambert diffuse response.
pub(crate) fn sun_illuminance(exposure: f32) -> f32 {
    if exposure <= f32::EPSILON {
        return 0.0;
    }

    LAMBERT_DIFFUSE_SCALE.recip() * exposure.recip()
}

/// Evaluates Bevy's split-sum alternating sign polynomial for the diffuse
/// ambient BRDF term at perceptual roughness one and `NdotV` one.
///
/// Bevy uses the polynomial when the optional DFG lookup texture feature is
/// disabled, which is the build configuration used here.
fn ambient_diffuse_scale() -> f32 {
    const ROUGHNESS_TERMS: Vec4 = Vec4::from_array([-1.0, -0.0275, -0.572, 0.022]);
    const CONSTANT_TERMS: Vec4 = Vec4::from_array([1.0, 0.0425, 1.04, -0.04]);
    const DFG_LUT_SCALE: f32 = -1.04;
    const MIN_AMBIENT_SCALE: f32 = 0.000_05;

    let roughness: f32 = 1.0;
    let n_dot_v: f32 = 1.0;
    let terms = ROUGHNESS_TERMS * roughness + CONSTANT_TERMS;
    let brdf_polynomial = (terms.x * terms.x).min((-9.28 * n_dot_v).exp2()) * terms.x + terms.y;

    (DFG_LUT_SCALE * brdf_polynomial + terms.z).max(MIN_AMBIENT_SCALE)
}

/// Applies live renderer setting changes to the camera and world materials.
fn update_render_settings(
    settings: Res<crate::settings::RenderSettings>,
    mut cameras: Query<&mut Msaa, With<PlayerCamera>>,
    mut materials: ResMut<Assets<WorldMaterial>>,
) {
    if !settings.is_changed() {
        return;
    }

    let desired = settings.msaa();

    for mut msaa in &mut cameras {
        if *msaa != desired {
            *msaa = desired;
        }
    }

    let enabled = settings.transparency_coverage();
    let ids: Vec<_> = materials.iter().map(|(id, _)| id).collect();

    for id in ids {
        if let Some(mut material) = materials.get_mut(id) {
            material.set_coverage_enabled(enabled);
        }
    }
}

/// Applies live vsync changes to the primary window.
fn update_present_mode(
    settings: Res<crate::settings::RenderSettings>,
    mut windows: Query<&mut Window, With<PrimaryWindow>>,
) {
    if !settings.is_changed() {
        return;
    }

    let desired = settings.present_mode();

    for mut window in &mut windows {
        if window.present_mode != desired {
            window.present_mode = desired;
        }
    }
}
