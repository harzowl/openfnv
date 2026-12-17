//! F3 diagnostic readout and F4 debug panel state.

pub(crate) mod panel;

use bevy::input::{ButtonInput, keyboard::KeyCode};
use bevy::prelude::*;
use openfnv_game::Session;

use crate::SessionHost;

/// Background colour behind the F3 readout and F4 debug panel.
pub(crate) const OVERLAY_BACKGROUND: Color = Color::srgba(0.0, 0.0, 0.0, 0.6);

/// Category tabs in the F4 debug panel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum DebugTab {
    /// A linked settings page, indexed in the F4 panel's page list.
    InGame {
        /// Index into the debug panel pages.
        index: usize,
    },
}

impl Default for DebugTab {
    fn default() -> Self {
        Self::InGame { index: 0 }
    }
}

/// Diagnostic overlay and debug panel visibility plus one-second frame rate.
#[derive(Resource)]
pub(crate) struct DebugUi {
    /// Whether F3 shows the performance and coordinate overlay.
    pub(crate) overlay_visible: bool,

    /// Whether F4 shows the debug settings panel.
    pub(crate) panel_visible: bool,

    /// Active category tab in the F4 debug panel.
    pub(crate) active_tab: DebugTab,

    /// Frames per second from the last completed one-second poll.
    fps: f32,

    /// Frames counted in the current poll interval.
    fps_frames: u32,

    /// Seconds elapsed in the current poll interval.
    fps_elapsed: f32,
}

impl Default for DebugUi {
    fn default() -> Self {
        Self {
            overlay_visible: false,
            panel_visible: false,
            active_tab: DebugTab::default(),
            fps: 0.0,
            fps_frames: 0,
            fps_elapsed: 0.0,
        }
    }
}

/// The F3 overlay root.
#[derive(Component)]
pub(crate) struct DebugOverlayRoot;

/// The F3 overlay text entity.
#[derive(Component)]
pub(crate) struct DebugText;

/// Spawns the hidden F3 overlay with its own backing panel.
pub(crate) fn setup(mut commands: Commands) {
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(8.0),
                left: Val::Px(8.0),
                padding: UiRect::all(Val::Px(8.0)),
                display: Display::None,
                ..Node::default()
            },
            BackgroundColor(OVERLAY_BACKGROUND),
            Visibility::Hidden,
            DebugOverlayRoot,
        ))
        .with_children(|parent| {
            parent.spawn((
                Text::new(""),
                crate::ui::font(16.0),
                TextColor(Color::WHITE),
                DebugText,
            ));
        });
}

/// Toggles the F3 overlay and F4 debug panel.
pub(crate) fn toggle(keys: Res<ButtonInput<KeyCode>>, mut ui: ResMut<DebugUi>) {
    if keys.just_pressed(KeyCode::F3) {
        ui.overlay_visible = !ui.overlay_visible;
    }

    if keys.just_pressed(KeyCode::F4) {
        ui.panel_visible = !ui.panel_visible;
    }
}

/// Polls the frame rate once per second and rewrites the visible F3 readout.
pub(crate) fn update(
    time: Res<Time>,
    host: Option<Res<SessionHost>>,
    mut ui: ResMut<DebugUi>,
    mut roots: Query<(&mut Node, &mut Visibility), With<DebugOverlayRoot>>,
    mut text: Query<&mut Text, With<DebugText>>,
) {
    update_fps(time.delta_secs(), &mut ui);

    if let Ok((mut node, mut visibility)) = roots.single_mut() {
        crate::ui::set_visibility(ui.overlay_visible, &mut node, &mut visibility);
    }

    if !ui.overlay_visible {
        return;
    }

    let Ok(mut text) = text.single_mut() else {
        return;
    };
    text.0 = readout(host.as_deref(), ui.fps);
}

/// Counts frames and refreshes the FPS value once per second.
fn update_fps(delta: f32, ui: &mut DebugUi) {
    if delta <= 0.0 {
        return;
    }

    ui.fps_frames = ui.fps_frames.saturating_add(1);
    ui.fps_elapsed += delta;

    if ui.fps_elapsed >= 1.0 {
        ui.fps = ui.fps_frames as f32 / ui.fps_elapsed;
        ui.fps_frames = 0;
        ui.fps_elapsed = 0.0;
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
        session.game_hour(),
        if flying { "on" } else { "off" },
        speed,
        if host.input.sprint { "on" } else { "off" },
    )
}

/// Labels for the cell, region, worldspace and weather shown by F3.
struct PlaceLabels {
    /// Cell display name or editor ID.
    cell: String,

    /// Region editor ID at the player position.
    region: String,

    /// Worldspace display name or editor ID.
    worldspace: String,

    /// Active weather editor ID.
    weather: String,

    /// Active climate editor ID.
    climate: String,
}

/// Resolves the F3 place and weather labels from the session world.
fn place_labels(session: &Session, x: f32, y: f32) -> PlaceLabels {
    let world = session.world();
    let cell = world.cell(session.cell());
    let cell_name = cell
        .and_then(|cell| {
            let named = &cell.data().named;

            named.name.as_deref().or(named.editor_id.as_deref())
        })
        .unwrap_or("--")
        .to_string();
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
        .unwrap_or("--")
        .to_string();
    let climate_form = worldspace_form
        .and_then(|form| world.worldspace_data(form))
        .and_then(|space| space.climate)
        .and_then(|id| world.form(id));
    let climate = climate_form
        .and_then(|form| world.climate_data(form))
        .and_then(|climate| climate.editor_id.as_deref())
        .unwrap_or("--")
        .to_string();
    let weather = session
        .weather_frame()
        .current
        .and_then(|form| world.weather_data(form))
        .and_then(|weather| weather.editor_id.as_deref())
        .unwrap_or("--")
        .to_string();
    let region = worldspace_form
        .and_then(|form| world.region_at(form, openfnv_core::Position::new(x, y, 0.0)))
        .and_then(|region| region.editor_id.as_deref())
        .unwrap_or("--")
        .to_string();

    PlaceLabels {
        cell: cell_name,
        region,
        worldspace,
        weather,
        climate,
    }
}
