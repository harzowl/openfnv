//! Dynamic controls for config sections linked to in-game settings pages.
// TODO(#266): replace with the retail settings screens when they land.

use bevy::prelude::*;
use bevy::ui::RelativeCursorPosition;

use crate::debug::{DebugTab, DebugUi};
use crate::debug_panel::{ACTIVE_BACKGROUND, BUTTON_BACKGROUND};
use crate::in_game::{InGameControl, InGameControlKind, InGamePage, InGameSetting};
use openfnv_render::RenderSettings;
pub(crate) mod slider;

/// One clickable in-game setting button.
#[derive(Component)]
pub(crate) struct InGameButton {
    /// Runtime setting changed on click.
    pub(crate) setting: InGameSetting,

    /// Option value for choices; `None` for toggles.
    pub(crate) value: Option<String>,
}

/// Marks an option button so its active background can be updated.
#[derive(Component)]
pub(crate) struct InGameOptionButton;

/// The sliding switch track for a toggle control.
#[derive(Component)]
pub(crate) struct InGameToggleTrack {
    /// Runtime setting shown by the switch.
    pub(crate) setting: InGameSetting,
}

/// The knob inside a toggle control's switch track.
#[derive(Component)]
pub(crate) struct InGameToggleKnob {
    /// Runtime setting shown by the knob.
    pub(crate) setting: InGameSetting,
}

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
        });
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
        InGameButton {
            setting: control.setting,
            value: None,
        },
        InGameToggleTrack {
            setting: control.setting,
        },
        InGameToggleKnob {
            setting: control.setting,
        },
    );
}

/// Spawns a labeled row of option buttons.
fn spawn_options(
    parent: &mut ChildSpawnerCommands<'_>,
    control: &InGameControl,
    options: &[crate::in_game::InGameOption],
) {
    parent.spawn(crate::ui::text(&control.label, 16.0));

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
            if cursor.cursor_over {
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

/// Refreshes option selection, toggles and sliders from the live settings.
pub(crate) fn update(
    settings: Option<Res<RenderSettings>>,
    mut options: Query<(&InGameButton, &mut BackgroundColor), With<InGameOptionButton>>,
    mut tracks: Query<(&InGameToggleTrack, &mut Node), Without<slider::InGameSliderFill>>,
    mut knobs: Query<(&InGameToggleKnob, &mut BackgroundColor), Without<InGameOptionButton>>,
    mut slider_texts: Query<(&slider::InGameSliderText, &mut Text)>,
    mut slider_fills: Query<(&slider::InGameSliderFill, &mut Node), Without<InGameToggleTrack>>,
) {
    let Some(settings) = settings else {
        return;
    };

    for (button, mut background) in &mut options {
        let selected = button
            .setting
            .is_selected(&settings, button.value.as_deref());
        let color = if selected {
            ACTIVE_BACKGROUND
        } else {
            BUTTON_BACKGROUND
        };

        if background.0 != color {
            background.0 = color;
        }
    }

    for (track, mut node) in &mut tracks {
        let on = track.setting.is_selected(&settings, None);
        super::toggle::set_track(&mut node, on);
    }

    for (knob, mut background) in &mut knobs {
        let on = knob.setting.is_selected(&settings, None);
        super::toggle::set_knob(&mut background, on);
    }

    slider::update(&settings, &mut slider_texts, &mut slider_fills);
}
