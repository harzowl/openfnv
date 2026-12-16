//! Temporary debug panel buttons that cycle weather and precipitation tests.

use bevy::input::ButtonInput;
use bevy::input::mouse::MouseButton;
use bevy::prelude::*;
use bevy::ui::RelativeCursorPosition;
use openfnv_core::FormId;
use openfnv_data::ClimateWeather;
use openfnv_game::Session;
use openfnv_render::PrecipitationTest;
use openfnv_world::{FormHandle, World};

use crate::SessionHost;
use crate::debug::{DebugTab, DebugUi};
use crate::debug::panel::BUTTON_BACKGROUND;

/// Button that cycles through the loaded weather records.
#[derive(Component)]
pub(crate) struct WeatherCycleButton;

/// Button that cycles the temporary precipitation test model.
#[derive(Component)]
pub(crate) struct PrecipitationTestButton;

/// Spawns the temporary button that cycles the active weather.
// TODO(#134): remove with the retail console and UI.
pub(super) fn spawn_weather_cycle(parent: &mut ChildSpawnerCommands<'_>) {
    spawn_cycle_button(parent, WeatherCycleButton, "Cycle Weather");
}

/// Spawns the temporary button that cycles the precipitation test model.
// TODO(#355): remove with scripted weather activators.
pub(super) fn spawn_precipitation_test(parent: &mut ChildSpawnerCommands<'_>) {
    spawn_cycle_button(parent, PrecipitationTestButton, "Cycle Test Precipitation");
}

/// Spawns one temporary debug cycle button.
fn spawn_cycle_button<M: Component>(parent: &mut ChildSpawnerCommands<'_>, marker: M, label: &str) {
    parent
        .spawn((
            button_node(),
            BackgroundColor(BUTTON_BACKGROUND),
            RelativeCursorPosition::default(),
            marker,
        ))
        .with_children(|button| {
            button.spawn(crate::ui::text(label, 16.0));
        });
}

/// Builds the rounded row node for a debug cycle button.
fn button_node() -> Node {
    Node {
        width: Val::Percent(100.0),
        padding: UiRect::axes(Val::Px(10.0), Val::Px(8.0)),
        justify_content: JustifyContent::Center,
        align_items: AlignItems::Center,
        border_radius: BorderRadius::all(Val::Px(4.0)),
        ..Node::default()
    }
}

/// Returns whether the debug panel is open on its Debug page with a click.
fn panel_click(ui: &DebugUi, mouse: &ButtonInput<MouseButton>) -> bool {
    ui.active_tab == (DebugTab::InGame { index: 0 })
        && ui.panel_visible
        && mouse.just_pressed(MouseButton::Left)
}

/// Cycles weather when the debug panel button is clicked.
// TODO(#134): remove with the retail console and UI.
pub(crate) fn interact_weather_cycle(
    ui: Res<DebugUi>,
    mouse: Res<ButtonInput<MouseButton>>,
    buttons: Query<(&RelativeCursorPosition, &WeatherCycleButton)>,
    mut host: Option<ResMut<SessionHost>>,
) {
    if !panel_click(&ui, &mouse) {
        return;
    }

    let Some(host) = host.as_deref_mut() else {
        return;
    };

    if buttons.iter().any(|(cursor, _)| cursor.cursor_over) {
        cycle_weather(host);
    }
}

/// Cycles the temporary precipitation test model when its debug button is clicked.
// TODO(#355): remove with scripted weather activators.
pub(crate) fn interact_precipitation_test(
    ui: Res<DebugUi>,
    mouse: Res<ButtonInput<MouseButton>>,
    buttons: Query<(&RelativeCursorPosition, &PrecipitationTestButton)>,
    mut test: Option<ResMut<PrecipitationTest>>,
) {
    if !panel_click(&ui, &mouse) {
        return;
    }

    let Some(test) = test.as_deref_mut() else {
        return;
    };

    if buttons.iter().any(|(cursor, _)| cursor.cursor_over) {
        test.cycle();
        tracing::info!(
            models = ?test.paths_for_pitch(0.0),
            "precipitation test override"
        );
    }
}

/// Forces the next loaded weather, wrapping after the final record.
pub(crate) fn cycle_weather(host: &mut SessionHost) {
    let Some(session) = host.session.as_mut() else {
        return;
    };

    let next = {
        let world = session.world();
        let weathers = active_weather_ids(world, session);

        next_weather_id(world, session.weather_frame().current, &weathers)
    };

    if let Some(next) = next {
        session.force_weather(next, true);
    }
}

/// Collects weathers referenced by the active climate and weather region.
fn active_weather_ids(world: &World, session: &Session) -> Vec<FormId> {
    let mut ids = Vec::new();
    let Some(worldspace) = world
        .cell(session.cell())
        .and_then(|cell| cell.worldspace())
    else {
        return ids;
    };

    if let Some(climate) = world
        .worldspace_data(worldspace)
        .and_then(|space| space.climate)
        .and_then(|id| world.form(id))
        .and_then(|form| world.climate_data(form))
    {
        push_weather_ids(world, &climate.weathers, &mut ids);
    }

    if let Some(pose) = session.pose()
        && let Some((_, region)) = world.cell_region_at_handle(
            session.cell(),
            worldspace,
            pose.transform.position.x,
            pose.transform.position.y,
        )
    {
        push_weather_ids(world, &region.weathers, &mut ids);
    }

    ids
}

/// Appends loaded weather IDs from a climate or region weather list.
fn push_weather_ids(world: &World, entries: &[ClimateWeather], ids: &mut Vec<FormId>) {
    for entry in entries {
        if ids.contains(&entry.weather) {
            continue;
        }

        if let Some(form) = world.form(entry.weather)
            && world.weather_data(form).is_some()
        {
            ids.push(entry.weather);
        }
    }
}

/// Returns the weather after `current` in load order, wrapping at the end.
fn next_weather_id(
    world: &World,
    current: Option<FormHandle>,
    weathers: &[FormId],
) -> Option<FormId> {
    if weathers.is_empty() {
        return None;
    }

    let current = current
        .and_then(|handle| world.form_data(handle))
        .map(|form| form.id());
    let index = current
        .and_then(|id| weathers.iter().position(|&weather| weather == id))
        .map_or(0, |index| (index + 1) % weathers.len());

    weathers.get(index).copied()
}
