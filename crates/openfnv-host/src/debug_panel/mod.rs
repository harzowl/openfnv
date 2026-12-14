//! Temporary F4 debug panel interactions and view updates.
// TODO(#266): remove with the retail console and UI.

mod layout;

use bevy::input::mouse::{AccumulatedMouseScroll, MouseScrollUnit};
use bevy::prelude::*;
use bevy::ui::{ComputedNode, RelativeCursorPosition, ScrollPosition};
use bevy::window::{PresentMode, PrimaryWindow};

use crate::SessionHost;
use crate::debug::{DebugTab, DebugUi, set_visibility};

pub(crate) use layout::setup;
pub(crate) use layout::{ACTIVE_BACKGROUND, BUTTON_BACKGROUND};

/// Minimum character speed on the debug slider, in game units per second.
const SPEED_MIN: f32 = 50.0;

/// Maximum character speed on the debug slider, in game units per second.
const SPEED_MAX: f32 = 1000.0;

/// Pixels per mouse-wheel line when scrolling the panel.
const SCROLL_LINE_PIXELS: f32 = 32.0;

/// The F4 panel root, centred over the viewport.
#[derive(Component)]
pub(crate) struct DebugPanelRoot;

/// The scrollable content viewport under the panel tabs.
#[derive(Component)]
pub(crate) struct TabScrollArea;

/// One category tab button in the panel header.
#[derive(Component, Clone, Copy)]
pub(crate) struct TabButton {
    /// Category shown when this tab is selected.
    pub(crate) tab: DebugTab,
}

/// One category page under the panel header.
#[derive(Component, Clone, Copy)]
pub(crate) struct TabPage {
    /// Category displayed by this page.
    pub(crate) tab: DebugTab,
}

/// The label showing the current character speed.
#[derive(Component)]
pub(crate) struct SpeedValueText;

/// The speed slider track that receives pointer coordinates.
#[derive(Component)]
pub(crate) struct SpeedSliderTrack;

/// The filled portion of the speed slider.
#[derive(Component)]
pub(crate) struct SpeedSliderFill;

/// The draggable speed slider thumb.
#[derive(Component)]
pub(crate) struct SpeedSliderThumb;

/// The speed reset button beside the slider.
#[derive(Component)]
pub(crate) struct ResetSpeedButton;

/// The flying toggle button that receives pointer coordinates.
#[derive(Component)]
pub(crate) struct FlyButton;

/// The flying toggle button label.
#[derive(Component)]
pub(crate) struct FlyButtonText;

/// The vsync toggle button that receives pointer coordinates.
#[derive(Component)]
pub(crate) struct VsyncButton;

/// The vsync toggle button label.
#[derive(Component)]
pub(crate) struct VsyncButtonText;

/// Maps a normalized slider fraction to a character speed.
pub(crate) fn speed_from_fraction(fraction: f32) -> f32 {
    SPEED_MIN + fraction.clamp(0.0, 1.0) * (SPEED_MAX - SPEED_MIN)
}

/// Maps a character speed to a clamped normalized slider fraction.
pub(crate) fn fraction_from_speed(speed: f32) -> f32 {
    ((speed - SPEED_MIN) / (SPEED_MAX - SPEED_MIN)).clamp(0.0, 1.0)
}

/// Maps the vsync toggle to Bevy's present mode.
pub(crate) fn present_mode(vsync: bool) -> PresentMode {
    if vsync {
        PresentMode::AutoVsync
    } else {
        PresentMode::AutoNoVsync
    }
}

/// Switches the active category when a tab button is clicked.
pub(crate) fn interact_tabs(
    mut ui: ResMut<DebugUi>,
    mouse: Res<ButtonInput<MouseButton>>,
    tabs: Query<(&RelativeCursorPosition, &TabButton)>,
) {
    if !ui.panel_visible || !mouse.just_pressed(MouseButton::Left) {
        return;
    }

    for (cursor, button) in &tabs {
        if cursor.cursor_over {
            ui.active_tab = button.tab;
            ui.dragging_speed = false;
        }
    }
}

/// Applies pointer input to the Debug page controls.
pub(crate) fn interact_debug(
    host: Option<ResMut<SessionHost>>,
    mut ui: ResMut<DebugUi>,
    mouse: Res<ButtonInput<MouseButton>>,
    track: Query<&RelativeCursorPosition, With<SpeedSliderTrack>>,
    fly_button: Query<&RelativeCursorPosition, With<FlyButton>>,
    reset_button: Query<&RelativeCursorPosition, With<ResetSpeedButton>>,
) {
    let Some(mut host) = host else {
        return;
    };

    if !ui.panel_visible || ui.active_tab != DebugTab::Debug {
        ui.dragging_speed = false;

        return;
    }

    let Some(session) = host.session.as_mut() else {
        return;
    };
    let left = MouseButton::Left;
    let pressed = mouse.pressed(left);

    if !pressed {
        ui.dragging_speed = false;
    }

    if mouse.just_pressed(left) && track.single().is_ok_and(|value| value.cursor_over) {
        ui.dragging_speed = true;
    }

    if ui.dragging_speed
        && let Ok(track) = track.single()
        && let Some(normalized) = track.normalized
    {
        session.set_move_speed(speed_from_fraction(normalized.x + 0.5));
    }

    if mouse.just_pressed(left) && reset_button.single().is_ok_and(|value| value.cursor_over) {
        session.set_move_speed(openfnv_physics::CharacterConfig::default().move_speed);
    }

    if mouse.just_pressed(left) && fly_button.single().is_ok_and(|value| value.cursor_over) {
        let flying = session.is_flying();
        session.set_flying(!flying);
    }
}

/// Applies pointer input to the Display page controls.
pub(crate) fn interact_display(
    mut ui: ResMut<DebugUi>,
    mouse: Res<ButtonInput<MouseButton>>,
    vsync_button: Query<&RelativeCursorPosition, With<VsyncButton>>,
    mut windows: Query<&mut Window, With<PrimaryWindow>>,
) {
    if !ui.panel_visible
        || ui.active_tab != DebugTab::Display
        || !mouse.just_pressed(MouseButton::Left)
    {
        return;
    }

    if !vsync_button.single().is_ok_and(|value| value.cursor_over) {
        return;
    }

    ui.vsync = !ui.vsync;

    for mut window in &mut windows {
        window.present_mode = present_mode(ui.vsync);
    }
}

/// Scrolls the active panel content with the mouse wheel.
pub(crate) fn scroll(
    ui: Res<DebugUi>,
    wheel: Res<AccumulatedMouseScroll>,
    mut areas: Query<
        (&RelativeCursorPosition, &ComputedNode, &mut ScrollPosition),
        With<TabScrollArea>,
    >,
) {
    if !ui.panel_visible || wheel.delta.y == 0.0 {
        return;
    }

    let delta = if wheel.unit == MouseScrollUnit::Line {
        wheel.delta.y * SCROLL_LINE_PIXELS
    } else {
        wheel.delta.y
    };

    for (cursor, computed, mut position) in &mut areas {
        if !cursor.cursor_over {
            continue;
        }

        let visible = computed.size() * computed.inverse_scale_factor;
        let content = computed.content_size() * computed.inverse_scale_factor;
        let max = (content.y - visible.y).max(0.0);
        let next = (position.y - delta).clamp(0.0, max);

        if next != position.y {
            position.y = next;
        }
    }
}

/// Shows or hides the panel with F4 state.
pub(crate) fn update_visibility(
    ui: Res<DebugUi>,
    mut roots: Query<(&mut Node, &mut Visibility), With<DebugPanelRoot>>,
) {
    if let Ok((mut node, mut visibility)) = roots.single_mut() {
        set_visibility(ui.panel_visible, &mut node, &mut visibility);
    }
}

/// Updates tab button colours and category page visibility.
pub(crate) fn update_tabs(
    ui: Res<DebugUi>,
    mut tabs: Query<(&TabButton, &mut BackgroundColor)>,
    mut pages: Query<(&TabPage, &mut Node, &mut Visibility)>,
) {
    for (button, mut background) in &mut tabs {
        let color = if button.tab == ui.active_tab {
            ACTIVE_BACKGROUND
        } else {
            BUTTON_BACKGROUND
        };

        if background.0 != color {
            background.0 = color;
        }
    }

    for (page, mut node, mut visibility) in &mut pages {
        set_visibility(page.tab == ui.active_tab, &mut node, &mut visibility);
    }
}

/// Updates the speed label, fill and thumb from the session speed.
pub(crate) fn update_speed(
    host: Option<Res<SessionHost>>,
    mut value_text: Query<&mut Text, With<SpeedValueText>>,
    mut fill: Query<&mut Node, (With<SpeedSliderFill>, Without<SpeedSliderThumb>)>,
    mut thumb: Query<&mut Node, (With<SpeedSliderThumb>, Without<SpeedSliderFill>)>,
) {
    let Some(session) = host.as_ref().and_then(|host| host.session.as_ref()) else {
        return;
    };
    let speed = session.move_speed();
    let fraction = fraction_from_speed(speed);

    if let Ok(mut text) = value_text.single_mut() {
        let label = format!("Character speed: {speed:.0}");

        if text.0 != label {
            text.0 = label;
        }
    }

    if let Ok(mut node) = fill.single_mut() {
        let width = Val::Percent(fraction * 100.0);

        if node.width != width {
            node.width = width;
        }
    }

    if let Ok(mut node) = thumb.single_mut() {
        let left = Val::Percent(fraction * 100.0);

        if node.left != left {
            node.left = left;
        }
    }
}

/// Updates the flying toggle colour and label from the session state.
pub(crate) fn update_fly(
    host: Option<Res<SessionHost>>,
    mut buttons: Query<&mut BackgroundColor, With<FlyButton>>,
    mut labels: Query<&mut Text, With<FlyButtonText>>,
) {
    let flying = host
        .as_ref()
        .and_then(|host| host.session.as_ref())
        .is_some_and(|session| session.is_flying());

    update_toggle(
        flying,
        "Flying: On",
        "Flying: Off",
        &mut buttons,
        &mut labels,
    );
}

/// Updates the vsync toggle colour and label from the debug state.
pub(crate) fn update_vsync(
    ui: Res<DebugUi>,
    mut buttons: Query<&mut BackgroundColor, With<VsyncButton>>,
    mut labels: Query<&mut Text, With<VsyncButtonText>>,
) {
    update_toggle(
        ui.vsync,
        "Vsync: On",
        "Vsync: Off",
        &mut buttons,
        &mut labels,
    );
}

/// Applies the on/off style and label to one toggle button.
fn update_toggle<B: Component, L: Component>(
    enabled: bool,
    on_label: &str,
    off_label: &str,
    buttons: &mut Query<'_, '_, &mut BackgroundColor, With<B>>,
    labels: &mut Query<'_, '_, &mut Text, With<L>>,
) {
    let color = if enabled {
        ACTIVE_BACKGROUND
    } else {
        BUTTON_BACKGROUND
    };

    if let Ok(mut background) = buttons.single_mut()
        && background.0 != color
    {
        background.0 = color;
    }

    if let Ok(mut text) = labels.single_mut() {
        let label = if enabled { on_label } else { off_label };

        if text.0 != label {
            text.0 = label.to_string();
        }
    }
}
