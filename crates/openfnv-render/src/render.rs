//! Bevy scene, camera, lighting and sky for the world.

use std::sync::Arc;

use bevy::camera::{Camera3d, Exposure, Hdr, PerspectiveProjection, Projection};
use bevy::core_pipeline::tonemapping::{DebandDither, Tonemapping};
use bevy::ecs::system::SystemParam;
use bevy::light::{DirectionalLight, GlobalAmbientLight};
use bevy::pbr::{DistanceFog, FogFalloff};
use bevy::prelude::*;
use bevy::window::{PrimaryWindow, Window};
use openfnv_assets::AssetSource;
use openfnv_data::Rotation;

use crate::SessionHost;
use crate::color::retail_color;
use crate::image_space::post::{ImageSpacePostPlugin, ImageSpaceUniform};
use crate::material::world::WorldMaterial;
use crate::precipitation::PrecipitationMaterialPlugin;
use crate::precipitation::{
    PrecipitationState, WeatherRoot, spawn_weather_root, update_precipitation,
};
use crate::scene::assets::to_bevy;
use crate::sky::celestial::update_sun_billboards;
use crate::sky::dome::{SkyDome, SkyDomeState, spawn_sky_dome, update_sky_dome};
use crate::sky::exterior_fog::FogValues;
use crate::sky::{Sky, SkyLook};

/// Camera vertical field of view in degrees.
///
/// Assumption to compare with retail: this uses 60 degrees vertical as the
/// Bevy equivalent of the retail FOV setting; the aspect mapping has not been
/// checked against the oracle.
// TODO(#366): compare the retail FOV and aspect projection against the oracle.
const CAMERA_FOV: f32 = 60.0;

/// Camera near plane in world units, from the retail `fNearDistance` setting.
const CAMERA_NEAR: f32 = 5.0;

/// Camera far plane in world units.
///
/// Assumption to compare with retail: chosen to cover the sky radius; the
/// retail scene-graph far-distance calculation is not used.
// TODO(#366): verify the far plane and depth behavior against retail.
const CAMERA_FAR: f32 = 200_000.0;

/// Bevy's Lambert diffuse factor at perceptual roughness one.
const LAMBERT_DIFFUSE_SCALE: f32 = 1.0 / core::f32::consts::PI;

/// The game archives, inserted by the app.
#[derive(Resource)]
pub struct GameAssets {
    /// The archive source, shared with the background scene and collision workers.
    pub source: Arc<AssetSource>,
}

impl GameAssets {
    /// Wraps the game archives so app systems can reach them as a resource.
    #[must_use]
    pub fn new(source: AssetSource) -> Self {
        Self {
            source: Arc::new(source),
        }
    }

    /// Returns a handle that the scene or collision worker can own.
    #[must_use]
    pub fn source_handle(&self) -> Arc<AssetSource> {
        Arc::clone(&self.source)
    }
}

/// The first-person camera.
#[derive(Component)]
pub(crate) struct PlayerCamera;

/// Installs the scene worker and the per-frame camera, weather and sky updates.
pub struct OpenFnvRenderPlugin;

impl Plugin for OpenFnvRenderPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<SkyDomeState>()
            .init_resource::<PrecipitationState>()
            .init_resource::<crate::PrecipitationTest>()
            .init_resource::<crate::sky::stars::StarsState>()
            .init_resource::<crate::sky::moons_render::MoonsState>()
            .init_resource::<GlobalAmbientLight>()
            .init_resource::<crate::settings::RenderSettings>()
            .insert_resource(ClearColor(Color::BLACK))
            .add_plugins(crate::material::world::WorldMaterialPlugin)
            .add_plugins(crate::sky::billboard::SkyBillboardPlugin)
            .add_plugins(crate::sky::cloud::SkyCloudPlugin)
            .add_plugins(PrecipitationMaterialPlugin)
            .add_plugins(ImageSpacePostPlugin)
            .add_plugins(crate::scene::stream::SceneStreamPlugin)
            .add_systems(
                Startup,
                (
                    spawn_camera,
                    spawn_light,
                    spawn_sky_dome,
                    spawn_weather_root,
                ),
            )
            .add_systems(
                PostUpdate,
                (
                    update_camera,
                    update_weather_root,
                    update_weather,
                    update_sky_dome,
                    update_precipitation,
                    crate::sky::stars::update_stars,
                    crate::sky::moons_render::update_moons,
                    update_sun_billboards,
                    update_render_settings,
                    update_present_mode,
                )
                    .chain(),
            );
    }
}

/// Spawns the first-person camera.
fn spawn_camera(mut commands: Commands, settings: Res<crate::settings::RenderSettings>) {
    commands.spawn((
        Camera3d::default(),
        Hdr,
        Projection::Perspective(PerspectiveProjection {
            fov: CAMERA_FOV.to_radians(),
            near: CAMERA_NEAR,
            far: CAMERA_FAR,
            ..PerspectiveProjection::default()
        }),
        settings.msaa(),
        Exposure::default(),
        Tonemapping::None,
        DebandDither::Disabled,
        exterior_fog(),
        ImageSpaceUniform::default(),
        Transform::IDENTITY,
        PlayerCamera,
    ));
}

/// Spawns the unshadowed directional light that stands in for the sun.
fn spawn_light(mut commands: Commands) {
    commands.spawn((
        DirectionalLight {
            color: Color::WHITE,
            illuminance: sun_illuminance(Exposure::default().exposure()),
            shadow_maps_enabled: false,
            ..DirectionalLight::default()
        },
        crate::sky::sun::sun_transform([0.0, 0.0, 1.0]),
    ));
}

/// Places the camera and sky dome at the session pose.
fn update_camera(
    host: Option<Res<SessionHost>>,
    mut camera: Query<&mut Transform, (With<PlayerCamera>, Without<SkyDome>)>,
    mut dome: Query<&mut Transform, (With<SkyDome>, Without<PlayerCamera>)>,
) {
    let Some(host) = host else {
        return;
    };
    let Some(pose) = host.pose() else {
        return;
    };
    let _span = tracing::trace_span!("update_camera").entered();
    let Ok(mut camera) = camera.single_mut() else {
        return;
    };

    let eye = eye_position(&pose);
    let look = look_target(eye, pose.transform.rotation);
    let eye = to_bevy(eye);
    let look = to_bevy(look);

    camera.translation = eye.into();
    camera.look_at(look.into(), Vec3::Y);

    if let Ok(mut dome) = dome.single_mut() {
        dome.translation = eye.into();
    }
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
        weather.translation = eye.into();
    }
}

/// Returns the game-space camera eye for a session pose.
fn eye_position(pose: &openfnv_game::Pose) -> [f32; 3] {
    [
        pose.transform.position.x,
        pose.transform.position.y,
        pose.transform.position.z + pose.eye_height,
    ]
}

/// Bevy targets updated from the active cell's weather.
#[derive(SystemParam)]
struct WeatherOutputs<'w, 's> {
    /// Background clear colour.
    clear: ResMut<'w, ClearColor>,

    /// Global ambient light.
    ambient: ResMut<'w, GlobalAmbientLight>,

    /// Unshadowed directional sun light.
    sun: Query<'w, 's, (&'static mut DirectionalLight, &'static mut Transform)>,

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
    let look = active_look(&host);
    let sky = look.as_ref().map_or_else(Sky::neutral, |look| look.sky);
    let sunlight = look
        .as_ref()
        .map_or_else(|| Sky::neutral().sunlight, SkyLook::sunlight);
    let sun_direction = look
        .as_ref()
        .map_or([0.0, 0.0, 1.0], |look| look.sun_look.light);

    let exposure = Exposure::default().exposure();

    outputs.clear.0 = retail_color(sky.fog);
    outputs.ambient.color = linear_color(sky.ambient);
    outputs.ambient.brightness = ambient_brightness(exposure);

    if let Ok(mut fog) = outputs.distance_fog.single_mut() {
        apply_distance_fog(&mut fog, look.as_ref().and_then(|look| look.fog));
    }

    if let Ok((mut light, mut transform)) = outputs.sun.single_mut() {
        light.color = linear_color(sunlight);
        light.illuminance = sun_illuminance(exposure);
        *transform = crate::sky::sun::sun_transform(sun_direction);
    }

    apply_image_space_uniform(
        &mut outputs.image_space,
        look.as_ref(),
        adapt_seconds,
        &settings.settings().graphics,
    );
}

/// Writes the resolved image-space grade and frame adaptation time to the camera.
fn apply_image_space_uniform(
    query: &mut Query<&mut ImageSpaceUniform, With<PlayerCamera>>,
    look: Option<&SkyLook>,
    adapt_seconds: f32,
    graphics: &openfnv_settings::Graphics,
) {
    if let Ok(mut uniform) = query.single_mut() {
        let mut next = look.map_or_else(ImageSpaceUniform::default, |look| {
            ImageSpaceUniform::from_look(look.image_space, graphics)
        });
        let seconds = if graphics.auto_exposure {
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
pub(crate) fn linear_color(channels: [f32; 3]) -> Color {
    Color::linear_rgb(channels[0], channels[1], channels[2])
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

    fog.color = Color::srgba(value.color[0], value.color[1], value.color[2], 0.0);
    fog.falloff = FogFalloff::Linear {
        start: value.near,
        end: value.far,
    };
    fog.directional_light_color = Color::linear_rgba(0.0, 0.0, 0.0, 1.0);
    fog.directional_light_exponent = value.power;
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
    const ROUGHNESS_TERMS: Vec4 = Vec4::new(-1.0, -0.0275, -0.572, 0.022);
    const CONSTANT_TERMS: Vec4 = Vec4::new(1.0, 0.0425, 1.04, -0.04);
    const DFG_LUT_SCALE: f32 = -1.04;
    const MIN_AMBIENT_SCALE: f32 = 0.000_05;

    let roughness: f32 = 1.0;
    let n_dot_v: f32 = 1.0;
    let terms = ROUGHNESS_TERMS * roughness + CONSTANT_TERMS;
    let a004 = (terms.x * terms.x).min((-9.28 * n_dot_v).exp2()) * terms.x + terms.y;
    (DFG_LUT_SCALE * a004 + terms.z).max(MIN_AMBIENT_SCALE)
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

/// Resolves the active weather and cloud inputs for the current session.
pub(crate) fn active_look(host: &SessionHost) -> Option<SkyLook> {
    let session = host.session.as_ref()?;

    SkyLook::for_cell_frame_at(
        session.world(),
        session.cell(),
        session.game_hour(),
        session.days_passed(),
        session.weather_frame(),
    )
}

/// Returns the point 1000 units along the pose rotation.
fn look_target(eye: [f32; 3], rotation: Rotation) -> [f32; 3] {
    let (yaw_sine, yaw_cosine) = rotation.yaw.sin_cos();
    let (pitch_sine, pitch_cosine) = rotation.pitch.sin_cos();

    [
        eye[0] - yaw_sine * pitch_cosine * 1000.0,
        eye[1] + yaw_cosine * pitch_cosine * 1000.0,
        eye[2] + pitch_sine * 1000.0,
    ]
}
