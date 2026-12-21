//! F4 debug panel interactions and view updates.

pub(crate) mod cycle;
mod layout;

use bevy::ecs::query::QueryData;
use bevy::input::mouse::{AccumulatedMouseScroll, MouseScrollUnit};
use bevy::prelude::Node as UiNode;
use bevy::prelude::*;
use bevy::ui::{ComputedNode, RelativeCursorPosition, ScrollPosition};

use crate::debug::{DebugTab, DebugUi};
use crate::menu::{ACTIVE_BACKGROUND, BUTTON_BACKGROUND, HOVER_BACKGROUND};
use crate::ui::{NodeVisibilityQuery, set_visibility};

pub(crate) use layout::setup;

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

/// Pointer state queried for one tab button.
#[derive(QueryData)]
struct TabPointerQuery {
    /// Cursor coordinates normalized within the tab button.
    cursor: &'static RelativeCursorPosition,

    /// Declared visibility checked before accepting a click.
    visibility: &'static InheritedVisibility,
}

/// Tab button hit target and interaction state queried together.
#[derive(QueryData)]
pub(crate) struct TabButtonQuery {
    /// Category tab carried by the clicked button.
    button: &'static TabButton,

    /// Pointer state of the tab button.
    pointer: TabPointerQuery,
}

/// Scrollable category page viewport and cursor state queried together.
#[derive(QueryData)]
#[query_data(mutable)]
pub(crate) struct TabScrollQuery {
    /// Cursor coordinates normalized within the scroll viewport.
    cursor: &'static RelativeCursorPosition,

    /// Computed viewport and content dimensions for scroll clamping.
    computed: &'static ComputedNode,

    /// Current vertical scroll offset updated by wheel input.
    position: &'static mut ScrollPosition,
}

/// Pointer and background state queried for one tab button.
#[derive(QueryData)]
#[query_data(mutable)]
struct TabStyleVisuals {
    /// Cursor coordinates normalized within the tab button.
    cursor: &'static RelativeCursorPosition,

    /// Declared visibility checked before applying hover styling.
    visibility: &'static InheritedVisibility,

    /// Background colour updated for selected and hovered tabs.
    background: &'static mut BackgroundColor,
}

/// Tab button style inputs updated when selection or hover changes.
#[derive(QueryData)]
#[query_data(mutable)]
pub(crate) struct TabStyleQuery {
    /// Category tab whose selection state selects the background.
    button: &'static TabButton,

    /// Pointer and background state of the tab button.
    visuals: TabStyleVisuals,
}

/// Mutable layout and visibility queried for one tab page.
#[derive(QueryData)]
#[query_data(mutable)]
struct TabPageLayout {
    /// Page layout node whose display property follows tab selection.
    node: &'static mut UiNode,

    /// Bevy visibility paired with the page layout node.
    visibility: &'static mut Visibility,
}

/// Category page visibility state updated with the active tab.
#[derive(QueryData)]
#[query_data(mutable)]
pub(crate) struct TabPageQuery {
    /// Category displayed by this page container.
    page: &'static TabPage,

    /// Layout and visibility of the page container.
    layout: TabPageLayout,
}

/// Switches the active category when a tab button is clicked.
pub(crate) fn interact_tabs(
    mut ui: ResMut<DebugUi>,
    mouse: Res<ButtonInput<MouseButton>>,
    tabs: Query<TabButtonQuery>,
) {
    if !ui.panel_visible() || !mouse.just_pressed(MouseButton::Left) {
        return;
    }

    for tab in &tabs {
        if tab.pointer.visibility.get() && tab.pointer.cursor.cursor_over {
            ui.active_tab = tab.button.tab;
        }
    }
}

/// Scrolls the active panel content with the mouse wheel.
pub(crate) fn scroll(
    ui: Res<DebugUi>,
    wheel: Res<AccumulatedMouseScroll>,
    mut areas: Query<TabScrollQuery, With<TabScrollArea>>,
) {
    if !ui.panel_visible() || wheel.delta.y == 0.0 {
        return;
    }

    let delta = if wheel.unit == MouseScrollUnit::Line {
        wheel.delta.y * SCROLL_LINE_PIXELS
    } else {
        wheel.delta.y
    };

    for mut area in &mut areas {
        if !area.cursor.cursor_over {
            continue;
        }

        let visible = area.computed.size() * area.computed.inverse_scale_factor;
        let content = area.computed.content_size() * area.computed.inverse_scale_factor;
        let max = (content.y - visible.y).max(0.0);
        let next = (area.position.y - delta).clamp(0.0, max);

        if next != area.position.y {
            area.position.y = next;
        }
    }
}

/// Shows or hides the panel with F4 state.
pub(crate) fn update_visibility(
    ui: Res<DebugUi>,
    mut roots: Query<NodeVisibilityQuery, With<DebugPanelRoot>>,
) {
    if let Ok(mut root) = roots.single_mut() {
        set_visibility(ui.panel_visible(), &mut root.node, &mut root.visibility);
    }
}

/// Updates tab button colours and category page visibility.
pub(crate) fn update_tabs(
    ui: Res<DebugUi>,
    mut tabs: Query<TabStyleQuery>,
    mut pages: Query<TabPageQuery>,
) {
    for mut tab in &mut tabs {
        let selected = tab.button.tab == ui.active_tab;
        let hovered = tab.visuals.visibility.get() && tab.visuals.cursor.cursor_over && !selected;
        let color = if selected {
            ACTIVE_BACKGROUND
        } else if hovered {
            HOVER_BACKGROUND
        } else {
            BUTTON_BACKGROUND
        };

        if tab.visuals.background.0 != color {
            tab.visuals.background.0 = color;
        }
    }

    for mut page in &mut pages {
        set_visibility(
            page.page.tab == ui.active_tab,
            &mut page.layout.node,
            &mut page.layout.visibility,
        );
    }
}
