//! F3 diagnostic readout and F4 debug panel state.

use crate::ui::{absolute_position, hidden_display};

pub(crate) mod panel;

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

use crate::ui::NodeVisibilityQuery;
use bevy::input::{ButtonInput, keyboard::KeyCode};
use bevy::prelude::*;
use openfnv_core::Seconds;
use openfnv_game::Session;

use crate::SessionHost;

/// Background colour behind the F3 readout and F4 debug panel.
pub(crate) const OVERLAY_BACKGROUND: Color = Color::srgba(0.0, 0.0, 0.0, 0.6);

pub use openfnv_ui::debug::DebugTab;

/// Bevy resource wrapping the debug overlay model owned by `openfnv-ui`.
#[derive(Resource, Debug, Default)]
pub(crate) struct DebugUi {
    /// Shared overlay, panel and F3 readout state model.
    model: openfnv_ui::debug::DebugUi,
}

impl std::ops::Deref for DebugUi {
    type Target = openfnv_ui::debug::DebugUi;

    fn deref(&self) -> &Self::Target {
        &self.model
    }
}

impl std::ops::DerefMut for DebugUi {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.model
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
                position_type: absolute_position(),
                top: Val::Px(8.0),
                left: Val::Px(8.0),
                padding: UiRect::all(Val::Px(8.0)),
                display: hidden_display(),
                ..Node::default()
            },
            BackgroundColor(OVERLAY_BACKGROUND),
            Visibility::Hidden,
            DebugOverlayRoot,
        ))
        .with_children(|parent| {
            parent.spawn((
                crate::ui::empty_text(),
                crate::ui::font(16.0),
                TextColor(Color::WHITE),
                DebugText,
            ));
        });
}

/// Toggles the F3 overlay and F4 debug panel.
pub(crate) fn toggle(keys: Res<ButtonInput<KeyCode>>, mut ui: ResMut<DebugUi>) {
    if keys.just_pressed(KeyCode::F3) {
        ui.toggle_overlay();
    }

    if keys.just_pressed(KeyCode::F4) {
        ui.toggle_panel();
    }
}

/// Polls the frame rate once per second and rewrites the visible F3 readout.
pub(crate) fn update(
    time: Res<Time>,
    host: Option<Res<SessionHost>>,
    mut ui: ResMut<DebugUi>,
    mut roots: Query<NodeVisibilityQuery, With<DebugOverlayRoot>>,
    mut text: Query<&mut Text, With<DebugText>>,
) {
    ui.update_fps(Seconds::new(time.delta_secs()));

    if let Ok(mut root) = roots.single_mut() {
        crate::ui::set_visibility(ui.overlay_visible(), &mut root.node, &mut root.visibility);
    }

    if !ui.overlay_visible() {
        return;
    }

    let key = readout_key(host.as_deref(), ui.fps());

    if ui.readout_matches(key) {
        return;
    }

    let next = readout(host.as_deref(), ui.fps());
    ui.set_readout(key, next);

    if let Ok(mut text) = text.single_mut() {
        text.0.clear();
        text.0.push_str(ui.readout_text());
    }
}

/// Builds a cheap key for every value displayed by the F3 readout.
fn readout_key(host: Option<&SessionHost>, fps: f32) -> u64 {
    let mut hasher = DefaultHasher::new();
    fps.to_bits().hash(&mut hasher);

    if let Some(host) = host {
        host.input.sprint.hash(&mut hasher);

        if let Some(pose) = host.pose() {
            pose.cell.raw().hash(&mut hasher);
            pose.transform.position.x.to_bits().hash(&mut hasher);
            pose.transform.position.y.to_bits().hash(&mut hasher);
            pose.transform.position.z.to_bits().hash(&mut hasher);
            pose.transform.rotation.pitch.to_bits().hash(&mut hasher);
            pose.transform.rotation.roll.to_bits().hash(&mut hasher);
            pose.transform.rotation.yaw.to_bits().hash(&mut hasher);
        }

        if let Some(session) = host.session.as_ref() {
            session.game_hour().hours().to_bits().hash(&mut hasher);
            session.is_flying().hash(&mut hasher);
            session.move_speed().to_bits().hash(&mut hasher);
            session
                .weather_frame()
                .current
                .map(|form| form.slot())
                .hash(&mut hasher);
            session
                .weather_frame()
                .previous
                .map(|form| form.slot())
                .hash(&mut hasher);
            session.loaded_cell_count().hash(&mut hasher);
        }
    }

    hasher.finish()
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
    session.with_world(|world| place_labels_in(world, session, x, y))
}

/// Resolves the active weather editor ID shown by the F3 readout.
fn weather_label(world: &openfnv_world::World, session: &Session) -> String {
    session
        .weather_frame()
        .current
        .and_then(|form| world.weather_data(form))
        .and_then(|weather| weather.identity.editor_id.as_deref())
        .unwrap_or("--")
        .to_string()
}

/// Resolves F3 place labels with an already-borrowed world snapshot.
fn place_labels_in(world: &openfnv_world::World, session: &Session, x: f32, y: f32) -> PlaceLabels {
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
    let weather = weather_label(world, session);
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
