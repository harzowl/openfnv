//! Bevy scene, camera, lighting and sky for the world.

use std::sync::Arc;

use bevy::camera::{Camera3d, PerspectiveProjection, Projection};
use bevy::core_pipeline::tonemapping::{DebandDither, Tonemapping};
use bevy::light::{DirectionalLight, GlobalAmbientLight};
use bevy::pbr::{DistanceFog, FogFalloff};
use bevy::prelude::*;
use bevy::window::{PrimaryWindow, Window};
use openfnv_assets::AssetSource;
use openfnv_data::Rotation;

use crate::SessionHost;
use crate::celestial::update_sun_billboards;
use crate::exterior_fog::FogValues;
use crate::image_space_post::{ImageSpacePostPlugin, ImageSpaceUniform};
use crate::scene_assets::to_bevy;
use crate::sky::{Sky, SkyLook};
use crate::sky_dome::{SkyDome, SkyDomeState, spawn_sky_dome, update_sky_dome};
use crate::world_material::WorldMaterial;

/// Camera vertical field of view in degrees.
const CAMERA_FOV: f32 = 60.0;

/// Camera near plane in world units.
const CAMERA_NEAR: f32 = 5.0;

/// Camera far plane in world units.
const CAMERA_FAR: f32 = 200_000.0;

/// Ambient light brightness in Bevy's physical units.
const AMBIENT_BRIGHTNESS: f32 = 250.0;

/// Ambient light brightness inside a cell, in Bevy's physical units.
const INTERIOR_AMBIENT_BRIGHTNESS: f32 = 1_200.0;

/// Directional light illuminance in Bevy's physical units.
const SUN_ILLUMINANCE: f32 = 12_000.0;

/// Ambient fill for exterior faces turned away from the sun, as a share of
/// the sun.
///
/// The original keeps static world geometry out of dynamic sun shadows and
/// lights it with an unshadowed ambient pass plus the directional pass.
const UNLIT_FILL_SHARE: f32 = 0.25;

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
            .init_resource::<crate::stars::StarsState>()
            .init_resource::<crate::moons_render::MoonsState>()
            .init_resource::<GlobalAmbientLight>()
            .init_resource::<crate::settings::RenderSettings>()
            .insert_resource(ClearColor(Color::BLACK))
            .add_plugins(crate::world_material::WorldMaterialPlugin)
            .add_plugins(ImageSpacePostPlugin)
            .add_plugins(crate::scene_stream::SceneStreamPlugin)
            .add_systems(Startup, (spawn_camera, spawn_light, spawn_sky_dome))
            .add_systems(
                PostUpdate,
                (
                    update_camera,
                    update_weather,
                    update_sky_dome,
                    crate::stars::update_stars,
                    crate::moons_render::update_moons,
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
        Projection::Perspective(PerspectiveProjection {
            fov: CAMERA_FOV.to_radians(),
            near: CAMERA_NEAR,
            far: CAMERA_FAR,
            ..PerspectiveProjection::default()
        }),
        settings.msaa(),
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
            illuminance: SUN_ILLUMINANCE,
            shadow_maps_enabled: false,
            ..DirectionalLight::default()
        },
        crate::sun::sun_transform([0.0, 0.0, 1.0]),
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

    let eye = [
        pose.transform.position.x,
        pose.transform.position.y,
        pose.transform.position.z + pose.eye_height,
    ];
    let look = look_target(eye, pose.transform.rotation);
    let eye = to_bevy(eye);
    let look = to_bevy(look);

    camera.translation = eye.into();
    camera.look_at(look.into(), Vec3::Y);

    if let Ok(mut dome) = dome.single_mut() {
        dome.translation = eye.into();
    }
}

/// Updates the clear colour, distance fog and lights from the active cell.
fn update_weather(
    host: Option<Res<SessionHost>>,
    mut clear: ResMut<ClearColor>,
    mut ambient: ResMut<GlobalAmbientLight>,
    mut sun: Query<(&mut DirectionalLight, &mut Transform)>,
    mut distance_fog: Query<&mut DistanceFog, With<PlayerCamera>>,
    mut image_space: Query<&mut ImageSpaceUniform, With<PlayerCamera>>,
) {
    let Some(host) = host else {
        return;
    };
    let Some(session) = host.session.as_ref() else {
        return;
    };
    let _span = tracing::trace_span!("update_weather").entered();
    let look = active_look(&host);
    let sky = look.as_ref().map_or_else(Sky::neutral, |look| look.sky);
    let sun_direction = look
        .as_ref()
        .map_or([0.0, 0.0, 1.0], |look| look.sun_look.light);

    let interior = session
        .world()
        .cell(session.cell())
        .is_some_and(|cell| cell.worldspace().is_none());

    clear.0 = linear_color(sky.fog);
    ambient.color = linear_color(sky.ambient);
    ambient.brightness = ambient_brightness(interior);

    if let Ok(mut fog) = distance_fog.single_mut() {
        apply_distance_fog(&mut fog, look.as_ref().and_then(|look| look.fog));
    }

    if let Ok((mut light, mut transform)) = sun.single_mut() {
        light.color = linear_color(sky.sunlight);
        light.illuminance = SUN_ILLUMINANCE;
        *transform = crate::sun::sun_transform(sun_direction);
    }

    if let Ok(mut uniform) = image_space.single_mut() {
        *uniform = look
            .as_ref()
            .map_or_else(ImageSpaceUniform::default, |look| {
                ImageSpaceUniform::from_look(look.image_space)
            });
    }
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

    fog.color = Color::linear_rgba(value.color[0], value.color[1], value.color[2], 0.0);
    fog.falloff = FogFalloff::Linear {
        start: value.near,
        end: value.far,
    };
    fog.directional_light_color = Color::linear_rgba(0.0, 0.0, 0.0, 1.0);
    fog.directional_light_exponent = value.power;
}

/// Returns the ambient light brightness for an exterior or interior cell.
pub(crate) fn ambient_brightness(interior: bool) -> f32 {
    if interior {
        INTERIOR_AMBIENT_BRIGHTNESS
    } else {
        AMBIENT_BRIGHTNESS + SUN_ILLUMINANCE * UNLIT_FILL_SHARE
    }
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

/// Builds a linear colour; the channels are not sRGB-encoded.
pub(crate) fn linear_color(channels: [f32; 3]) -> Color {
    Color::linear_rgb(channels[0], channels[1], channels[2])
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
