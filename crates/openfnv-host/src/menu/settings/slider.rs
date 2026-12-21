//! Generic linked slider controls for in-game settings pages.

use crate::ui::{
    absolute_position, center_align, center_justify, column_flex, full_percent, grow_flex,
    no_flex_shrink, row_flex, zero_px,
};

use bevy::ecs::query::QueryFilter;
use bevy::prelude::*;
use bevy::ui::RelativeCursorPosition;

use crate::in_game::{InGameControl, InGameSetting, SliderRange};
use crate::menu::{ACTIVE_BACKGROUND, BUTTON_BACKGROUND, HOVER_BACKGROUND};
use openfnv_render::RenderSettings;
use openfnv_settings::UiValue;
use repo_tools::config::UiFormat;

/// Height of a slider track in logical pixels.
const SLIDER_HEIGHT: f32 = 18.0;

/// Background colour of a slider track.
const TRACK_BACKGROUND: Color = Color::srgba(0.15, 0.15, 0.15, 0.9);

/// Background colour of a hovered slider track.
const TRACK_HOVER_BACKGROUND: Color = Color::srgba(0.32, 0.28, 0.18, 0.95);

/// The slider track that receives pointer coordinates.
#[derive(Component)]
pub(crate) struct InGameSliderTrack {
    /// Runtime setting changed by dragging.
    pub(crate) setting: InGameSetting,

    /// Bounds and increment for the slider.
    range: SliderRange,
}

/// The filled portion of an in-game slider.
#[derive(Component)]
pub(crate) struct InGameSliderFill {
    /// Runtime setting shown by the fill.
    pub(crate) setting: InGameSetting,

    /// Bounds and increment for the slider.
    range: SliderRange,
}

/// The compact reset button beside a slider track.
#[derive(Component)]
pub(crate) struct InGameResetButton {
    /// Runtime setting reset to its schema default.
    pub(crate) setting: InGameSetting,
}

/// The value text shown beside a slider label.
#[derive(Component)]
pub(crate) struct InGameSliderText {
    /// Runtime setting shown by the text.
    pub(crate) setting: InGameSetting,

    /// Value increment used to format decimals.
    step: f32,

    /// How the numeric value is formatted.
    format: UiFormat,
}

/// Spawns a labeled slider control with its current value on the right.
pub(crate) fn spawn(
    parent: &mut ChildSpawnerCommands<'_>,
    control: &InGameControl,
    range: SliderRange,
    format: UiFormat,
) {
    parent
        .spawn(Node {
            width: full_percent(),
            flex_direction: column_flex(),
            row_gap: Val::Px(4.0),
            ..Node::default()
        })
        .with_children(|column| {
            spawn_header(column, control, range.step, format);
            spawn_track(column, control.setting, range);
        });
}

/// Spawns the slider's label and value text row.
fn spawn_header(
    parent: &mut ChildSpawnerCommands<'_>,
    control: &InGameControl,
    step: f32,
    format: UiFormat,
) {
    parent
        .spawn(Node {
            width: full_percent(),
            flex_direction: row_flex(),
            justify_content: JustifyContent::SpaceBetween,
            align_items: center_align(),
            ..Node::default()
        })
        .with_children(|line| {
            line.spawn(crate::ui::text(&control.label, 16.0));
            line.spawn((
                Text::default(),
                crate::ui::font(14.0),
                TextColor(Color::WHITE),
                InGameSliderText {
                    setting: control.setting,
                    step,
                    format,
                },
            ));
        });
}

/// Spawns a slider track and its reset button row.
fn spawn_track(parent: &mut ChildSpawnerCommands<'_>, setting: InGameSetting, range: SliderRange) {
    parent
        .spawn(Node {
            width: full_percent(),
            flex_direction: row_flex(),
            align_items: center_align(),
            column_gap: Val::Px(8.0),
            ..Node::default()
        })
        .with_children(|row| {
            row.spawn((
                Node {
                    flex_grow: grow_flex(),
                    height: Val::Px(SLIDER_HEIGHT),
                    ..Node::default()
                },
                BackgroundColor(TRACK_BACKGROUND),
                RelativeCursorPosition::default(),
                InGameSliderTrack { setting, range },
            ))
            .with_children(|track| {
                track.spawn((
                    slider_fill_node(),
                    BackgroundColor(ACTIVE_BACKGROUND),
                    InGameSliderFill { setting, range },
                ));
            });
            spawn_reset_button(row, setting);
        });
}

/// Spawns the compact reset button beside one slider track.
fn spawn_reset_button(parent: &mut ChildSpawnerCommands<'_>, setting: InGameSetting) {
    parent
        .spawn((
            Node {
                flex_shrink: no_flex_shrink(),
                height: Val::Px(SLIDER_HEIGHT),
                padding: UiRect::horizontal(Val::Px(8.0)),
                justify_content: center_justify(),
                align_items: center_align(),
                ..Node::default()
            },
            BackgroundColor(BUTTON_BACKGROUND),
            RelativeCursorPosition::default(),
            InGameResetButton { setting },
        ))
        .with_children(|button| {
            button.spawn(crate::ui::text("Reset", 12.0));
        });
}

/// Builds the filled portion node of a slider track.
fn slider_fill_node() -> Node {
    Node {
        height: Val::Percent(100.0),
        width: Val::Percent(0.0),
        top: zero_px(),
        left: zero_px(),
        position_type: absolute_position(),
        ..Node::default()
    }
}

/// Applies pointer drags to linked slider tracks.
pub(crate) fn interact(
    mouse: &ButtonInput<MouseButton>,
    tracks: &Query<(
        &RelativeCursorPosition,
        &InheritedVisibility,
        &InGameSliderTrack,
    )>,
    dragging: &mut Option<InGameSetting>,
    settings: &mut RenderSettings,
) {
    let left = MouseButton::Left;

    if !mouse.pressed(left) {
        *dragging = None;
    }

    if mouse.just_pressed(left) {
        for (cursor, visibility, track) in tracks {
            if visibility.get() && cursor.cursor_over {
                *dragging = Some(track.setting);
            }
        }
    }

    let Some(setting) = *dragging else {
        return;
    };

    let Some((cursor, visibility, track)) =
        tracks.iter().find(|(_, _, track)| track.setting == setting)
    else {
        return;
    };

    if !visibility.get() {
        *dragging = None;

        return;
    }

    let Some(normalized) = cursor.normalized else {
        return;
    };
    let fraction = (normalized.x + 0.5).clamp(0.0, 1.0);
    let value = value_from_fraction(fraction, track.range);

    settings.set_in_ui_value(setting.section, setting.field, UiValue::Number { value });
}

/// Query over hovered slider track backgrounds.
type SliderHoverQuery<'w, 's> = Query<
    'w,
    's,
    (
        &'static RelativeCursorPosition,
        &'static InheritedVisibility,
        &'static mut BackgroundColor,
    ),
    (With<InGameSliderTrack>, Without<InGameResetButton>),
>;

/// Query over hovered reset button backgrounds.
type ResetHoverQuery<'w, 's> = Query<
    'w,
    's,
    (
        &'static RelativeCursorPosition,
        &'static InheritedVisibility,
        &'static mut BackgroundColor,
    ),
    (With<InGameResetButton>, Without<InGameSliderTrack>),
>;

/// Refreshes hover highlighting for slider tracks and reset buttons.
pub(crate) fn update_hover(
    mut tracks: SliderHoverQuery<'_, '_>,
    mut resets: ResetHoverQuery<'_, '_>,
) {
    for (cursor, visibility, mut background) in &mut tracks {
        let hovered = visibility.get() && cursor.cursor_over;
        let color = if hovered {
            TRACK_HOVER_BACKGROUND
        } else {
            TRACK_BACKGROUND
        };

        if background.0 != color {
            background.0 = color;
        }
    }

    for (cursor, visibility, mut background) in &mut resets {
        let hovered = visibility.get() && cursor.cursor_over;
        let color = if hovered {
            HOVER_BACKGROUND
        } else {
            BUTTON_BACKGROUND
        };

        if background.0 != color {
            background.0 = color;
        }
    }
}

/// Refreshes slider fills and value labels from the live settings.
pub(crate) fn update<F: QueryFilter>(
    settings: &RenderSettings,
    texts: &mut Query<(&InGameSliderText, &mut Text)>,
    fills: &mut Query<(&InGameSliderFill, &mut Node), F>,
) {
    for (marker, mut text) in texts {
        let Some(UiValue::Number { value }) =
            settings.in_ui_value(marker.setting.section, marker.setting.field)
        else {
            continue;
        };
        let label = format_value(value, marker.step, marker.format);

        if text.0 != label {
            text.0 = label;
        }
    }

    for (marker, mut node) in fills {
        let Some(UiValue::Number { value }) =
            settings.in_ui_value(marker.setting.section, marker.setting.field)
        else {
            continue;
        };
        let width = Val::Percent(fraction_from_value(value, marker.range) * 100.0);

        if node.width != width {
            node.width = width;
        }
    }
}

/// Maps a normalized slider fraction to a snapped value.
pub(crate) fn value_from_fraction(fraction: f32, range: SliderRange) -> f32 {
    let raw = range.min + fraction.clamp(0.0, 1.0) * (range.max - range.min);
    let step = range.step.max(f32::EPSILON);
    let snapped = range.min + ((raw - range.min) / step).round() * step;

    snapped.clamp(range.min, range.max)
}

/// Maps a value to a clamped normalized slider fraction.
pub(crate) fn fraction_from_value(value: f32, range: SliderRange) -> f32 {
    ((value - range.min) / (range.max - range.min)).clamp(0.0, 1.0)
}

/// Formats a slider value as a number or `hh:mm` clock time.
fn format_value(value: f32, step: f32, format: UiFormat) -> String {
    if format == UiFormat::Clock {
        return format_clock(value);
    }

    let decimals = if step >= 1.0 {
        0
    } else if step >= 0.1 {
        1
    } else {
        2
    };

    format!("{value:.decimals$}")
}

/// Formats a game hour as a 24-hour `hh:mm` clock.
fn format_clock(value: f32) -> String {
    let minutes = ((value.rem_euclid(24.0) * 60.0).floor() as u32).min(1439);
    let hours = minutes / 60;
    let minutes = minutes % 60;

    format!("{hours:02}:{minutes:02}")
}
