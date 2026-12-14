//! Static layout for the temporary F4 debug panel.
// TODO(#266): remove with the retail console and UI.

use bevy::prelude::*;
use bevy::ui::RelativeCursorPosition;

use crate::debug::{DebugTab, OVERLAY_BACKGROUND};

use super::SpeedSliderFill;
use super::SpeedSliderTrack;
use super::SpeedValueText;
use super::TabButton;
use super::TabPage;
use super::time::{TimeSliderFill, TimeSliderTrack, TimeValueText};
use super::{FlyButton, FlyButtonText, ResetSpeedButton};
use super::{VsyncButton, VsyncButtonText};

/// Width of the centred debug panel in logical pixels.
const PANEL_WIDTH: f32 = 420.0;

/// Minimum height of the debug panel in logical pixels.
const MIN_PANEL_HEIGHT: f32 = 600.0;

/// Height of a slider track in logical pixels.
const SLIDER_HEIGHT: f32 = 18.0;

/// Background colour of the active tab and enabled controls.
pub(crate) const ACTIVE_BACKGROUND: Color = Color::srgb(0.6, 0.45, 0.15);

/// Background colour of an inactive button.
pub(crate) const BUTTON_BACKGROUND: Color = Color::srgba(0.2, 0.2, 0.2, 0.9);

/// Background colour of a slider track.
const TRACK_BACKGROUND: Color = Color::srgba(0.15, 0.15, 0.15, 0.9);

/// Foreground colour of slider fills.
const ACCENT: Color = Color::srgb(0.9, 0.7, 0.2);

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
            super::DebugPanelRoot,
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
                    ..Node::default()
                },
                BackgroundColor(OVERLAY_BACKGROUND),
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
        .spawn((Node {
            flex_direction: FlexDirection::Row,
            column_gap: Val::Px(6.0),
            padding: UiRect::bottom(Val::Px(6.0)),
            ..Node::default()
        },))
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
            page.spawn((
                Text::new("Time 10:00"),
                TextFont {
                    font_size: bevy::text::FontSize::Px(16.0),
                    ..TextFont::default()
                },
                TextColor(Color::WHITE),
                TimeValueText,
            ));
            spawn_slider(
                page,
                Node {
                    width: Val::Percent(100.0),
                    height: Val::Px(SLIDER_HEIGHT),
                    ..Node::default()
                },
                TimeSliderTrack,
                TimeSliderFill,
            );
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
            spawn_slider(
                row,
                Node {
                    flex_grow: 1.0,
                    height: Val::Px(SLIDER_HEIGHT),
                    ..Node::default()
                },
                SpeedSliderTrack,
                SpeedSliderFill,
            );
            spawn_reset_speed_button(row);
        });
}

/// Builds one draggable slider track and its fill child.
fn spawn_slider<T: Component, F: Component>(
    parent: &mut ChildSpawnerCommands<'_>,
    node: Node,
    track_marker: T,
    fill_marker: F,
) {
    parent
        .spawn((
            node,
            BackgroundColor(TRACK_BACKGROUND),
            RelativeCursorPosition::default(),
            track_marker,
        ))
        .with_children(|track| {
            track.spawn((
                Node {
                    height: Val::Percent(100.0),
                    width: Val::Percent(0.0),
                    top: Val::Px(0.0),
                    left: Val::Px(0.0),
                    position_type: PositionType::Absolute,
                    ..Node::default()
                },
                BackgroundColor(ACCENT),
                fill_marker,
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
                ..Node::default()
            },
            RelativeCursorPosition::default(),
            BackgroundColor(BUTTON_BACKGROUND),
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
                ..Node::default()
            },
            BackgroundColor(BUTTON_BACKGROUND),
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
