//! Static layout for the temporary F4 debug panel.
// TODO(#266): remove with the retail console and UI.

use bevy::prelude::*;
use bevy::ui::RelativeCursorPosition;

use crate::debug::{DEBUG_BORDER, DEBUG_RADIUS, DebugTab};

use super::{
    DebugPanelRoot, FlyButton, FlyButtonText, ResetSpeedButton, SpeedSliderFill, SpeedSliderThumb,
    SpeedSliderTrack, SpeedValueText, TabButton, TabPage, VsyncButton, VsyncButtonText,
};

/// Width of the centred debug panel in logical pixels.
const PANEL_WIDTH: f32 = 420.0;

/// Minimum height of the debug panel in logical pixels.
const MIN_PANEL_HEIGHT: f32 = 600.0;

/// Height of the speed slider track in logical pixels.
const SLIDER_HEIGHT: f32 = 18.0;

/// Width of the slider thumb in logical pixels.
const THUMB_WIDTH: f32 = 14.0;

/// Panel background colour.
const PANEL_BACKGROUND: Color = Color::srgba(0.07, 0.08, 0.1, 0.94);

/// Background colour of the active tab and enabled controls.
pub(crate) const ACTIVE_BACKGROUND: Color = Color::srgb(0.22, 0.4, 0.68);

/// Background colour of an inactive button.
pub(crate) const BUTTON_BACKGROUND: Color = Color::srgb(0.16, 0.18, 0.22);

/// Background colour of the slider track.
const TRACK_BACKGROUND: Color = Color::srgb(0.12, 0.13, 0.16);

/// Foreground colour of the slider fill and thumb.
const ACCENT: Color = Color::srgb(0.42, 0.68, 0.98);

/// Spawns the hidden F4 panel.
pub(crate) fn setup(mut commands: Commands) {
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(0.0),
                top: Val::Px(0.0),
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                display: Display::None,
                ..Node::default()
            },
            Visibility::Hidden,
            DebugPanelRoot,
        ))
        .with_children(|root| {
            root.spawn((
                Node {
                    width: Val::Px(PANEL_WIDTH),
                    height: Val::Vh(80.0),
                    min_height: Val::Px(MIN_PANEL_HEIGHT),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(12.0),
                    padding: UiRect::all(Val::Px(14.0)),
                    border: UiRect::all(Val::Px(1.0)),
                    border_radius: BorderRadius::all(Val::Px(8.0)),
                    ..Node::default()
                },
                BackgroundColor(PANEL_BACKGROUND),
                BorderColor::all(DEBUG_BORDER),
            ))
            .with_children(|panel| {
                spawn_tab_bar(panel);
                spawn_scroll_area(panel);
            });
        });
}

/// Builds the scrollable page viewport under the tab bar.
fn spawn_scroll_area(parent: &mut ChildSpawnerCommands<'_>) {
    parent
        .spawn((
            Node {
                width: Val::Percent(100.0),
                flex_grow: 1.0,
                flex_basis: Val::Px(0.0),
                min_height: Val::Px(0.0),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(10.0),
                overflow: Overflow::scroll_y(),
                ..Node::default()
            },
            RelativeCursorPosition::default(),
            super::TabScrollArea,
        ))
        .with_children(|area| {
            spawn_debug_page(area);
            spawn_display_page(area);
        });
}

/// Builds the category tab bar at the top of the panel.
fn spawn_tab_bar(parent: &mut ChildSpawnerCommands<'_>) {
    parent
        .spawn((
            Node {
                flex_direction: FlexDirection::Row,
                column_gap: Val::Px(6.0),
                padding: UiRect::bottom(Val::Px(6.0)),
                border: UiRect::bottom(Val::Px(1.0)),
                ..Node::default()
            },
            BorderColor {
                top: Color::NONE,
                right: Color::NONE,
                bottom: DEBUG_BORDER,
                left: Color::NONE,
            },
        ))
        .with_children(|tabs| {
            spawn_tab(tabs, DebugTab::Debug, "Debug", ACTIVE_BACKGROUND);
            spawn_tab(tabs, DebugTab::Display, "Display", BUTTON_BACKGROUND);
        });
}

/// Builds one category tab button.
fn spawn_tab(parent: &mut ChildSpawnerCommands<'_>, tab: DebugTab, label: &str, background: Color) {
    parent
        .spawn((
            Node {
                padding: UiRect::axes(Val::Px(12.0), Val::Px(4.0)),
                border_radius: DEBUG_RADIUS,
                ..Node::default()
            },
            RelativeCursorPosition::default(),
            TabButton { tab },
            BackgroundColor(background),
        ))
        .with_children(|button| {
            button.spawn((
                Text::new(label),
                TextColor(Color::WHITE),
                TextFont {
                    font_size: bevy::text::FontSize::Px(16.0),
                    ..TextFont::default()
                },
            ));
        });
}

/// Builds the Debug category page.
fn spawn_debug_page(parent: &mut ChildSpawnerCommands<'_>) {
    parent
        .spawn((
            page_node(true),
            Visibility::Visible,
            TabPage {
                tab: DebugTab::Debug,
            },
        ))
        .with_children(|page| {
            page.spawn((
                Text::new("Character speed"),
                TextFont {
                    font_size: bevy::text::FontSize::Px(16.0),
                    ..TextFont::default()
                },
                TextColor(Color::WHITE),
                SpeedValueText,
            ));
            spawn_speed_row(page);
            spawn_fly_button(page);
        });
}

/// Builds the Display category page.
fn spawn_display_page(parent: &mut ChildSpawnerCommands<'_>) {
    parent
        .spawn((
            page_node(false),
            Visibility::Hidden,
            TabPage {
                tab: DebugTab::Display,
            },
        ))
        .with_children(spawn_vsync_button);
}

/// Builds a category page node with its initial visibility.
fn page_node(visible: bool) -> Node {
    Node {
        width: Val::Percent(100.0),
        flex_direction: FlexDirection::Column,
        flex_shrink: 0.0,
        row_gap: Val::Px(10.0),
        display: if visible {
            Display::Flex
        } else {
            Display::None
        },
        ..Node::default()
    }
}

/// Builds the speed slider row with its reset button.
fn spawn_speed_row(parent: &mut ChildSpawnerCommands<'_>) {
    parent
        .spawn(Node {
            width: Val::Percent(100.0),
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Center,
            column_gap: Val::Px(8.0),
            ..Node::default()
        })
        .with_children(|row| {
            spawn_speed_slider(row);
            spawn_reset_speed_button(row);
        });
}

/// Builds the draggable speed slider track and its visual children.
fn spawn_speed_slider(parent: &mut ChildSpawnerCommands<'_>) {
    parent
        .spawn((
            Node {
                flex_grow: 1.0,
                height: Val::Px(SLIDER_HEIGHT),
                border_radius: DEBUG_RADIUS,
                ..Node::default()
            },
            BackgroundColor(TRACK_BACKGROUND),
            RelativeCursorPosition::default(),
            SpeedSliderTrack,
        ))
        .with_children(|track| {
            track.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(0.0),
                    top: Val::Px(4.0),
                    height: Val::Px(SLIDER_HEIGHT - 8.0),
                    width: Val::Percent(0.0),
                    border_radius: BorderRadius::all(Val::Px(2.0)),
                    ..Node::default()
                },
                BackgroundColor(ACCENT),
                SpeedSliderFill,
            ));
            track.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Percent(0.0),
                    top: Val::Px(0.0),
                    width: Val::Px(THUMB_WIDTH),
                    height: Val::Px(SLIDER_HEIGHT),
                    margin: UiRect::left(Val::Px(-THUMB_WIDTH / 2.0)),
                    border_radius: BorderRadius::all(Val::Px(3.0)),
                    ..Node::default()
                },
                BackgroundColor(ACCENT),
                SpeedSliderThumb,
            ));
        });
}

/// Builds the compact reset button to the right of the speed slider.
fn spawn_reset_speed_button(parent: &mut ChildSpawnerCommands<'_>) {
    parent
        .spawn((
            Node {
                flex_shrink: 0.0,
                height: Val::Px(SLIDER_HEIGHT),
                padding: UiRect::horizontal(Val::Px(8.0)),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                border: UiRect::all(Val::Px(1.0)),
                border_radius: DEBUG_RADIUS,
                ..Node::default()
            },
            RelativeCursorPosition::default(),
            BackgroundColor(BUTTON_BACKGROUND),
            BorderColor::all(DEBUG_BORDER),
            ResetSpeedButton,
        ))
        .with_children(|button| {
            button.spawn((
                Text::new("Reset"),
                TextFont {
                    font_size: bevy::text::FontSize::Px(12.0),
                    ..TextFont::default()
                },
                TextColor(Color::WHITE),
            ));
        });
}

/// Builds the flying mode toggle button.
fn spawn_fly_button(parent: &mut ChildSpawnerCommands<'_>) {
    spawn_toggle_button(parent, "Flying: Off", FlyButton, FlyButtonText);
}

/// Builds the vsync toggle button.
fn spawn_vsync_button(parent: &mut ChildSpawnerCommands<'_>) {
    spawn_toggle_button(parent, "Vsync: On", VsyncButton, VsyncButtonText);
}

/// Builds one wide toggle button with a label.
fn spawn_toggle_button<T: Component, L: Component>(
    parent: &mut ChildSpawnerCommands<'_>,
    label: &str,
    marker: T,
    text_marker: L,
) {
    parent
        .spawn((
            Node {
                width: Val::Percent(100.0),
                padding: UiRect::axes(Val::Px(10.0), Val::Px(8.0)),
                border: UiRect::all(Val::Px(1.0)),
                border_radius: DEBUG_RADIUS,
                ..Node::default()
            },
            BackgroundColor(BUTTON_BACKGROUND),
            BorderColor::all(DEBUG_BORDER),
            RelativeCursorPosition::default(),
            marker,
        ))
        .with_children(|button| {
            button.spawn((
                Text::new(label),
                TextFont {
                    font_size: bevy::text::FontSize::Px(16.0),
                    ..TextFont::default()
                },
                TextColor(Color::WHITE),
                text_marker,
            ));
        });
}
