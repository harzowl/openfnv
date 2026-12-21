//! Generic linked slider controls for in-game settings pages.

use crate::ui::{
    absolute_position, center_align, center_justify, column_flex, full_percent, grow_flex,
    no_flex_shrink, row_flex, zero_px,
};

use bevy::ecs::query::{QueryData, QueryFilter};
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

/// Step and format used to render one slider value.
#[derive(Clone, Copy)]
pub(crate) struct SliderTextStyle {
    /// Value increment used to format decimals.
    step: f32,

    /// How the numeric value is formatted.
    format: UiFormat,
}

/// The value text shown beside a slider label.
#[derive(Component)]
pub(crate) struct InGameSliderText {
    /// Runtime setting shown by the text.
    pub(crate) setting: InGameSetting,

    /// Step and formatting metadata for the value.
    style: SliderTextStyle,
}

impl std::ops::Deref for InGameSliderText {
    type Target = SliderTextStyle;

    fn deref(&self) -> &Self::Target {
        &self.style
    }
}

impl std::ops::DerefMut for InGameSliderText {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.style
    }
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
            line.spawn(crate::ui::UiText::body(control.presentation.label()));
            line.spawn((
                crate::ui::empty_text(),
                crate::ui::font(14.0),
                TextColor(Color::WHITE),
                InGameSliderText {
                    setting: control.setting,
                    style: SliderTextStyle { step, format },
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
            button.spawn(crate::ui::UiText::new("Reset", 12.0));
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

/// Cursor and visibility queried for one slider track.
#[derive(QueryData)]
struct SliderPointerQuery {
    /// Cursor coordinates normalized within the slider track.
    cursor: &'static RelativeCursorPosition,

    /// Declared visibility checked before accepting a click.
    visibility: &'static InheritedVisibility,
}

/// Slider track hit target and visibility queried together during drag input.
#[derive(QueryData)]
pub(crate) struct SliderTrackView {
    /// Runtime setting and bounds carried by the slider track.
    pub(crate) track: &'static InGameSliderTrack,

    /// Cursor and visibility of the slider track.
    pointer: SliderPointerQuery,
}

/// Hover hit target paired with the background colour it styles.
#[derive(QueryData)]
#[query_data(mutable)]
pub(crate) struct BackgroundHoverQuery {
    /// Cursor coordinates normalized within the hover target.
    cursor: &'static RelativeCursorPosition,

    /// Declared visibility checked before applying hover styling.
    visibility: &'static InheritedVisibility,

    /// Background colour updated when the pointer enters or leaves.
    background: &'static mut BackgroundColor,
}

/// Filter selecting slider track backgrounds outside reset buttons.
#[derive(QueryFilter)]
pub(crate) struct SliderHoverFilter {
    /// Restricts updates to slider track nodes.
    track: With<InGameSliderTrack>,

    /// Excludes compact reset buttons from slider track styling.
    no_reset: Without<InGameResetButton>,
}

/// Filter selecting reset button backgrounds outside slider tracks.
#[derive(QueryFilter)]
pub(crate) struct ResetHoverFilter {
    /// Restricts updates to reset button nodes.
    reset: With<InGameResetButton>,

    /// Excludes slider tracks from reset button styling.
    no_track: Without<InGameSliderTrack>,
}

/// Mutable text payload queried for one slider value label.
#[derive(QueryData)]
#[query_data(mutable)]
struct SliderTextPayload {
    /// Text payload showing the formatted current value.
    text: &'static mut Text,
}

/// Slider value text paired with the text payload it updates.
#[derive(QueryData)]
#[query_data(mutable)]
pub(crate) struct SliderTextQuery {
    /// Runtime setting and formatting metadata for the label.
    pub(crate) marker: &'static InGameSliderText,

    /// Text payload for the formatted value.
    payload: SliderTextPayload,
}

/// Slider fill paired with the layout node it resizes.
#[derive(QueryData)]
#[query_data(mutable)]
pub(crate) struct SliderFillQuery {
    /// Runtime setting and bounds carried by the filled bar.
    pub(crate) marker: &'static InGameSliderFill,

    /// Layout node whose width follows the current value.
    pub(crate) node: &'static mut Node,
}

/// Applies pointer drags to linked slider tracks.
pub(crate) fn interact(
    mouse: &ButtonInput<MouseButton>,
    tracks: &Query<SliderTrackView>,
    dragging: &mut Option<InGameSetting>,
    settings: &mut RenderSettings,
) {
    let left = MouseButton::Left;

    if !mouse.pressed(left) {
        *dragging = None;
    }

    if mouse.just_pressed(left) {
        for track in tracks {
            if track.pointer.visibility.get() && track.pointer.cursor.cursor_over {
                *dragging = Some(track.track.setting);
            }
        }
    }

    let Some(setting) = *dragging else {
        return;
    };

    let Some(track) = tracks.iter().find(|track| track.track.setting == setting) else {
        return;
    };

    if !track.pointer.visibility.get() {
        *dragging = None;

        return;
    }

    let Some(normalized) = track.pointer.cursor.normalized else {
        return;
    };
    let fraction = (normalized.x + 0.5).clamp(0.0, 1.0);
    let value = value_from_fraction(fraction, track.track.range);

    settings.set_in_ui_value(setting.section, setting.field, UiValue::Number { value });
}

/// Refreshes hover highlighting for slider tracks and reset buttons.
pub(crate) fn update_hover(
    mut tracks: Query<BackgroundHoverQuery, SliderHoverFilter>,
    mut resets: Query<BackgroundHoverQuery, ResetHoverFilter>,
) {
    for mut item in &mut tracks {
        let hovered = item.visibility.get() && item.cursor.cursor_over;
        let color = if hovered {
            TRACK_HOVER_BACKGROUND
        } else {
            TRACK_BACKGROUND
        };

        if item.background.0 != color {
            item.background.0 = color;
        }
    }

    for mut item in &mut resets {
        let hovered = item.visibility.get() && item.cursor.cursor_over;
        let color = if hovered {
            HOVER_BACKGROUND
        } else {
            BUTTON_BACKGROUND
        };

        if item.background.0 != color {
            item.background.0 = color;
        }
    }
}

/// Reads the live numeric value for one slider setting when it is numeric.
fn current_number(settings: &RenderSettings, setting: InGameSetting) -> Option<f32> {
    let UiValue::Number { value } = settings.in_ui_value(setting.section, setting.field)? else {
        return None;
    };

    Some(value)
}

/// Refreshes slider fills and value labels from the live settings.
pub(crate) fn update<F: QueryFilter>(
    settings: &RenderSettings,
    texts: &mut Query<SliderTextQuery>,
    fills: &mut Query<SliderFillQuery, F>,
) {
    for mut item in texts.iter_mut() {
        let Some(value) = current_number(settings, item.marker.setting) else {
            continue;
        };
        let label = format_value(value, item.marker.step, item.marker.format);

        if item.payload.text.0 != label {
            item.payload.text.0 = label;
        }
    }

    for mut item in fills.iter_mut() {
        let Some(value) = current_number(settings, item.marker.setting) else {
            continue;
        };
        let width = Val::Percent(fraction_from_value(value, item.marker.range) * 100.0);

        if item.node.width != width {
            item.node.width = width;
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
