//! Temporary debug overlay state and F3 readout.
// TODO(#266): remove with the retail console and UI.

use bevy::input::{ButtonInput, keyboard::KeyCode};
use bevy::prelude::*;
use bevy::window::{CursorGrabMode, CursorOptions, PrimaryWindow};

use crate::SessionHost;
use openfnv_game::Session;

/// Background colour behind the F3 readout.
const OVERLAY_BACKGROUND: Color = Color::srgba(0.0, 0.0, 0.0, 0.72);

/// Border colour on debug panels.
pub(crate) const DEBUG_BORDER: Color = Color::srgba(1.0, 1.0, 1.0, 0.28);

/// Corner radius shared by debug controls.
pub(crate) const DEBUG_RADIUS: BorderRadius = BorderRadius::px(4.0, 4.0, 4.0, 4.0);

/// Category tabs in the temporary debug panel.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) enum DebugTab {
    /// Character and flying controls.
    #[default]
    Debug,

    /// Display controls.
    Display,
}

/// Debug UI visibility, category and smoothed frame rate.
#[derive(Resource)]
pub(crate) struct DebugUi {
    /// Whether F3 shows the performance and coordinate overlay.
    pub(crate) overlay_visible: bool,

    /// Whether F4 shows the category panel.
    pub(crate) panel_visible: bool,

    /// Active category tab in the F4 panel.
    pub(crate) active_tab: DebugTab,

    /// Smoothed frames per second.
    fps: f32,

    /// Whether the speed slider is being dragged.
    pub(crate) dragging_speed: bool,

    /// Whether vsync is enabled.
    pub(crate) vsync: bool,
}

impl Default for DebugUi {
    fn default() -> Self {
        Self {
            overlay_visible: false,
            panel_visible: false,
            active_tab: DebugTab::Debug,
            fps: 0.0,
            dragging_speed: false,
            vsync: true,
        }
    }
}

/// The F3 overlay root.
#[derive(Component)]
pub(crate) struct DebugOverlayRoot;

/// The F3 overlay text entity.
#[derive(Component)]
pub(crate) struct DebugText;

/// Spawns the F3 overlay with its own opaque backing panel.
pub(crate) fn setup(mut commands: Commands) {
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(8.0),
                left: Val::Px(8.0),
                padding: UiRect::all(Val::Px(8.0)),
                border: UiRect::all(Val::Px(1.0)),
                border_radius: DEBUG_RADIUS,
                display: Display::None,
                ..Node::default()
            },
            BackgroundColor(OVERLAY_BACKGROUND),
            BorderColor::all(DEBUG_BORDER),
            Visibility::Hidden,
            DebugOverlayRoot,
        ))
        .with_children(|parent| {
            parent.spawn((
                Text::new(""),
                TextFont {
                    font_size: bevy::text::FontSize::Px(16.0),
                    ..TextFont::default()
                },
                TextColor(Color::WHITE),
                DebugText,
            ));
        });
}

/// Toggles the F3 overlay and F4 panel, and releases or locks the cursor with the panel.
pub(crate) fn toggle(
    keys: Res<ButtonInput<KeyCode>>,
    mut ui: ResMut<DebugUi>,
    mut cursors: Query<&mut CursorOptions, With<PrimaryWindow>>,
) {
    if keys.just_pressed(KeyCode::F3) {
        ui.overlay_visible = !ui.overlay_visible;
    }

    if keys.just_pressed(KeyCode::F4) {
        ui.panel_visible = !ui.panel_visible;
        ui.dragging_speed = false;

        for mut cursor in &mut cursors {
            let visible = ui.panel_visible;
            let grab_mode = if visible {
                CursorGrabMode::None
            } else {
                CursorGrabMode::Locked
            };

            if cursor.visible != visible || cursor.grab_mode != grab_mode {
                cursor.visible = visible;
                cursor.grab_mode = grab_mode;
            }
        }
    }
}

/// Smooths the frame rate and rewrites the F3 readout while it is visible.
pub(crate) fn update(
    time: Res<Time>,
    host: Option<Res<SessionHost>>,
    mut ui: ResMut<DebugUi>,
    mut roots: Query<(&mut Node, &mut Visibility), With<DebugOverlayRoot>>,
    mut text: Query<&mut Text, With<DebugText>>,
) {
    update_fps(time.delta_secs(), &mut ui);

    if let Ok((mut node, mut visibility)) = roots.single_mut() {
        set_visibility(ui.overlay_visible, &mut node, &mut visibility);
    }

    if !ui.overlay_visible {
        return;
    }

    let Ok(mut text) = text.single_mut() else {
        return;
    };
    text.0 = readout(host.as_deref(), ui.fps);
}

/// Smooths the frame rate from one frame delta.
fn update_fps(delta: f32, ui: &mut DebugUi) {
    if delta > 0.0 {
        ui.fps = ui.fps * 0.9 + (1.0 / delta) * 0.1;
    }
}

/// Shows or hides one UI root without triggering layout when unchanged.
pub(crate) fn set_visibility(visible: bool, node: &mut Node, visibility: &mut Visibility) {
    let display = if visible {
        Display::Flex
    } else {
        Display::None
    };
    let target = if visible {
        Visibility::Visible
    } else {
        Visibility::Hidden
    };

    if node.display != display {
        node.display = display;
    }

    if *visibility != target {
        *visibility = target;
    }
}

/// Formats the F3 readout from the current session state.
pub(crate) fn readout(host: Option<&SessionHost>, fps: f32) -> String {
    let Some(host) = host else {
        return "no session".to_string();
    };
    let Some(pose) = host.pose() else {
        return "no session".to_string();
    };
    let position = pose.transform.position;
    let rotation = pose.transform.rotation;
    let session = host.session.as_ref();
    let Some(session) = session else {
        return "no session".to_string();
    };
    let labels = place_labels(session, position.x, position.y);
    let flying = session.is_flying();
    let speed = session.move_speed();

    format!(
        "FPS {:.1}\ncell {:08x} {}\nregion {}\nworldspace {}\nweather {}\nclimate {}\npos {:.1} {:.1} {:.1}\nrot {:.3} {:.3} {:.3}\ntime {}\nfly {}\nspeed {:.0}\nsprint {}",
        fps,
        pose.cell.raw(),
        labels.cell,
        labels.region,
        labels.worldspace,
        labels.weather,
        labels.climate,
        position.x,
        position.y,
        position.z,
        rotation.pitch,
        rotation.roll,
        rotation.yaw,
        format_clock(session.game_hour()),
        if flying { "on" } else { "off" },
        speed,
        if host.input.sprint { "on" } else { "off" },
    )
}

/// Labels for the cell, region, worldspace and weather shown by F3.
struct PlaceLabels<'a> {
    /// Cell display name or editor ID.
    cell: &'a str,

    /// Region editor ID at the player position.
    region: &'a str,

    /// Worldspace display name or editor ID.
    worldspace: &'a str,

    /// Active weather editor ID.
    weather: &'a str,

    /// Active climate editor ID.
    climate: &'a str,
}

/// Resolves the F3 place and weather labels from the session world.
fn place_labels<'a>(session: &'a Session, x: f32, y: f32) -> PlaceLabels<'a> {
    let world = session.world();
    let cell = world.cell(session.cell());
    let cell_name = cell
        .and_then(|cell| {
            let named = &cell.data().named;
            named.name.as_deref().or(named.editor_id.as_deref())
        })
        .unwrap_or("--");
    let worldspace_form = cell.and_then(|cell| cell.worldspace());
    let worldspace = worldspace_form
        .and_then(|form| world.worldspace_data(form))
        .and_then(|space| {
            space
                .named
                .name
                .as_deref()
                .or(space.named.editor_id.as_deref())
        })
        .unwrap_or("--");
    let climate_form = worldspace_form
        .and_then(|form| world.worldspace_data(form))
        .and_then(|space| space.climate)
        .and_then(|id| world.form(id));
    let climate = climate_form
        .and_then(|form| world.climate_data(form))
        .and_then(|climate| climate.editor_id.as_deref())
        .unwrap_or("--");
    let weather = climate_form
        .and_then(|form| world.active_weather(form))
        .and_then(|weather| weather.editor_id.as_deref())
        .unwrap_or("--");
    let region = worldspace_form
        .and_then(|form| world.region_at(form, x, y))
        .and_then(|region| region.editor_id.as_deref())
        .unwrap_or("--");

    PlaceLabels {
        cell: cell_name,
        region,
        worldspace,
        weather,
        climate,
    }
}

/// Formats a game hour as a 24-hour `hh:mm` clock.
pub(crate) fn format_clock(hour: f32) -> String {
    let minutes = ((hour.rem_euclid(24.0) * 60.0).floor() as u32).min(1439);
    let hours = minutes / 60;
    let minutes = minutes % 60;

    format!("{hours:02}:{minutes:02}")
}
