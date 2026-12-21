//! F4 debug panel buttons that cycle weather and precipitation tests.

use crate::ui::{center_align, center_justify, full_percent};

use bevy::ecs::query::QueryData;
use bevy::input::ButtonInput;
use bevy::input::mouse::MouseButton;
use bevy::prelude::*;
use bevy::ui::RelativeCursorPosition;
use openfnv_core::FormId;
use openfnv_data::ClimateWeather;
use openfnv_game::Session;
use openfnv_world::{FormHandle, World};

use crate::SessionHost;
use crate::debug::{DebugTab, DebugUi};
use crate::menu::{BUTTON_BACKGROUND, HOVER_BACKGROUND};

/// Button that cycles through the loaded weather records.
#[derive(Component)]
pub(crate) struct WeatherCycleButton;

/// Spawns the F4 button that cycles the active weather.
pub(super) fn spawn(parent: &mut ChildSpawnerCommands<'_>) {
    parent
        .spawn((
            button_node(),
            BackgroundColor(BUTTON_BACKGROUND),
            RelativeCursorPosition::default(),
            WeatherCycleButton,
        ))
        .with_children(|button| {
            button.spawn(crate::ui::UiText::body("Cycle Weather"));
        });
}

/// Builds the rounded row node for a weather cycle button.
fn button_node() -> Node {
    Node {
        width: full_percent(),
        padding: UiRect::axes(Val::Px(10.0), Val::Px(8.0)),
        justify_content: center_justify(),
        align_items: center_align(),
        border_radius: BorderRadius::all(Val::Px(4.0)),
        ..Node::default()
    }
}

/// Weather cycle button hit target and visibility queried together.
#[derive(QueryData)]
pub(crate) struct WeatherCycleQuery {
    /// Cursor coordinates normalized within the weather cycle button.
    cursor: &'static RelativeCursorPosition,

    /// Declared visibility checked before accepting a click.
    visibility: &'static InheritedVisibility,
}

/// Weather cycle button style inputs updated on hover changes.
#[derive(QueryData)]
#[query_data(mutable)]
pub(crate) struct WeatherCycleHoverQuery {
    /// Cursor coordinates normalized within the weather cycle button.
    cursor: &'static RelativeCursorPosition,

    /// Declared visibility checked before applying hover styling.
    visibility: &'static InheritedVisibility,

    /// Background colour updated for hovered and idle states.
    background: &'static mut BackgroundColor,
}

/// Returns whether the debug panel is open on its Debug page with a click.
fn panel_click(ui: &DebugUi, mouse: &ButtonInput<MouseButton>) -> bool {
    ui.active_tab == (DebugTab::InGame { index: 0 })
        && ui.panel_visible()
        && mouse.just_pressed(MouseButton::Left)
}

/// Cycles weather when the debug panel button is clicked.
pub(crate) fn interact_weather_cycle(
    ui: Res<DebugUi>,
    mouse: Res<ButtonInput<MouseButton>>,
    buttons: Query<WeatherCycleQuery, With<WeatherCycleButton>>,
    mut host: Option<ResMut<SessionHost>>,
) {
    if !panel_click(&ui, &mouse) {
        return;
    }

    let Some(host) = host.as_deref_mut() else {
        return;
    };

    if buttons
        .iter()
        .any(|button| button.visibility.get() && button.cursor.cursor_over)
    {
        cycle_weather(host);
    }
}

/// Refreshes hover highlighting for the weather cycle button.
pub(crate) fn update_hover(mut buttons: Query<WeatherCycleHoverQuery, With<WeatherCycleButton>>) {
    for mut button in &mut buttons {
        let color = match (button.visibility.get(), button.cursor.cursor_over) {
            (true, true) => HOVER_BACKGROUND,
            _ => BUTTON_BACKGROUND,
        };

        if button.background.0 != color {
            button.background.0 = color;
        }
    }
}

/// Forces the next loaded weather, wrapping after the final record.
pub(crate) fn cycle_weather(host: &mut SessionHost) {
    let Some(session) = host.session.as_mut() else {
        return;
    };

    let next = session.with_world(|world| {
        let weathers = active_weather_ids(world, session);

        next_weather_id(world, session.weather_frame().current, &weathers)
    });

    if let Some(next) = next {
        session.force_weather(next, true);
    }
}

/// Collects active climate and region weathers, then other precipitation
/// weathers so add-on rain remains reachable from the debug control.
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
        && let Some(hit) =
            world.cell_region_at_handle(session.cell(), worldspace, pose.transform.position)
    {
        push_weather_ids(world, &hit.region.weathers, &mut ids);
    }

    append_precipitation_weathers(world, &mut ids);

    ids
}

/// Appends loaded rain or snow weathers that no active list already provides.
fn append_precipitation_weathers(world: &World, ids: &mut Vec<FormId>) {
    for entry in world.weather_records() {
        let flagged = entry.weather.packed.flags() & 0x0c != 0;
        let has_model = entry
            .weather
            .identity
            .precipitation_model
            .as_deref()
            .is_some_and(|path| !path.is_empty());

        if (flagged || has_model)
            && let Some(form) = world.form_data(entry.handle)
            && !ids.contains(&form.id())
        {
            ids.push(form.id());
        }
    }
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
