//! First-person camera setup and per-frame projection updates.

use bevy::camera::{Camera3d, Exposure, Hdr, PerspectiveProjection, Projection};
use bevy::core_pipeline::tonemapping::{DebandDither, Tonemapping};
use bevy::ecs::query::QueryFilter;
use bevy::prelude::*;

use crate::SessionHost;
use crate::image_space::post::ImageSpaceUniform;
use crate::render::{exterior_fog, eye_position};
use crate::scene::assets::to_bevy;
use crate::sky::dome::SkyDome;

/// Default horizontal world FOV before the session supplies its setting.
const DEFAULT_HORIZONTAL_FOV: f32 = 75.0;

/// Fixed vertical/horizontal tangent ratio used by the retail projection.
///
/// The original builds a 4:3 horizontal frustum and derives the vertical
/// tangent as `0.75 * tan(horizontal / 2)`, independent of window aspect.
const VERTICAL_FOV_RATIO: f32 = 0.75;

/// Default camera near plane, matching `fNearDistance`.
const DEFAULT_CAMERA_NEAR: f32 = 5.0;

/// Default camera far plane before the session supplies the scene distance.
const DEFAULT_CAMERA_FAR: f32 = 163_840.0;

/// The first-person camera.
#[derive(Component)]
pub(crate) struct PlayerCamera;

/// Selects the player camera transform while excluding the sky dome root.
#[derive(QueryFilter)]
pub(crate) struct PlayerCameraWithoutSkyDome {
    /// Requires the entity to carry [`PlayerCamera`].
    with_player_camera: With<PlayerCamera>,

    /// Excludes the camera-relative [`SkyDome`] entity.
    without_sky_dome: Without<SkyDome>,
}

/// Selects the sky dome transform while excluding the player camera.
#[derive(QueryFilter)]
pub(crate) struct SkyDomeWithoutPlayerCamera {
    /// Requires the entity to carry [`SkyDome`].
    with_sky_dome: With<SkyDome>,

    /// Excludes the [`PlayerCamera`] entity.
    without_player_camera: Without<PlayerCamera>,
}

/// Spawns the first-person camera.
pub(crate) fn spawn_camera(mut commands: Commands, settings: Res<crate::settings::RenderSettings>) {
    commands.spawn((
        Camera3d::default(),
        Hdr,
        Projection::Perspective(PerspectiveProjection {
            fov: vertical_fov_radians(DEFAULT_HORIZONTAL_FOV),
            near: DEFAULT_CAMERA_NEAR,
            far: DEFAULT_CAMERA_FAR,
            ..PerspectiveProjection::default()
        }),
        settings.msaa(),
        Exposure::default(),
        // The image-space pass converts linear scene colour to stored display
        // values, applies the retail grade and dithers before presentation.
        Tonemapping::None,
        DebandDither::Disabled,
        exterior_fog(),
        ImageSpaceUniform::default(),
        Transform::IDENTITY,
        PlayerCamera,
    ));
}

/// Converts a horizontal FOV in degrees to the retail vertical projection.
pub(crate) fn vertical_fov_radians(horizontal_degrees: f32) -> f32 {
    let half = horizontal_degrees.to_radians() * 0.5;

    2.0 * (half.tan() * VERTICAL_FOV_RATIO).atan()
}

/// Returns the projection far plane that keeps the sky dome visible.
///
/// The session supplies the retail scene far distance, but Bevy uses one
/// projection for the world and the camera-relative sky dome. Keeping the
/// projection beyond twice the sky radius preserves the dome at its full
/// radius instead of pulling it into the loaded cell window.
pub(crate) fn projection_far(scene_far: f32) -> f32 {
    scene_far.max(crate::sky::dome::SKY_RADIUS * 2.0)
}

/// Places the camera and sky dome at the session pose.
pub(crate) fn update_camera(
    host: Option<Res<SessionHost>>,
    mut camera: Query<&mut Transform, PlayerCameraWithoutSkyDome>,
    mut projection: Query<&mut Projection, With<PlayerCamera>>,
    mut dome: Query<&mut Transform, SkyDomeWithoutPlayerCamera>,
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
    let Ok(mut projection) = projection.single_mut() else {
        return;
    };

    update_projection(&host, &mut projection);

    let bevy_eye = apply_camera_view(&mut camera, &host, &pose);

    if let Ok(mut dome) = dome.single_mut() {
        dome.translation = bevy_eye;
    }
}

/// Applies session FOV and near/far settings to the perspective projection.
fn update_projection(host: &SessionHost, projection: &mut Projection) {
    let (fov_degrees, near, far) = host.session.as_ref().map_or(
        (
            DEFAULT_HORIZONTAL_FOV,
            DEFAULT_CAMERA_NEAR,
            DEFAULT_CAMERA_FAR,
        ),
        |session| {
            (
                session.camera_fov_degrees(),
                session.camera_near(),
                session.camera_far(),
            )
        },
    );

    if let Projection::Perspective(perspective) = projection {
        perspective.fov = vertical_fov_radians(fov_degrees);
        perspective.near = near;
        perspective.far = projection_far(far);
    }
}

/// Points the camera at the dialogue or pose target and returns its eye.
fn apply_camera_view(
    camera: &mut Transform,
    host: &SessionHost,
    pose: &openfnv_game::Pose,
) -> Vec3 {
    let dialogue = host
        .session
        .as_ref()
        .and_then(openfnv_game::Session::dialogue_camera);
    let (eye, look) = match dialogue {
        Some(view) => (view.eye, view.target),
        None => (eye_position(pose), look_target(pose)),
    };
    let bevy_eye = to_bevy(eye);
    let bevy_look = to_bevy(look);

    camera.translation = bevy_eye;
    camera.look_at(bevy_look, Vec3::Y);

    bevy_eye
}

/// Returns the point 1000 units along the pose's eye view.
pub(crate) fn look_target(pose: &openfnv_game::Pose) -> openfnv_core::Position {
    let eye = eye_position(pose);
    let rotation = pose.transform.rotation;
    let (yaw_sine, yaw_cosine) = rotation.yaw.sin_cos();
    let (pitch_sine, pitch_cosine) = rotation.pitch.sin_cos();

    openfnv_core::Position::new(
        eye.x - yaw_sine * pitch_cosine * 1000.0,
        eye.y + yaw_cosine * pitch_cosine * 1000.0,
        eye.z + pitch_sine * 1000.0,
    )
}
