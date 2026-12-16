//! Temporary F4 debug panel interactions and view updates.
// TODO(#266): remove with the retail console and UI.

pub(crate) mod in_game;
mod layout;
mod toggle;

use bevy::input::mouse::{AccumulatedMouseScroll, MouseScrollUnit};
use bevy::prelude::*;
use bevy::ui::{ComputedNode, RelativeCursorPosition, ScrollPosition};

use crate::debug::{DebugTab, DebugUi, set_visibility};

pub(crate) use in_game::{
    interact as interact_in_game, interact_precipitation_test, interact_weather_cycle,
    update as update_in_game,
};
pub(crate) use layout::setup;
pub(crate) use layout::{ACTIVE_BACKGROUND, BUTTON_BACKGROUND};

/// Pixels per mouse-wheel line when scrolling the panel.
const SCROLL_LINE_PIXELS: f32 = 32.0;

/// Opacity multiplier for disabled in-game setting controls.
pub(crate) const DISABLED_OPACITY: f32 = 0.4;

/// Returns a colour dimmed like a disabled control when requested.
pub(crate) fn control_color(color: Color, disabled: bool) -> Color {
    if disabled {
        color.with_alpha(color.alpha() * DISABLED_OPACITY)
    } else {
        color
    }
}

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
        }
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
