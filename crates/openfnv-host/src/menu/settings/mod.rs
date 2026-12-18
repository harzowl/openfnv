//! Dynamic controls for config sections linked to settings pages.

pub(crate) mod slider;
pub(crate) mod toggle;

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use bevy::ui::RelativeCursorPosition;

use crate::debug::DebugUi;
use crate::in_game::{
    InGameControl, InGameControlKind, InGamePage, InGameSetting, InGameSettingExt,
};
use crate::menu::{
    ACTIVE_BACKGROUND, BUTTON_BACKGROUND, HOVER_BACKGROUND, Page, StartMenu, control_color,
};
use openfnv_render::RenderSettings;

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
    toggle::spawn_row(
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

/// Pause menu and F4 panel state that owns the shared settings controls.
#[derive(SystemParam)]
pub(crate) struct SettingsContext<'w> {
    /// Pause menu state.
    menu: Res<'w, StartMenu>,

    /// F4 debug panel state.
    debug: Option<Res<'w, DebugUi>>,
}

impl SettingsContext<'_> {
    /// Returns whether a settings page or the F4 panel accepts pointer input.
    fn active(&self) -> bool {
        self.debug.as_deref().is_some_and(|ui| ui.panel_visible)
            || (self.menu.is_open() && matches!(self.menu.page(), Page::Section { .. }))
    }
}

/// Applies clicks and drags on linked in-game settings controls.
pub(crate) fn interact(
    context: SettingsContext<'_>,
    mouse: Res<ButtonInput<MouseButton>>,
    buttons: Query<(&RelativeCursorPosition, &InheritedVisibility, &InGameButton)>,
    resets: Query<(
        &RelativeCursorPosition,
        &InheritedVisibility,
        &slider::InGameResetButton,
    )>,
    tracks: Query<(
        &RelativeCursorPosition,
        &InheritedVisibility,
        &slider::InGameSliderTrack,
    )>,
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
        for (cursor, visibility, button) in &buttons {
            if visibility.get()
                && cursor.cursor_over
                && !button.setting.is_disabled(settings, button.conflicts)
            {
                button.setting.apply(settings, button.value.as_deref());
            }
        }

        for (cursor, visibility, reset) in &resets {
            if visibility.get() && cursor.cursor_over {
                settings.reset_in_game_value(reset.setting.section, reset.setting.field);
            }
        }
    }

    slider::interact(&mouse, &tracks, &mut dragging, settings);
}

/// Refreshes option selection, toggles and sliders from the live settings.
pub(crate) fn update(
    settings: Option<Res<RenderSettings>>,
    mut labels: Query<(&InGameControlLabel, &mut TextColor)>,
    mut options: Query<
        (
            &InGameButton,
            &RelativeCursorPosition,
            &InheritedVisibility,
            &mut BackgroundColor,
        ),
        With<InGameOptionButton>,
    >,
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
        toggle::set_track(&mut node, on);
        toggle::set_track_background(&mut background, disabled);
    }

    for (knob, mut background) in &mut knobs {
        let on = knob.setting.is_selected(&settings, None);
        let disabled = knob.setting.is_disabled(&settings, knob.conflicts);
        toggle::set_knob(&mut background, on, disabled);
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

/// Refreshes option button selection, hover and disabled opacity.
fn update_options(
    settings: &RenderSettings,
    options: &mut Query<
        (
            &InGameButton,
            &RelativeCursorPosition,
            &InheritedVisibility,
            &mut BackgroundColor,
        ),
        With<InGameOptionButton>,
    >,
) {
    for (button, cursor, visibility, mut background) in options {
        let selected = button
            .setting
            .is_selected(settings, button.value.as_deref());
        let disabled = button.setting.is_disabled(settings, button.conflicts);
        let hovered = visibility.get() && cursor.cursor_over && !disabled;
        let base = if selected {
            ACTIVE_BACKGROUND
        } else if hovered {
            HOVER_BACKGROUND
        } else {
            BUTTON_BACKGROUND
        };
        let color = control_color(base, disabled);

        if background.0 != color {
            background.0 = color;
        }
    }
}

/// Refreshes hover highlighting for toggle rows.
pub(crate) fn update_row_hover(
    settings: Option<Res<RenderSettings>>,
    mut rows: Query<
        (
            &InGameButton,
            &RelativeCursorPosition,
            &InheritedVisibility,
            &mut BackgroundColor,
        ),
        Without<InGameOptionButton>,
    >,
) {
    let Some(settings) = settings else {
        return;
    };

    for (button, cursor, visibility, mut background) in &mut rows {
        let disabled = button.setting.is_disabled(&settings, button.conflicts);
        let hovered = visibility.get() && cursor.cursor_over && !disabled;
        let base = if hovered {
            HOVER_BACKGROUND
        } else {
            BUTTON_BACKGROUND
        };
        let color = control_color(base, disabled);

        if background.0 != color {
            background.0 = color;
        }
    }
}
