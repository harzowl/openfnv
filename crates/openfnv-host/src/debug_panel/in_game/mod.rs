//! Dynamic controls for config sections linked to in-game settings pages.
// TODO(#266): replace with the retail settings screens when they land.

use bevy::prelude::*;
use bevy::ui::RelativeCursorPosition;

use crate::SessionHost;
use crate::debug::{DebugTab, DebugUi};
use crate::debug_panel::{ACTIVE_BACKGROUND, BUTTON_BACKGROUND, control_color};
use crate::in_game::{InGameControl, InGameControlKind, InGamePage, InGameSetting};
use openfnv_core::FormId;
use openfnv_data::ClimateWeather;
use openfnv_game::Session;
use openfnv_render::RenderSettings;
use openfnv_world::{FormHandle, World};
pub(crate) mod slider;

/// Filter that keeps toggle-track styling disjoint from knobs, options and fills.
type ToggleTrackFilter = (
    Without<slider::InGameSliderFill>,
    Without<InGameToggleKnob>,
    Without<InGameOptionButton>,
);

/// One clickable in-game setting button.
#[derive(Component)]
pub(crate) struct InGameButton {
    /// Runtime setting changed on click.
    pub(crate) setting: InGameSetting,

    /// Option value for choices; `None` for toggles.
    pub(crate) value: Option<String>,

    /// Sibling fields that disable this control while enabled.
    pub(crate) conflicts: &'static [&'static str],
}

/// Label text dimmed when its control is disabled.
#[derive(Component)]
pub(crate) struct InGameControlLabel {
    /// Runtime setting shown by this label.
    pub(crate) setting: InGameSetting,

    /// Sibling fields that disable this control while enabled.
    pub(crate) conflicts: &'static [&'static str],
}

/// Marks an option button so its active background can be updated.
#[derive(Component)]
pub(crate) struct InGameOptionButton;

/// The sliding switch track for a toggle control.
#[derive(Component)]
pub(crate) struct InGameToggleTrack {
    /// Runtime setting shown by the switch.
    pub(crate) setting: InGameSetting,

    /// Sibling fields that disable this control while enabled.
    pub(crate) conflicts: &'static [&'static str],
}

/// The knob inside a toggle control's switch track.
#[derive(Component)]
pub(crate) struct InGameToggleKnob {
    /// Runtime setting shown by the knob.
    pub(crate) setting: InGameSetting,

    /// Sibling fields that disable this control while enabled.
    pub(crate) conflicts: &'static [&'static str],
}

/// Button that cycles through the loaded weather records.
#[derive(Component)]
pub(crate) struct WeatherCycleButton;

/// Spawns one page worth of linked settings controls.
pub(crate) fn spawn_page(parent: &mut ChildSpawnerCommands<'_>, index: usize, page: &InGamePage) {
    parent
        .spawn((
            super::layout::page_node(false),
            Visibility::Hidden,
            super::TabPage {
                tab: DebugTab::InGame { index },
            },
        ))
        .with_children(|page_node| {
            for control in &page.controls {
                spawn_control(page_node, control);
            }

            if page.title == "Debug" {
                spawn_weather_cycle(page_node);
            }
        });
}

/// Spawns the temporary button that cycles the active weather.
// TODO(#134): remove with the retail console and UI.
fn spawn_weather_cycle(parent: &mut ChildSpawnerCommands<'_>) {
    parent
        .spawn((
            weather_cycle_node(),
            BackgroundColor(BUTTON_BACKGROUND),
            RelativeCursorPosition::default(),
            WeatherCycleButton,
        ))
        .with_children(|button| {
            button.spawn(crate::ui::text("Cycle Weather", 16.0));
        });
}

/// Builds the rounded row node for the weather cycle button.
fn weather_cycle_node() -> Node {
    Node {
        width: Val::Percent(100.0),
        padding: UiRect::axes(Val::Px(10.0), Val::Px(8.0)),
        justify_content: JustifyContent::Center,
        align_items: AlignItems::Center,
        border_radius: BorderRadius::all(Val::Px(4.0)),
        ..Node::default()
    }
}

/// Spawns one control according to its UI element kind.
fn spawn_control(parent: &mut ChildSpawnerCommands<'_>, control: &InGameControl) {
    match &control.kind {
        InGameControlKind::Toggle => spawn_toggle(parent, control),
        InGameControlKind::Slider {
            min,
            max,
            step,
            format,
        } => {
            slider::spawn(parent, control, *min, *max, *step, *format);
        }
        InGameControlKind::Options { options } => spawn_options(parent, control, options),
    }
}

/// Spawns a row with the label on the left and a sliding switch on the right.
fn spawn_toggle(parent: &mut ChildSpawnerCommands<'_>, control: &InGameControl) {
    super::toggle::spawn_row(
        parent,
        &control.label,
        InGameControlLabel {
            setting: control.setting,
            conflicts: control.conflicts,
        },
        InGameButton {
            setting: control.setting,
            value: None,
            conflicts: control.conflicts,
        },
        InGameToggleTrack {
            setting: control.setting,
            conflicts: control.conflicts,
        },
        InGameToggleKnob {
            setting: control.setting,
            conflicts: control.conflicts,
        },
    );
}

/// Spawns a labeled row of option buttons.
fn spawn_options(
    parent: &mut ChildSpawnerCommands<'_>,
    control: &InGameControl,
    options: &[crate::in_game::InGameOption],
) {
    parent.spawn((
        crate::ui::text(&control.label, 16.0),
        InGameControlLabel {
            setting: control.setting,
            conflicts: control.conflicts,
        },
    ));

    parent
        .spawn(Node {
            width: Val::Percent(100.0),
            flex_direction: FlexDirection::Row,
            column_gap: Val::Px(6.0),
            ..Node::default()
        })
        .with_children(|row| {
            for option in options {
                row.spawn((
                    Node {
                        flex_grow: 1.0,
                        padding: UiRect::axes(Val::Px(8.0), Val::Px(6.0)),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..Node::default()
                    },
                    BackgroundColor(BUTTON_BACKGROUND),
                    RelativeCursorPosition::default(),
                    InGameOptionButton,
                    InGameButton {
                        setting: control.setting,
                        value: Some(option.value.clone()),
                        conflicts: control.conflicts,
                    },
                ))
                .with_children(|button| {
                    button.spawn(crate::ui::text(&option.label, 14.0));
                });
            }
        });
}

/// Applies clicks and drags on linked in-game settings controls.
pub(crate) fn interact(
    ui: Res<DebugUi>,
    mouse: Res<ButtonInput<MouseButton>>,
    buttons: Query<(&RelativeCursorPosition, &InGameButton)>,
    resets: Query<(&RelativeCursorPosition, &slider::InGameResetButton)>,
    tracks: Query<(&RelativeCursorPosition, &slider::InGameSliderTrack)>,
    mut settings: Option<ResMut<RenderSettings>>,
    mut dragging: Local<Option<InGameSetting>>,
) {
    let left = MouseButton::Left;
    let active = ui.panel_visible && matches!(ui.active_tab, DebugTab::InGame { .. });

    if !active || !mouse.pressed(left) {
        *dragging = None;
    }

    if !active || (!mouse.just_pressed(left) && dragging.is_none()) {
        return;
    }

    // Borrowing ResMut mutably marks RenderSettings changed; only do it on input.
    let Some(settings) = settings.as_deref_mut() else {
        return;
    };

    if mouse.just_pressed(left) {
        for (cursor, button) in &buttons {
            if cursor.cursor_over && !button.setting.is_disabled(settings, button.conflicts) {
                button.setting.apply(settings, button.value.as_deref());
            }
        }

        for (cursor, reset) in &resets {
            if cursor.cursor_over {
                settings.reset_in_game_value(reset.setting.section, reset.setting.field);
            }
        }
    }

    slider::interact(&mouse, &tracks, &mut dragging, settings);
}

/// Cycles weather when the debug panel button is clicked.
// TODO(#134): remove with the retail console and UI.
pub(crate) fn interact_weather_cycle(
    ui: Res<DebugUi>,
    mouse: Res<ButtonInput<MouseButton>>,
    buttons: Query<(&RelativeCursorPosition, &WeatherCycleButton)>,
    mut host: Option<ResMut<SessionHost>>,
) {
    if ui.active_tab != (DebugTab::InGame { index: 0 })
        || !ui.panel_visible
        || !mouse.just_pressed(MouseButton::Left)
    {
        return;
    }

    let Some(host) = host.as_deref_mut() else {
        return;
    };

    for (cursor, _) in &buttons {
        if cursor.cursor_over {
            cycle_weather(host);
            break;
        }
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

/// Refreshes option selection, toggles and sliders from the live settings.
pub(crate) fn update(
    settings: Option<Res<RenderSettings>>,
    mut labels: Query<(&InGameControlLabel, &mut TextColor)>,
    mut options: Query<(&InGameButton, &mut BackgroundColor), With<InGameOptionButton>>,
    mut tracks: Query<(&InGameToggleTrack, &mut Node, &mut BackgroundColor), ToggleTrackFilter>,
    mut knobs: Query<(&InGameToggleKnob, &mut BackgroundColor), Without<InGameOptionButton>>,
    mut slider_texts: Query<(&slider::InGameSliderText, &mut Text)>,
    mut slider_fills: Query<(&slider::InGameSliderFill, &mut Node), Without<InGameToggleTrack>>,
) {
    let Some(settings) = settings else {
        return;
    };

    update_labels(&settings, &mut labels);
    update_options(&settings, &mut options);

    for (track, mut node, mut background) in &mut tracks {
        let on = track.setting.is_selected(&settings, None);
        let disabled = track.setting.is_disabled(&settings, track.conflicts);
        super::toggle::set_track(&mut node, on);
        super::toggle::set_track_background(&mut background, disabled);
    }

    for (knob, mut background) in &mut knobs {
        let on = knob.setting.is_selected(&settings, None);
        let disabled = knob.setting.is_disabled(&settings, knob.conflicts);
        super::toggle::set_knob(&mut background, on, disabled);
    }

    slider::update(&settings, &mut slider_texts, &mut slider_fills);
}

/// Applies disabled opacity to linked setting labels.
fn update_labels(
    settings: &RenderSettings,
    labels: &mut Query<(&InGameControlLabel, &mut TextColor)>,
) {
    for (label, mut color) in labels {
        let disabled = label.setting.is_disabled(settings, label.conflicts);
        let next = control_color(Color::WHITE, disabled);

        if color.0 != next {
            color.0 = next;
        }
    }
}

/// Refreshes option button selection and disabled opacity.
fn update_options(
    settings: &RenderSettings,
    options: &mut Query<(&InGameButton, &mut BackgroundColor), With<InGameOptionButton>>,
) {
    for (button, mut background) in options {
        let selected = button
            .setting
            .is_selected(settings, button.value.as_deref());
        let disabled = button.setting.is_disabled(settings, button.conflicts);
        let base = if selected {
            ACTIVE_BACKGROUND
        } else {
            BUTTON_BACKGROUND
        };
        let color = control_color(base, disabled);

        if background.0 != color {
            background.0 = color;
        }
    }
}
