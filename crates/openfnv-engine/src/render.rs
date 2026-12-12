//! The windowed render shell: window, camera, lighting, fog, and debug views.

use bevy::core_pipeline::tonemapping::Tonemapping;
use bevy::diagnostic::FrameTimeDiagnosticsPlugin;
use bevy::light::{CascadeShadowConfigBuilder, DirectionalLightShadowMap};
use bevy::log::LogPlugin;
use bevy::prelude::*;
use bevy::window::{PresentMode, WindowPlugin, WindowResolution};

mod controls;
mod hud;
pub use hud::{ActorHud, DamageNumbers, DamagePopup, HudOverlay};
mod overlay;
mod panels;
mod screenshot;
mod sky;
mod sky_time;
mod sky_transition;
mod vsync;
use screenshot::screenshot_on_f12;
pub use sky::{SkyPalette, SkyValues, SkyWeather, WeatherSnapshot};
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
const CAMERA_FAR: f32 = 300_000.0;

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

/// Distance the sun's shadow cascades reach, in game units.
const SHADOW_DISTANCE: f32 = 30_000.0;

/// Far bound of the first shadow cascade, in game units.
const SHADOW_FIRST_CASCADE: f32 = 1_200.0;

/// Number of shadow cascades.
const SHADOW_CASCADES: usize = 4;

/// Edge length of one shadow cascade map, in texels.
const SHADOW_MAP_SIZE: usize = 1024;

/// Most render asset bytes uploaded to the GPU each frame.
///
/// The initial ring uploads its terrain meshes, NIF meshes, and landscape
/// textures during the first frames. A small cap leaves the spawn cell's
/// terrain queued behind the startup LOD and object assets, and the near
/// ground then has no full-detail geometry on screen. This cap still smooths
/// streaming bursts while letting the spawn cell through.
const RENDER_ASSET_UPLOAD_BYTES: usize = 64 * 1024 * 1024;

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

    /// The active region label, or `None` outside every region.
    pub region: Option<String>,

    /// The last loot message.
    pub loot: Option<String>,

    /// The last combat message.
    pub combat: Option<String>,

    /// The number of items the player carries.
    pub inventory: usize,

    /// Total carried weight.
    pub weight: f32,

    /// The current cell's seen-grid summary.
    pub seen: Option<String>,

    /// Discovered map markers.
    pub markers: usize,

    /// Cells still queued or partially loaded.
    pub pending_cells: usize,
}

/// Center-screen interaction crosshair state.
#[derive(Debug, Clone, Copy, Default, Resource)]
pub struct CrosshairState {
    /// Whether an interaction is available.
    pub interactable: bool,
}

/// The debug inventory panel.
#[derive(Debug, Clone, Default, Resource)]
pub struct InventoryOverlay {
    /// Whether the panel is open.
    pub visible: bool,

    /// Lines to draw.
    pub lines: Vec<String>,
}

/// The contents of the container under the crosshair.
#[derive(Debug, Clone, Default, Resource)]
pub struct ContainerOverlay {
    /// Whether the panel should be drawn.
    pub visible: bool,

    /// Lines to draw.
    pub lines: Vec<String>,
}

/// The name of the loose item under the crosshair.
#[derive(Debug, Clone, Default, Resource)]
pub struct ItemHoverOverlay {
    /// Whether the label should be drawn.
    pub visible: bool,

    /// Item name to draw.
    pub label: String,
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

    /// Whether the sun casts drop and self shadows.
    pub shadows: bool,

    /// Fill light in shadows, 0 darkest to 1 brightest.
    pub shadow_fill: f32,

    /// Edge length of each sun shadow cascade map, in texels.
    pub shadow_resolution: usize,
}

impl Default for DebugToggles {
    fn default() -> Self {
        Self {
            collider_gizmos: false,
            stats_overlay: false,
            vsync: true,
            shadows: false,
            shadow_fill: 1.0,
            shadow_resolution: SHADOW_MAP_SIZE,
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
        );
        sky::register(app);
        crate::convert::register_terrain_material(app);
        app.add_plugins(MaterialPlugin::<sky::SkyMaterial>::default())
            .add_plugins(FrameTimeDiagnosticsPlugin::default())
            .insert_resource(ClearColor(SKY_COLOR))
            .insert_resource(bevy::render::render_asset::RenderAssetBytesPerFrame::new(
                RENDER_ASSET_UPLOAD_BYTES,
            ))
            .insert_resource(DirectionalLightShadowMap {
                size: SHADOW_MAP_SIZE,
            })
            .init_resource::<DebugToggles>()
            .init_resource::<CellOverlay>()
            .init_resource::<InventoryOverlay>()
            .init_resource::<ContainerOverlay>()
            .init_resource::<ItemHoverOverlay>()
            .init_resource::<CrosshairState>()
            .init_resource::<HudOverlay>()
            .init_resource::<DamageNumbers>()
            .init_resource::<SkyWeather>()
            .init_resource::<overlay::OverlayRefresh>()
            .add_systems(
                Startup,
                (
                    setup_scene,
                    overlay::spawn,
                    panels::spawn_inventory,
                    panels::spawn_container,
                    panels::spawn_hover,
                    panels::spawn_crosshair,
                    hud::spawn_hud,
                    hud::spawn_actor_panel,
                    controls::spawn_controls,
                ),
            )
            .add_systems(
                Update,
                (
                    toggle_debug_views,
                    toggle_vsync,
                    sky::cycle_time,
                    overlay::sync_visibility,
                    controls::sync_visibility,
                    controls::shadows,
                    controls::shadow_resolution,
                    controls::ring,
                    controls::time,
                    overlay::refresh,
                    panels::sync_inventory,
                    panels::sync_container,
                    panels::sync_hover,
                    panels::sync_crosshair,
                    apply_shadows,
                    screenshot_on_f12,
                ),
            )
            .add_systems(
                Update,
                (
                    hud::sync_hud,
                    hud::sync_actor_panel,
                    hud::sync_actor_name,
                    hud::sync_actor_bar,
                    hud::spawn_damage_numbers,
                    hud::animate_damage_numbers,
                ),
            )
            .add_systems(
                PostUpdate,
                (sky_transition::advance, sky::follow_camera, sky::apply).chain(),
            );
    }
}

/// Fill light in shadows as a share of the sun.
const SHADOW_FILL_SHARE: f32 = 0.25;

/// Applies the overlay's shadow switch and shadow fill.
///
/// The original game has no dynamic sun shadows on static world objects, and
/// a face turned away from the sun is lit by the weather's ambient light, not
/// left black. The fill therefore always applies; the switch only enables the
/// sun's shadow maps for comparison.
fn apply_shadows(
    toggles: Res<DebugToggles>,
    mut shadow_map: ResMut<DirectionalLightShadowMap>,
    mut suns: Query<&mut DirectionalLight, With<sky::SunLight>>,
    mut ambient: Query<&mut AmbientLight, With<FirstPersonCamera>>,
) {
    if shadow_map.size != toggles.shadow_resolution {
        shadow_map.size = toggles.shadow_resolution;
    }

    let fill = SUN_ILLUMINANCE * SHADOW_FILL_SHARE * toggles.shadow_fill;

    for mut light in &mut ambient {
        light.brightness = AMBIENT_BRIGHTNESS + fill;
    }

    for mut sun in &mut suns {
        sun.shadow_maps_enabled = toggles.shadows;
    }
}

fn toggle_debug_views(keys: Res<ButtonInput<KeyCode>>, mut toggles: ResMut<DebugToggles>) {
    if keys.just_pressed(KeyCode::F3) {
        toggles.collider_gizmos = !toggles.collider_gizmos;
    }

    if keys.just_pressed(KeyCode::F4) {
        toggles.stats_overlay = !toggles.stats_overlay;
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
    mut sky_materials: ResMut<Assets<sky::SkyMaterial>>,
) {
    spawn_ground(&mut commands, &mut meshes, &mut materials);
    spawn_cube(&mut commands, &mut meshes, &mut materials);
    spawn_camera(&mut commands);
    spawn_sun(&mut commands);
    sky::spawn(&mut commands, &mut meshes, &mut sky_materials);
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
        CascadeShadowConfigBuilder {
            num_cascades: SHADOW_CASCADES,
            minimum_distance: 0.1,
            maximum_distance: SHADOW_DISTANCE,
            first_cascade_far_bound: SHADOW_FIRST_CASCADE,
            overlap_proportion: 0.2,
        }
        .build(),
        sky::SunLight,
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
