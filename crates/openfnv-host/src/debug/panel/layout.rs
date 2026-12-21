//! Static layout for the F4 debug panel.

use crate::ui::{column_flex, full_percent, grow_flex, hidden_display, no_flex_shrink, row_flex};

use bevy::prelude::*;
use bevy::ui::RelativeCursorPosition;

use crate::InGameSettings;
use crate::debug::{DebugTab, OVERLAY_BACKGROUND};
use crate::in_game::InGamePage;
use crate::menu::{ACTIVE_BACKGROUND, BUTTON_BACKGROUND, settings};

use super::{DebugPanelRoot, TabButton, TabPage};

/// Width of the centred debug panel in logical pixels.
const PANEL_WIDTH: f32 = 420.0;

/// Minimum height of the debug panel in logical pixels.
const MIN_PANEL_HEIGHT: f32 = 600.0;

/// Spawns the hidden F4 panel.
pub(crate) fn setup(mut commands: Commands, settings: Option<Res<InGameSettings>>) {
    let installed = settings.as_deref().cloned().unwrap_or_default();
    let mut pages = InGameSettings::debug_pages(openfnv_settings::Settings::SECTIONS)
        .pages()
        .to_vec();
    pages.extend(installed.pages().iter().cloned());
    commands
        .spawn((
            Node {
                display: hidden_display(),
                ..crate::ui::centered_overlay()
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
                    flex_direction: column_flex(),
                    row_gap: Val::Px(12.0),
                    padding: UiRect::all(Val::Px(14.0)),
                    ..Node::default()
                },
                BackgroundColor(OVERLAY_BACKGROUND),
            ))
            .with_children(|panel| {
                spawn_tab_bar(panel, &pages);
                spawn_scroll_area(panel, &pages);
            });
        });
}

/// Builds the scrollable page viewport under the tab bar.
fn spawn_scroll_area(parent: &mut ChildSpawnerCommands<'_>, pages: &[InGamePage]) {
    parent
        .spawn((
            Node {
                width: full_percent(),
                flex_grow: grow_flex(),
                flex_basis: Val::Px(0.0),
                min_height: Val::Px(0.0),
                flex_direction: column_flex(),
                row_gap: Val::Px(10.0),
                overflow: Overflow::scroll_y(),
                ..Node::default()
            },
            RelativeCursorPosition::default(),
            super::TabScrollArea,
        ))
        .with_children(|area| {
            for (index, page) in pages.iter().enumerate() {
                spawn_page(area, index, page);
            }
        });
}

/// Builds one hidden category page and its linked controls.
fn spawn_page(parent: &mut ChildSpawnerCommands<'_>, index: usize, page: &InGamePage) {
    parent
        .spawn((
            page_node(false),
            Visibility::Hidden,
            TabPage {
                tab: DebugTab::InGame { index },
            },
        ))
        .with_children(|page_node| {
            settings::spawn_page(page_node, page);

            if index == 0 {
                super::cycle::spawn(page_node);
            }
        });
}

/// Builds the category tab bar at the top of the panel.
fn spawn_tab_bar(parent: &mut ChildSpawnerCommands<'_>, pages: &[InGamePage]) {
    parent
        .spawn(Node {
            flex_direction: row_flex(),
            column_gap: Val::Px(6.0),
            padding: UiRect::bottom(Val::Px(6.0)),
            ..Node::default()
        })
        .with_children(|tabs| {
            for (index, page) in pages.iter().enumerate() {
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
        width: full_percent(),
        flex_direction: column_flex(),
        flex_shrink: no_flex_shrink(),
        row_gap: Val::Px(10.0),
        display: if visible {
            Display::Flex
        } else {
            Display::None
        },
        ..Node::default()
    }
}
