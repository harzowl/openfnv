//! Dynamic controls for config sections linked to settings pages.

use crate::ui::{center_align, center_justify, full_percent, grow_flex, row_flex};

mod context;

pub(crate) mod slider;
pub(crate) mod toggle;

use bevy::ecs::query::{QueryData, QueryFilter};
use bevy::prelude::Node as UiNode;
use bevy::prelude::*;
use bevy::ui::RelativeCursorPosition;

use crate::in_game::{
    InGameControl, InGameControlKind, InGamePage, InGameSetting, InGameSettingExt,
};
use crate::menu::{ACTIVE_BACKGROUND, BUTTON_BACKGROUND, HOVER_BACKGROUND, control_color};
use openfnv_render::RenderSettings;

pub(crate) use context::SettingsContext;

/// Filter that keeps toggle-track styling disjoint from knobs, options and fills.
#[derive(QueryFilter)]
pub(crate) struct ToggleTrackFilter {
    /// Excludes filled slider bars from toggle track updates.
    without_fill: Without<slider::InGameSliderFill>,

    /// Excludes toggle switch knobs from track updates.
    without_knob: Without<InGameToggleKnob>,

    /// Excludes option buttons from toggle track updates.
    without_option: Without<InGameOptionButton>,
}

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

/// Spawns all linked settings controls into one page root.
pub(crate) fn spawn_page(parent: &mut ChildSpawnerCommands<'_>, page: &InGamePage) {
    for control in &page.controls {
        spawn_control(parent, control);
    }
}

/// Spawns one control according to its UI element kind.
fn spawn_control(parent: &mut ChildSpawnerCommands<'_>, control: &InGameControl) {
    match &control.kind {
        InGameControlKind::Toggle => spawn_toggle(parent, control),
        InGameControlKind::Slider { range, format } => {
            slider::spawn(parent, control, *range, format.format());
        }
        InGameControlKind::Options { options } => spawn_options(parent, control, options),
    }
}

/// Spawns a row with the label on the left and a sliding switch on the right.
fn spawn_toggle(parent: &mut ChildSpawnerCommands<'_>, control: &InGameControl) {
    toggle::spawn_row(
        parent,
        control.presentation.label(),
        InGameControlLabel {
            setting: control.setting,
            conflicts: control.presentation.conflicts(),
        },
        InGameButton {
            setting: control.setting,
            value: None,
            conflicts: control.presentation.conflicts(),
        },
        InGameToggleTrack {
            setting: control.setting,
            conflicts: control.presentation.conflicts(),
        },
        InGameToggleKnob {
            setting: control.setting,
            conflicts: control.presentation.conflicts(),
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
        crate::ui::UiText::body(control.presentation.label()),
        InGameControlLabel {
            setting: control.setting,
            conflicts: control.presentation.conflicts(),
        },
    ));

    parent
        .spawn(UiNode {
            width: full_percent(),
            flex_direction: row_flex(),
            column_gap: Val::Px(6.0),
            ..UiNode::default()
        })
        .with_children(|row| {
            for option in options {
                row.spawn((
                    UiNode {
                        flex_grow: grow_flex(),
                        padding: UiRect::axes(Val::Px(8.0), Val::Px(6.0)),
                        justify_content: center_justify(),
                        align_items: center_align(),
                        ..UiNode::default()
                    },
                    BackgroundColor(BUTTON_BACKGROUND),
                    RelativeCursorPosition::default(),
                    InGameOptionButton,
                    InGameButton {
                        setting: control.setting,
                        value: Some(option.value.clone()),
                        conflicts: control.presentation.conflicts(),
                    },
                ))
                .with_children(|button| {
                    button.spawn(crate::ui::UiText::new(&option.label, 14.0));
                });
            }
        });
}

/// Pointer coordinates and visibility queried for in-game setting controls.
#[derive(QueryData)]
struct InGamePointerQuery {
    /// Cursor coordinates normalized within the control.
    cursor: &'static RelativeCursorPosition,

    /// Declared visibility checked before accepting clicks or hovers.
    visibility: &'static InheritedVisibility,
}

/// In-game option button hit target and enabled state queried together.
#[derive(QueryData)]
pub(crate) struct InGameButtonView {
    /// Runtime setting changed when the button is clicked.
    button: &'static InGameButton,

    /// Pointer state of the button.
    pointer: InGamePointerQuery,
}

/// Slider reset button hit target and visibility queried together.
#[derive(QueryData)]
pub(crate) struct InGameResetView {
    /// Runtime setting reset when the button is clicked.
    reset: &'static slider::InGameResetButton,

    /// Pointer state of the reset button.
    pointer: InGamePointerQuery,
}

/// Mutable text colour queried for one control label.
#[derive(QueryData)]
#[query_data(mutable)]
struct LabelColorQuery {
    /// Text colour updated when the linked control becomes disabled.
    color: &'static mut TextColor,
}

/// Control label paired with the colour updated for its disabled state.
#[derive(QueryData)]
#[query_data(mutable)]
pub(crate) struct ControlLabelQuery {
    /// Runtime setting shown by this label.
    label: &'static InGameControlLabel,

    /// Text colour for the label's disabled state.
    style: LabelColorQuery,
}

/// Pointer state and background queried for one hoverable setting row.
#[derive(QueryData)]
#[query_data(mutable)]
struct ButtonHoverVisuals {
    /// Cursor coordinates normalized within the row.
    cursor: &'static RelativeCursorPosition,

    /// Declared visibility checked before applying hover styling.
    visibility: &'static InheritedVisibility,

    /// Background colour updated for selection, hover and disabled state.
    background: &'static mut BackgroundColor,
}

/// Option or toggle row button paired with hover state and background.
#[derive(QueryData)]
#[query_data(mutable)]
pub(crate) struct InGameButtonHoverQuery {
    /// Row button carrying the setting and option value.
    button: &'static InGameButton,

    /// Pointer and background state of the row.
    visuals: ButtonHoverVisuals,
}

/// Mutable layout and background queried for one toggle track.
#[derive(QueryData)]
#[query_data(mutable)]
struct ToggleTrackVisuals {
    /// Layout node whose alignment follows the toggle state.
    node: &'static mut UiNode,

    /// Background colour updated for the disabled state.
    background: &'static mut BackgroundColor,
}

/// Toggle switch track paired with the node and background it styles.
#[derive(QueryData)]
#[query_data(mutable)]
pub(crate) struct ToggleTrackQuery {
    /// Runtime setting shown by this switch track.
    track: &'static InGameToggleTrack,

    /// Layout and background of the switch track.
    visuals: ToggleTrackVisuals,
}

/// Mutable background queried for one toggle knob.
#[derive(QueryData)]
#[query_data(mutable)]
struct KnobBackgroundQuery {
    /// Background colour updated for the on, off and disabled states.
    background: &'static mut BackgroundColor,
}

/// Toggle switch knob paired with the background it styles.
#[derive(QueryData)]
#[query_data(mutable)]
pub(crate) struct ToggleKnobQuery {
    /// Runtime setting shown by this knob.
    knob: &'static InGameToggleKnob,

    /// Background styling of the knob.
    style: KnobBackgroundQuery,
}

/// Applies clicks and drags on linked in-game settings controls.
pub(crate) fn interact(
    mouse: Res<ButtonInput<MouseButton>>,
    context: SettingsContext<'_>,
    buttons: Query<InGameButtonView>,
    resets: Query<InGameResetView>,
    tracks: Query<slider::SliderTrackView>,
    mut settings: Option<ResMut<RenderSettings>>,
    mut dragging: Local<Option<InGameSetting>>,
) {
    let left = MouseButton::Left;
    let active = context.active();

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
        for row in &buttons {
            if row.pointer.visibility.get()
                && row.pointer.cursor.cursor_over
                && !row
                    .button
                    .setting
                    .is_disabled(settings, row.button.conflicts)
            {
                row.button
                    .setting
                    .apply(settings, row.button.value.as_deref());
            }
        }

        for row in &resets {
            if row.pointer.visibility.get() && row.pointer.cursor.cursor_over {
                settings.reset_in_ui_value(row.reset.setting.section, row.reset.setting.field);
            }
        }
    }

    slider::interact(&mouse, &tracks, &mut dragging, settings);
}

/// Refreshes option selection, toggles and sliders from the live settings.
pub(crate) fn update(
    settings: Option<Res<RenderSettings>>,
    mut labels: Query<ControlLabelQuery>,
    mut options: Query<InGameButtonHoverQuery, With<InGameOptionButton>>,
    mut tracks: Query<ToggleTrackQuery, ToggleTrackFilter>,
    mut knobs: Query<ToggleKnobQuery, Without<InGameOptionButton>>,
    mut slider_texts: Query<slider::SliderTextQuery>,
    mut slider_fills: Query<slider::SliderFillQuery, Without<InGameToggleTrack>>,
) {
    let Some(settings) = settings else {
        return;
    };

    update_labels(&settings, &mut labels);
    update_options(&settings, &mut options);

    for mut item in &mut tracks {
        let on = item.track.setting.is_selected(&settings, None);
        let disabled = item
            .track
            .setting
            .is_disabled(&settings, item.track.conflicts);
        toggle::set_track(&mut item.visuals.node, on);
        toggle::set_track_background(&mut item.visuals.background, disabled);
    }

    for mut item in &mut knobs {
        let on = item.knob.setting.is_selected(&settings, None);
        let disabled = item
            .knob
            .setting
            .is_disabled(&settings, item.knob.conflicts);
        toggle::set_knob(&mut item.style.background, on, disabled);
    }

    slider::update(&settings, &mut slider_texts, &mut slider_fills);
}

/// Applies disabled opacity to linked setting labels.
fn update_labels(settings: &RenderSettings, labels: &mut Query<ControlLabelQuery>) {
    for mut item in labels.iter_mut() {
        let disabled = item
            .label
            .setting
            .is_disabled(settings, item.label.conflicts);
        let next = control_color(Color::WHITE, disabled);

        if item.style.color.0 != next {
            item.style.color.0 = next;
        }
    }
}

/// Returns button background colour for selected, hovered and disabled states.
fn button_color(selected: bool, hovered: bool, disabled: bool) -> Color {
    let base = if selected {
        ACTIVE_BACKGROUND
    } else if hovered {
        HOVER_BACKGROUND
    } else {
        BUTTON_BACKGROUND
    };

    control_color(base, disabled)
}

/// Updates one option or toggle row's background from live selection and hover state.
fn update_button_row(
    item: &mut InGameButtonHoverQueryItem<'_, '_>,
    settings: &RenderSettings,
    selected: bool,
) {
    let disabled = item
        .button
        .setting
        .is_disabled(settings, item.button.conflicts);
    let hovered = item.visuals.visibility.get() && item.visuals.cursor.cursor_over && !disabled;
    let color = button_color(selected, hovered, disabled);

    if item.visuals.background.0 != color {
        item.visuals.background.0 = color;
    }
}

/// Refreshes option button selection, hover and disabled opacity.
fn update_options(
    settings: &RenderSettings,
    options: &mut Query<InGameButtonHoverQuery, With<InGameOptionButton>>,
) {
    for mut item in options.iter_mut() {
        let selected = item
            .button
            .setting
            .is_selected(settings, item.button.value.as_deref());
        update_button_row(&mut item, settings, selected);
    }
}

/// Refreshes hover highlighting for toggle rows.
pub(crate) fn update_row_hover(
    settings: Option<Res<RenderSettings>>,
    mut rows: Query<InGameButtonHoverQuery, Without<InGameOptionButton>>,
) {
    let Some(settings) = settings else {
        return;
    };

    for mut item in &mut rows {
        update_button_row(&mut item, &settings, false);
    }
}
