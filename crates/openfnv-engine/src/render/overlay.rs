//! The F4 debug overlay: FPS, position, cell, colliders, weather, and time.

use bevy::diagnostic::{DiagnosticsStore, FrameTimeDiagnosticsPlugin};
use bevy::{ecs::system::SystemParam, prelude::*};

use crate::physics::GamePhysics;

use super::{CellOverlay, CrosshairState, DebugToggles, InventoryOverlay, SkyWeather};

/// Debug overlay font size, in logical pixels.
const OVERLAY_FONT_SIZE: f32 = 16.0;

/// Debug overlay distance from the window corner, in logical pixels.
pub(super) const OVERLAY_MARGIN_PX: f32 = 12.0;

/// Debug overlay inner padding, in logical pixels.
pub(super) const OVERLAY_PADDING_PX: f32 = 8.0;

/// How often the debug overlay refreshes, in seconds.
const OVERLAY_REFRESH_SECONDS: f32 = 0.25;

/// Debug overlay background colour.
pub(super) const OVERLAY_BACKGROUND: Color = Color::srgba(0.0, 0.0, 0.0, 0.6);

/// Debug overlay text colour.
pub(super) const OVERLAY_TEXT_COLOR: Color = Color::WHITE;

/// Degrees in one full rotation.
const DEGREES_PER_TURN: f32 = 360.0;

/// Angles below this magnitude display as zero instead of negative zero.
const ANGLE_ZERO_EPSILON_DEGREES: f32 = 0.5;

/// Debug overlay text before the first measurement.
const OVERLAY_PLACEHOLDER: &str = "FPS --  pos -- -- --  rot yaw -- pitch --  cell --  region --  inv 0  loot --  combat --  seen --  markers 0  colliders 0  pending 0  weather -- --  vsync --";

/// Control hints shown while the F4 overlay is visible.
const OVERLAY_HINTS: &str = "F3 colliders  F4 overlay  F5 vsync  F6 save  F9 load  F12 screenshot  T time  E loot  I inventory  H gecko\nWASD move  Shift run  Space jump  LMB attack\nV flight  Space/Ctrl up/down  Shift boost";

/// Spawns the hidden debug overlay.
pub(super) fn spawn(mut commands: Commands) {
    commands.spawn((panel(OVERLAY_PLACEHOLDER, OVERLAY_MARGIN_PX), StatsOverlay));
}

/// Builds one debug text panel.
fn panel(text: &str, top: f32) -> impl Bundle {
    (
        Text::new(text),
        TextFont::from_font_size(OVERLAY_FONT_SIZE),
        TextColor(OVERLAY_TEXT_COLOR),
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(top),
            left: Val::Px(OVERLAY_MARGIN_PX),
            padding: UiRect::all(Val::Px(OVERLAY_PADDING_PX)),
            ..default()
        },
        BackgroundColor(OVERLAY_BACKGROUND),
        Visibility::Hidden,
    )
}

/// Spawns the hidden debug inventory panel.
pub(super) fn spawn_inventory(mut commands: Commands) {
    commands.spawn((panel("Inventory", 260.0), InventoryPanel));
}

/// Draws the inventory panel from the game-written resource.
pub(super) fn sync_inventory(
    overlay: Res<InventoryOverlay>,
    mut panels: Query<(&mut Text, &mut Visibility), With<InventoryPanel>>,
) {
    for (mut text, mut visibility) in &mut panels {
        *visibility = if overlay.visible {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };

        if overlay.lines.is_empty() {
            text.0 = "Inventory".to_string();
        } else {
            text.0 = overlay.lines.join("\n");
        }
    }
}

/// Spawns the center-screen debug crosshair.
pub(super) fn spawn_crosshair(mut commands: Commands) {
    commands
        .spawn((Node {
            position_type: PositionType::Absolute,
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            top: Val::Px(0.0),
            left: Val::Px(0.0),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },))
        .with_children(|parent| {
            parent.spawn((
                Text::new("><"),
                TextFont::from_font_size(OVERLAY_FONT_SIZE),
                TextColor(OVERLAY_TEXT_COLOR),
                CrosshairText,
            ));
        });
}

/// Updates the crosshair when an interaction becomes available.
pub(super) fn sync_crosshair(
    state: Res<CrosshairState>,
    mut crosshairs: Query<&mut Text, With<CrosshairText>>,
) {
    let label = if state.interactable { "[><]" } else { "><" };

    for mut text in &mut crosshairs {
        if text.0 != label {
            text.0 = label.to_string();
        }
    }
}

/// Marks the debug crosshair text entity.
#[derive(Component)]
pub(super) struct CrosshairText;

/// Marks the debug inventory text entity.
#[derive(Component)]
pub(super) struct InventoryPanel;

/// Shows or hides the overlay with the `F4` toggle.
pub(super) fn sync_visibility(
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
pub(super) struct OverlayWorld<'w> {
    /// The physics world, when the physics plugin is present.
    physics: Option<Res<'w, GamePhysics>>,

    /// The loaded cell label, when the cell loader ran.
    cell: Option<Res<'w, CellOverlay>>,

    /// The active weather and time-of-day slot.
    weather: Option<Res<'w, SkyWeather>>,
}

/// Per-frame counts shown in the overlay.
#[derive(Debug, Clone, Copy)]
struct OverlayCounts {
    /// Physics colliders in the world.
    colliders: usize,

    /// Cells still queued or partially loaded.
    pending: usize,
}

/// The cell and region labels shown in the overlay.
#[derive(Debug, Clone, Copy)]
struct OverlayPlace<'a> {
    /// The loaded cell label.
    cell: &'a str,

    /// The active region label.
    region: &'a str,

    /// The last loot message.
    loot: &'a str,

    /// The last combat message.
    combat: &'a str,

    /// The number of carried items.
    inventory: usize,

    /// Seen-grid summary.
    seen: &'a str,

    /// Discovered markers.
    markers: usize,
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
    place: OverlayPlace<'_>,
    counts: OverlayCounts,
    vsync: bool,
    weather: &str,
) -> String {
    let angles = ViewAngles::from_rotation(rotation);
    let cell = place.cell;
    let region = place.region;
    let loot = place.loot;
    let combat = place.combat;
    let inventory = place.inventory;
    let seen = place.seen;
    let markers = place.markers;
    let vsync = if vsync { "on" } else { "off" };

    let colliders = counts.colliders;
    let pending = counts.pending;

    format!(
        "FPS {fps:.0}  pos {:.0} {:.0} {:.0}  rot yaw {:.0} pitch {:.0}  cell {cell}  region {region}  inv {inventory}  loot {loot}  combat {combat}  seen {seen}  markers {markers}  colliders {colliders}  pending {pending}  weather {weather}  vsync {vsync}\n{OVERLAY_HINTS}",
        position.x, position.y, position.z, angles.yaw, angles.pitch
    )
}

/// Refreshes the overlay on its own timer.
pub(super) fn refresh(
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
    let label = overlay_text(&world, &diagnostics, camera, &toggles);

    for mut text in &mut text {
        text.0 = label.clone();
    }
}

/// Builds one overlay line from the current world state.
fn overlay_text(
    world: &OverlayWorld<'_>,
    diagnostics: &DiagnosticsStore,
    camera: &GlobalTransform,
    toggles: &DebugToggles,
) -> String {
    let position = camera.translation();
    let colliders = world
        .physics
        .as_ref()
        .map_or(0, |physics| physics.world.colliders.iter().count());
    let pending = world.cell.as_deref().map_or(0, |cell| cell.pending_cells);
    let place = place_labels(world);
    let weather = weather_text(world);
    let fps = diagnostics
        .get(&FrameTimeDiagnosticsPlugin::FPS)
        .and_then(|diagnostic| diagnostic.smoothed());

    fps.map_or_else(
        || OVERLAY_PLACEHOLDER.to_string(),
        |fps| {
            overlay_label(
                fps,
                position,
                camera.rotation(),
                place,
                OverlayCounts { colliders, pending },
                toggles.vsync,
                &weather,
            )
        },
    )
}

/// Returns the cell, region, loot and inventory labels.
fn place_labels<'a>(world: &'a OverlayWorld<'_>) -> OverlayPlace<'a> {
    OverlayPlace {
        cell: world
            .cell
            .as_deref()
            .and_then(|cell| cell.label.as_deref())
            .unwrap_or("--"),
        region: world
            .cell
            .as_deref()
            .and_then(|cell| cell.region.as_deref())
            .unwrap_or("--"),
        loot: world
            .cell
            .as_deref()
            .and_then(|cell| cell.loot.as_deref())
            .unwrap_or("--"),
        combat: world
            .cell
            .as_deref()
            .and_then(|cell| cell.combat.as_deref())
            .unwrap_or("--"),
        inventory: world.cell.as_deref().map_or(0, |cell| cell.inventory),
        seen: world
            .cell
            .as_deref()
            .and_then(|cell| cell.seen.as_deref())
            .unwrap_or("--"),
        markers: world.cell.as_deref().map_or(0, |cell| cell.markers),
    }
}

/// Returns the weather label and transition percentage.
fn weather_text(world: &OverlayWorld<'_>) -> String {
    let label = world
        .weather
        .as_deref()
        .and_then(|weather| weather.label.as_deref())
        .unwrap_or("--");
    let time = world
        .weather
        .as_deref()
        .map_or("--", |weather| weather.time.label());
    let transition = world
        .weather
        .as_deref()
        .and_then(SkyWeather::transition_progress);

    transition.map_or_else(
        || format!("{label} {time}"),
        |progress| format!("{label} {time} {:.0}%", progress * 100.0),
    )
}

/// Marks the debug overlay entity.
#[derive(Component)]
pub(super) struct StatsOverlay;

/// Throttles the debug overlay refresh.
#[derive(Resource)]
pub(super) struct OverlayRefresh {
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
mod tests {
    use std::f32::consts::{FRAC_PI_2, FRAC_PI_6};

    use super::*;

    #[test]
    fn view_angles_start_at_zero() {
        let angles = ViewAngles::from_rotation(Quat::IDENTITY);

        assert_eq!(
            angles,
            ViewAngles {
                yaw: 0.0,
                pitch: 0.0
            }
        );
    }

    #[test]
    fn view_angles_wrap_negative_yaw() {
        let angles = ViewAngles::from_rotation(Quat::from_rotation_y(-FRAC_PI_2));

        assert!((angles.yaw - 270.0).abs() < 0.01);
    }

    #[test]
    fn view_angles_keep_yaw_and_pitch() {
        let rotation = Quat::from_rotation_y(FRAC_PI_2) * Quat::from_rotation_x(FRAC_PI_6);
        let angles = ViewAngles::from_rotation(rotation);

        assert!((angles.yaw - 90.0).abs() < 0.01);
        assert!((angles.pitch - 30.0).abs() < 0.01);
    }

    #[test]
    fn overlay_label_includes_rotation_and_weather() {
        let label = overlay_label(
            60.0,
            Vec3::ZERO,
            Quat::from_rotation_y(FRAC_PI_2),
            OverlayPlace {
                cell: "Goodsprings",
                region: "GSWeatherRegion",
                loot: "Looted 3 from Test",
                combat: "Hit Gecko for 22",
                inventory: 7,
                seen: "12/256",
                markers: 2,
            },
            OverlayCounts {
                colliders: 105,
                pending: 3,
            },
            true,
            "NVWastelandClear day",
        );

        assert!(label.contains("rot yaw 90 pitch 0"), "{label}");
        assert!(label.contains("cell Goodsprings"), "{label}");
        assert!(label.contains("region GSWeatherRegion"), "{label}");
        assert!(label.contains("pending 3"), "{label}");
        assert!(label.contains("weather NVWastelandClear day"), "{label}");
    }
}
