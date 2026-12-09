//! The windowed render shell: window, camera, lighting, fog, and debug views.

use bevy::core_pipeline::tonemapping::Tonemapping;
use bevy::diagnostic::{DiagnosticsStore, FrameTimeDiagnosticsPlugin};
use bevy::ecs::system::SystemParam;
use bevy::log::LogPlugin;
use bevy::prelude::*;
use bevy::window::{PresentMode, WindowPlugin, WindowResolution};

use crate::physics::GamePhysics;

mod screenshot;
mod vsync;
use screenshot::screenshot_on_f12;
use vsync::toggle_vsync;

/// The initial window title.
const WINDOW_TITLE: &str = "OpenFNV";

/// The initial window width in physical pixels.
const WINDOW_WIDTH: u32 = 1280;

/// The initial window height in physical pixels.
const WINDOW_HEIGHT: u32 = 720;

/// Vertical field of view, in degrees.
const CAMERA_FOV_DEGREES: f32 = 75.0;

/// Distance to the near clip plane, in game units.
const CAMERA_NEAR: f32 = 4.0;

/// Distance to the far clip plane, in game units.
const CAMERA_FAR: f32 = 16_384.0;

/// Placeholder camera position, in game units.
const CAMERA_POSITION: Vec3 = Vec3::new(0.0, 320.0, 640.0);

/// Placeholder camera look-at point, in game units.
const CAMERA_TARGET: Vec3 = Vec3::new(0.0, 96.0, 0.0);

/// Flat sky colour. Fog uses the same colour so the ground fades into the sky.
const SKY_COLOR: Color = Color::srgb(0.55, 0.68, 0.82);

/// Distance where the linear fog starts, in game units.
const FOG_START: f32 = 3000.0;

/// Distance where the linear fog is fully opaque, in game units.
const FOG_END: f32 = 6000.0;

/// Sun illuminance in lux.
const SUN_ILLUMINANCE: f32 = 10_000.0;

/// Sun rotation as XYZ Euler angles, in degrees.
const SUN_EULER_DEGREES: Vec3 = Vec3::new(-42.0, -23.0, 0.0);

/// Ambient fill colour.
const AMBIENT_COLOR: Color = Color::srgb(0.5, 0.6, 0.8);

/// Ambient fill brightness in candela per square metre.
const AMBIENT_BRIGHTNESS: f32 = 120.0;

/// Edge length of the placeholder ground plane, in game units.
const GROUND_SIZE: f32 = 12_000.0;

/// Placeholder ground colour.
const GROUND_COLOR: Color = Color::srgb(0.33, 0.39, 0.27);

/// Edge length of the placeholder cube, in game units.
const CUBE_SIZE: f32 = 256.0;

/// Placeholder cube colour.
const CUBE_COLOR: Color = Color::srgb(0.78, 0.35, 0.18);

/// Placeholder cube centre, sitting on the ground plane.
const CUBE_CENTER: Vec3 = Vec3::new(0.0, CUBE_SIZE / 2.0, 0.0);

/// Debug overlay font size, in logical pixels.
const OVERLAY_FONT_SIZE: f32 = 16.0;

/// Debug overlay distance from the window corner, in logical pixels.
const OVERLAY_MARGIN_PX: f32 = 12.0;

/// Debug overlay inner padding, in logical pixels.
const OVERLAY_PADDING_PX: f32 = 8.0;

/// How often the debug overlay refreshes, in seconds.
const OVERLAY_REFRESH_SECONDS: f32 = 0.25;

/// Debug overlay background colour.
const OVERLAY_BACKGROUND: Color = Color::srgba(0.0, 0.0, 0.0, 0.6);

/// Debug overlay text colour.
const OVERLAY_TEXT_COLOR: Color = Color::WHITE;

/// Degrees in one full rotation.
const DEGREES_PER_TURN: f32 = 360.0;

/// Angles below this magnitude display as zero instead of negative zero.
const ANGLE_ZERO_EPSILON_DEGREES: f32 = 0.5;

/// Debug overlay text before the first measurement.
const OVERLAY_PLACEHOLDER: &str = "FPS --  pos -- -- --  rot yaw -- pitch --  cell --  colliders 0";

/// Control hints shown while the F4 overlay is visible.
const OVERLAY_HINTS: &str = "F3 colliders  F4 overlay  F5 vsync  F6 save  F9 load  F12 screenshot\nWASD move  Shift run  Space jump\nV flight  Space/Ctrl up/down  Shift boost";

/// Registers the windowed render shell.
pub struct RenderShellPlugin;

/// Marks the render shell camera that the player adopts as its first-person view.
///
/// The render shell keeps the projection, fog, and tonemapping. The player only
/// supplies the eye transform, so the camera is reparented rather than rebuilt.
#[derive(Debug, Clone, Copy, Default, Component)]
pub struct FirstPersonCamera;

/// Marks the placeholder ground and cube that the cell loader removes.
#[derive(Debug, Clone, Copy, Default, Component)]
pub struct RenderPlaceholder;

/// The loaded cell description shown by the `F4` overlay.
#[derive(Debug, Clone, Default, Resource)]
pub struct CellOverlay {
    /// A short cell label, or `None` before a cell loads.
    pub label: Option<String>,
}

/// Debug views that can be toggled at runtime.
#[derive(Debug, Clone, Copy, Resource)]
pub struct DebugToggles {
    /// `F3`: collider gizmos, drawn by the physics stage.
    pub collider_gizmos: bool,

    /// `F4`: the FPS and camera-position overlay.
    pub stats_overlay: bool,

    /// `F5`: whether the window waits for the monitor refresh.
    pub vsync: bool,
}

impl Default for DebugToggles {
    fn default() -> Self {
        Self {
            collider_gizmos: false,
            stats_overlay: false,
            vsync: true,
        }
    }
}

impl Plugin for RenderShellPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: Some(primary_window()),
                    ..default()
                })
                .disable::<LogPlugin>(),
        )
        .add_plugins(FrameTimeDiagnosticsPlugin::default())
        .insert_resource(ClearColor(SKY_COLOR))
        .init_resource::<DebugToggles>()
        .init_resource::<CellOverlay>()
        .init_resource::<OverlayRefresh>()
        .add_systems(Startup, (setup_scene, spawn_overlay))
        .add_systems(
            Update,
            (
                toggle_debug_views,
                toggle_vsync,
                sync_overlay_visibility,
                refresh_overlay,
                screenshot_on_f12,
            ),
        );
    }
}

fn primary_window() -> Window {
    Window {
        title: WINDOW_TITLE.to_string(),
        resolution: WindowResolution::new(WINDOW_WIDTH, WINDOW_HEIGHT),
        resizable: true,
        present_mode: PresentMode::AutoVsync,
        ..default()
    }
}

fn setup_scene(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    spawn_ground(&mut commands, &mut meshes, &mut materials);
    spawn_cube(&mut commands, &mut meshes, &mut materials);
    spawn_camera(&mut commands);
    spawn_sun(&mut commands);
}

fn spawn_ground(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) {
    let mesh = meshes.add(Plane3d::default().mesh().size(GROUND_SIZE, GROUND_SIZE));
    let material = materials.add(GROUND_COLOR);

    commands.spawn((
        Mesh3d(mesh),
        MeshMaterial3d(material),
        Transform::default(),
        RenderPlaceholder,
    ));
}

fn spawn_cube(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) {
    let mesh = meshes.add(Cuboid::new(CUBE_SIZE, CUBE_SIZE, CUBE_SIZE));
    let material = materials.add(CUBE_COLOR);

    commands.spawn((
        Mesh3d(mesh),
        MeshMaterial3d(material),
        Transform::from_translation(CUBE_CENTER),
        RenderPlaceholder,
    ));
}

fn spawn_camera(commands: &mut Commands) {
    commands.spawn((
        Camera3d::default(),
        Camera::default(),
        FirstPersonCamera,
        Msaa::Off,
        Tonemapping::AcesFitted,
        Projection::Perspective(PerspectiveProjection {
            fov: CAMERA_FOV_DEGREES.to_radians(),
            near: CAMERA_NEAR,
            far: CAMERA_FAR,
            ..default()
        }),
        DistanceFog {
            color: SKY_COLOR,
            falloff: FogFalloff::Linear {
                start: FOG_START,
                end: FOG_END,
            },
            ..default()
        },
        AmbientLight {
            color: AMBIENT_COLOR,
            brightness: AMBIENT_BRIGHTNESS,
            ..default()
        },
        Transform::from_translation(CAMERA_POSITION).looking_at(CAMERA_TARGET, Vec3::Y),
    ));
}

fn spawn_sun(commands: &mut Commands) {
    commands.spawn((
        DirectionalLight {
            illuminance: SUN_ILLUMINANCE,
            shadow_maps_enabled: false,
            ..default()
        },
        Transform::from_rotation(sun_rotation()),
    ));
}

fn sun_rotation() -> Quat {
    Quat::from_euler(
        EulerRot::XYZ,
        SUN_EULER_DEGREES.x.to_radians(),
        SUN_EULER_DEGREES.y.to_radians(),
        SUN_EULER_DEGREES.z.to_radians(),
    )
}

fn spawn_overlay(mut commands: Commands) {
    commands.spawn((
        Text::new(OVERLAY_PLACEHOLDER),
        TextFont::from_font_size(OVERLAY_FONT_SIZE),
        TextColor(OVERLAY_TEXT_COLOR),
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(OVERLAY_MARGIN_PX),
            left: Val::Px(OVERLAY_MARGIN_PX),
            padding: UiRect::all(Val::Px(OVERLAY_PADDING_PX)),
            ..default()
        },
        BackgroundColor(OVERLAY_BACKGROUND),
        Visibility::Hidden,
        StatsOverlay,
    ));
}

fn toggle_debug_views(keys: Res<ButtonInput<KeyCode>>, mut toggles: ResMut<DebugToggles>) {
    if keys.just_pressed(KeyCode::F3) {
        toggles.collider_gizmos = !toggles.collider_gizmos;
    }

    if keys.just_pressed(KeyCode::F4) {
        toggles.stats_overlay = !toggles.stats_overlay;
    }
}

fn sync_overlay_visibility(
    toggles: Res<DebugToggles>,
    mut overlay: Query<&mut Visibility, With<StatsOverlay>>,
) {
    let visibility = if toggles.stats_overlay {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    };

    for mut current in &mut overlay {
        *current = visibility;
    }
}

/// World state the overlay reads once per refresh.
#[derive(SystemParam)]
struct OverlayWorld<'w> {
    /// The physics world, when the physics plugin is present.
    physics: Option<Res<'w, GamePhysics>>,

    /// The loaded cell label, when the cell loader ran.
    cell: Option<Res<'w, CellOverlay>>,
}

/// The two view angles the player can change, in degrees.
#[derive(Debug, Clone, Copy, PartialEq)]
struct ViewAngles {
    /// Yaw around world Y, normalized to `0..360`.
    yaw: f32,

    /// Pitch around the local X axis.
    pitch: f32,
}

impl ViewAngles {
    /// Extracts yaw and pitch from a camera rotation, ignoring roll.
    fn from_rotation(rotation: Quat) -> Self {
        let (yaw, pitch, _roll) = rotation.to_euler(EulerRot::YXZ);

        Self {
            yaw: yaw.to_degrees().rem_euclid(DEGREES_PER_TURN),
            pitch: clean_angle(pitch.to_degrees()),
        }
    }
}

/// Converts a near-zero angle to positive zero for display.
fn clean_angle(degrees: f32) -> f32 {
    if degrees.abs() < ANGLE_ZERO_EPSILON_DEGREES {
        0.0
    } else {
        degrees
    }
}

/// Formats the F4 overlay text.
fn overlay_label(
    fps: f64,
    position: Vec3,
    rotation: Quat,
    cell: &str,
    colliders: usize,
    vsync: bool,
) -> String {
    let angles = ViewAngles::from_rotation(rotation);
    let vsync = if vsync { "on" } else { "off" };

    format!(
        "FPS {fps:.0}  pos {:.0} {:.0} {:.0}  rot yaw {:.0} pitch {:.0}  cell {cell}  colliders {colliders}  vsync {vsync}\n{OVERLAY_HINTS}",
        position.x, position.y, position.z, angles.yaw, angles.pitch
    )
}

fn refresh_overlay(
    time: Res<Time>,
    diagnostics: Res<DiagnosticsStore>,
    camera: Query<&GlobalTransform, With<Camera3d>>,
    world: OverlayWorld,
    toggles: Res<DebugToggles>,
    mut refresh: ResMut<OverlayRefresh>,
    mut text: Query<&mut Text, With<StatsOverlay>>,
) {
    if !toggles.stats_overlay {
        return;
    }

    refresh.timer.tick(time.delta());

    if !refresh.timer.just_finished() {
        return;
    }

    let Ok(camera) = camera.single() else {
        return;
    };

    let position = camera.translation();
    let colliders = world
        .physics
        .map_or(0, |physics| physics.world.colliders.iter().count());
    let cell = world
        .cell
        .as_deref()
        .and_then(|cell| cell.label.as_deref())
        .unwrap_or("--");
    let fps = diagnostics
        .get(&FrameTimeDiagnosticsPlugin::FPS)
        .and_then(|diagnostic| diagnostic.smoothed());
    let rotation = camera.rotation();
    let label = fps.map_or_else(
        || OVERLAY_PLACEHOLDER.to_string(),
        |fps| overlay_label(fps, position, rotation, cell, colliders, toggles.vsync),
    );

    for mut text in &mut text {
        text.0 = label.clone();
    }
}

/// Marks the debug overlay entity.
#[derive(Component)]
struct StatsOverlay;

/// Throttles the debug overlay refresh.
#[derive(Resource)]
struct OverlayRefresh {
    timer: Timer,
}

impl Default for OverlayRefresh {
    fn default() -> Self {
        Self {
            timer: Timer::from_seconds(OVERLAY_REFRESH_SECONDS, TimerMode::Repeating),
        }
    }
}

#[cfg(test)]
mod tests;
