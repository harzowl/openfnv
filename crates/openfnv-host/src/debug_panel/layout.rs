//! Static layout for the temporary F4 debug panel.
// TODO(#266): remove with the retail console and UI.

use bevy::prelude::*;
use bevy::ui::RelativeCursorPosition;

use crate::debug::{DebugTab, OVERLAY_BACKGROUND};
use crate::in_game::InGameSettings;

use super::TabButton;

/// Width of the centred debug panel in logical pixels.
const PANEL_WIDTH: f32 = 420.0;

/// Minimum height of the debug panel in logical pixels.
const MIN_PANEL_HEIGHT: f32 = 600.0;

/// Background colour of the active tab and enabled controls.
pub(crate) const ACTIVE_BACKGROUND: Color = Color::srgb(0.6, 0.45, 0.15);

/// Background colour of an inactive button.
pub(crate) const BUTTON_BACKGROUND: Color = Color::srgba(0.2, 0.2, 0.2, 0.9);

/// Spawns the hidden F4 panel.
pub(crate) fn setup(mut commands: Commands, in_game: Option<Res<InGameSettings>>) {
    let in_game = in_game.as_deref().cloned().unwrap_or_default();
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
                spawn_tab_bar(panel, &in_game);
                spawn_scroll_area(panel, &in_game);
            });
        });
}

/// Builds the scrollable page viewport under the tab bar.
fn spawn_scroll_area(parent: &mut ChildSpawnerCommands<'_>, in_game: &InGameSettings) {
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
            for (index, page) in in_game.pages().iter().enumerate() {
                super::in_game::spawn_page(area, index, page);
            }
        });
}

/// Builds the category tab bar at the top of the panel.
fn spawn_tab_bar(parent: &mut ChildSpawnerCommands<'_>, in_game: &InGameSettings) {
    parent
        .spawn((Node {
            flex_direction: FlexDirection::Row,
            column_gap: Val::Px(6.0),
            padding: UiRect::bottom(Val::Px(6.0)),
            ..Node::default()
        },))
        .with_children(|tabs| {
            for (index, page) in in_game.pages().iter().enumerate() {
                let background = if index == 0 {
                    ACTIVE_BACKGROUND
                } else {
                    BUTTON_BACKGROUND
                };
                spawn_tab(tabs, DebugTab::InGame { index }, &page.title, background);
            }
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
                crate::ui::font(16.0),
            ));
        });
}

/// Builds a category page node with its initial visibility.
pub(crate) fn page_node(visible: bool) -> Node {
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
