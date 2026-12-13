//! The Bevy render integration for the world scene.

use bevy::camera::Camera3d;
use bevy::core_pipeline::core_3d::main_opaque_pass_3d;
use bevy::core_pipeline::schedule::Core3d;
use bevy::core_pipeline::tonemapping::{DebandDither, Tonemapping};
use bevy::prelude::*;
use bevy::render::render_resource::{LoadOp, Operations, RenderPassDescriptor, StoreOp};
use bevy::render::renderer::{RenderContext, RenderDevice, RenderQueue, ViewQuery};
use bevy::render::view::{Msaa, ViewDepthStencilTexture, ViewTarget};
use bevy::render::{ExtractSchedule, MainWorld, RenderApp};
use openfnv_assets::AssetSource;
use openfnv_data::Rotation;
use openfnv_render::{Camera, ColorFormat, FrameRenderer, Sky, WorldScene};

use crate::SessionHost;

/// The game archives, inserted by the app.
#[derive(Resource)]
pub struct GameAssets {
    /// The archive source.
    pub source: AssetSource,
}

impl GameAssets {
    /// Wraps the game archives as a Bevy resource.
    #[must_use]
    pub const fn new(source: AssetSource) -> Self {
        Self { source }
    }
}

/// The uploaded scene and frame state.
#[derive(Resource)]
struct RenderState {
    /// Terrain and static draws.
    scene: WorldScene,

    /// Pipeline cache and camera globals.
    frame: FrameRenderer,

    /// Center cell the scene was built for.
    cell: openfnv_core::FormId,
}

/// The player pose and sky extracted for the camera.
#[derive(Resource, Default)]
struct ViewPose {
    /// The latest session pose.
    pose: Option<openfnv_game::Pose>,

    /// The active weather sky.
    sky: Sky,
}

/// Builds and draws the world scene in Bevy's render world.
pub struct OpenFnvRenderPlugin;

impl Plugin for OpenFnvRenderPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_camera);

        let Some(render_app) = app.get_sub_app_mut(RenderApp) else {
            return;
        };

        render_app
            .init_resource::<ViewPose>()
            .add_systems(ExtractSchedule, (build_scene, extract_pose))
            .add_systems(Core3d, draw_scene.after(main_opaque_pass_3d));
    }
}

/// Spawns the camera whose view target the scene draws into.
// TODO(#134): restore tonemapping with the retail colour path.
fn spawn_camera(mut commands: Commands) {
    commands.spawn((
        Camera3d::default(),
        Msaa::Off,
        Tonemapping::None,
        DebandDither::Disabled,
        Transform::from_xyz(0.0, 0.0, 0.0),
    ));
}

/// Uploads the scene once the render world starts.
// TODO(#134): rebuild on cell change and add streaming.
fn build_scene(
    mut commands: Commands,
    main: Res<MainWorld>,
    device: Res<RenderDevice>,
    queue: Res<RenderQueue>,
    current: Option<Res<RenderState>>,
) {
    let Some(host) = main.get_resource::<SessionHost>() else {
        return;
    };
    let Some(session) = host.session.as_ref() else {
        return;
    };
    let Some(assets) = main.get_resource::<GameAssets>() else {
        return;
    };
    let Some(pose) = session.pose() else {
        return;
    };

    if current
        .as_ref()
        .is_some_and(|current| current.cell == pose.cell)
    {
        return;
    }

    let Some(scene) = WorldScene::build(
        device.wgpu_device(),
        &queue,
        session.world(),
        pose.cell,
        &assets.source,
    ) else {
        return;
    };
    let frame = FrameRenderer::new(device.wgpu_device());

    commands.insert_resource(RenderState {
        scene,
        frame,
        cell: pose.cell,
    });
}

/// Copies the current session pose into the render world.
fn extract_pose(mut commands: Commands, main: Res<MainWorld>) {
    let Some(host) = main.get_resource::<SessionHost>() else {
        return;
    };
    let Some(pose) = host.pose() else {
        return;
    };
    let sky = host.session.as_ref().map_or_else(Sky::neutral, |session| {
        Sky::for_cell(session.world(), session.cell(), session.game_hour())
            .unwrap_or_else(Sky::neutral)
    });

    commands.insert_resource(ViewPose {
        pose: Some(pose),
        sky,
    });
}

/// Returns the point 1000 units along the pose rotation.
///
/// The heading turns the level forward vector and pitch raises it, matching
/// `NiMatrix3::FromEulerAnglesXYZ` applied to the local +Y axis.
fn look_target(eye: [f32; 3], rotation: Rotation) -> [f32; 3] {
    let (yaw_sine, yaw_cosine) = rotation.yaw.sin_cos();
    let (pitch_sine, pitch_cosine) = rotation.pitch.sin_cos();

    [
        eye[0] - yaw_sine * pitch_cosine * 1000.0,
        eye[1] + yaw_cosine * pitch_cosine * 1000.0,
        eye[2] + pitch_sine * 1000.0,
    ]
}

/// Draws the scene into the camera's view target.
fn draw_scene(
    mut ctx: RenderContext,
    targets: ViewQuery<(&ViewTarget, Option<&ViewDepthStencilTexture>)>,
    mut state: ResMut<RenderState>,
    view: Res<ViewPose>,
    device: Res<RenderDevice>,
    queue: Res<RenderQueue>,
) {
    let Some(pose) = view.pose else {
        return;
    };
    let (target, depth_texture) = targets.into_inner();
    let size = target.main_texture().size();
    let aspect = size.width as f32 / size.height as f32;
    let eye = [
        pose.transform.position.x,
        pose.transform.position.y,
        pose.transform.position.z + pose.eye_height,
    ];
    let look = look_target(eye, pose.transform.rotation);
    let camera = Camera::first_person(eye, look, aspect);

    let RenderState { scene, frame, .. } = &mut *state;

    frame.prepare(&queue, &camera, [0.2, 0.2, -1.0], Some(view.sky));
    frame.prepare_sky(&queue, &camera, view.sky);

    let format =
        ColorFormat::from_wgpu(target.main_texture_format()).unwrap_or(ColorFormat::Rgba8Srgb);
    let mut draws = scene.draws();

    for draw in &mut draws {
        draw.key = draw.key.with_color_format(format);
    }

    let depth = depth_attachment(depth_texture);
    let encoder = ctx.command_encoder();
    let mut pass = encoder.begin_render_pass(&RenderPassDescriptor {
        label: Some("openfnv scene"),
        color_attachments: &[Some(target.get_color_attachment())],
        depth_stencil_attachment: depth,
        timestamp_writes: None,
        occlusion_query_set: None,
        multiview_mask: None,
    });

    frame.draw_sky(
        device.wgpu_device(),
        &mut pass,
        target.main_texture_format(),
    );
    frame.draw(device.wgpu_device(), &mut pass, &draws);
}

/// Builds the scene depth attachment from the view texture.
fn depth_attachment(
    depth_texture: Option<&ViewDepthStencilTexture>,
) -> Option<bevy::render::render_resource::RenderPassDepthStencilAttachment<'_>> {
    let depth = depth_texture?;
    let attachment = depth.get_attachment(StoreOp::Store);

    Some(
        bevy::render::render_resource::RenderPassDepthStencilAttachment {
            view: attachment.view,
            depth_ops: Some(Operations {
                load: LoadOp::Clear(1.0),
                store: StoreOp::Store,
            }),
            stencil_ops: attachment.stencil_ops,
        },
    )
}

#[cfg(test)]
mod tests {
    use std::f32::consts::FRAC_PI_2;

    use openfnv_data::Rotation;

    use super::look_target;

    #[test]
    fn look_target_follows_yaw_and_pitch() {
        let eye = [1.0, 2.0, 3.0];

        let level = look_target(eye, Rotation::ZERO);

        assert!((level[0] - eye[0]).abs() < 1e-3);
        assert!((level[1] - eye[1] - 1000.0).abs() < 1e-3);
        assert!((level[2] - eye[2]).abs() < 1e-3);

        let up = look_target(eye, Rotation::new(FRAC_PI_2, 0.0, 0.0));

        assert!((up[2] - eye[2] - 1000.0).abs() < 1e-3);

        let right = look_target(eye, Rotation::yaw(-FRAC_PI_2));

        assert!((right[0] - eye[0] - 1000.0).abs() < 1e-3);
        assert!((right[1] - eye[1]).abs() < 1e-3);
    }
}
