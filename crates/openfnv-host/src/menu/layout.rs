//! Start menu static page layout.

use crate::ui::{column_flex, full_percent, hidden_display};

use bevy::prelude::*;
use bevy::ui::RelativeCursorPosition;

use crate::InGameSettings;
use crate::menu::settings;
use crate::menu::{Action, BUTTON_BACKGROUND, HUD_ACCENT, PANEL_BACKGROUND, Page};

/// Width of the centred menu panel in logical pixels.
const PANEL_WIDTH: f32 = 620.0;

/// Diameter of button rows and list rows.
const PANEL_PADDING: f32 = 18.0;

/// Root of the whole StartMenu overlay.
#[derive(Component)]
pub(crate) struct MenuRoot;

/// One page container shown while its page is active.
#[derive(Component, Clone, Copy)]
pub(crate) struct MenuPageRoot {
    /// Page shown by this container.
    pub(crate) page: Page,
}

/// Clickable menu row tied to an action.
#[derive(Component, Clone, Copy)]
pub(crate) struct MenuButton {
    /// Action run when the row is activated.
    pub(crate) action: Action,

    /// Whether the row accepts clicks and hover highlighting.
    pub(crate) enabled: bool,
}

/// Which save list a container renders.
#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SaveListKind {
    /// Save page list with the new-save row.
    Save,

    /// Load page list without the new-save row.
    Load,
}

/// Container whose children are rebuilt when the save list changes.
#[derive(Component)]
pub(crate) struct SaveListRoot {
    /// List rendered under this container.
    pub(crate) kind: SaveListKind,
}

/// Status line below the active page.
#[derive(Component)]
pub(crate) struct MenuStatusText;

/// Spawns the hidden StartMenu overlay and all static pages.
pub(crate) fn setup(mut commands: Commands, in_game: Option<Res<InGameSettings>>) {
    let in_game = in_game.as_deref().cloned().unwrap_or_default();
    commands
        .spawn((
            crate::ui::centered_overlay(),
            BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.55)),
            Visibility::Hidden,
            MenuRoot,
        ))
        .with_children(|root| {
            root.spawn((
                Node {
                    width: Val::Px(PANEL_WIDTH),
                    max_height: Val::Vh(88.0),
                    flex_direction: column_flex(),
                    row_gap: Val::Px(10.0),
                    padding: UiRect::all(Val::Px(PANEL_PADDING)),
                    overflow: Overflow::clip_y(),
                    ..Node::default()
                },
                BackgroundColor(PANEL_BACKGROUND),
            ))
            .with_children(|panel| {
                spawn_title_page(panel);
                spawn_new_game_confirm_page(panel);
                spawn_main_page(panel);
                spawn_list_page(panel, Page::Save, "Save", SaveListKind::Save);
                spawn_list_page(panel, Page::Load, "Load", SaveListKind::Load);
                spawn_settings_pages(panel, &in_game);
                spawn_help_page(panel);
                spawn_quit_page(panel);
                panel.spawn((
                    crate::ui::empty_text(),
                    crate::ui::font(14.0),
                    TextColor(HUD_ACCENT),
                    MenuStatusText,
                ));
            });
        });
}

/// Builds one hidden page container with a title.
fn spawn_page<F>(parent: &mut ChildSpawnerCommands<'_>, page: Page, title: &str, body: F)
where
    F: FnOnce(&mut ChildSpawnerCommands<'_>),
{
    parent
        .spawn((
            Node {
                width: full_percent(),
                flex_direction: column_flex(),
                row_gap: Val::Px(8.0),
                display: hidden_display(),
                ..Node::default()
            },
            Visibility::Hidden,
            MenuPageRoot { page },
        ))
        .with_children(|root| {
            root.spawn((
                Text::new(title),
                crate::ui::font(24.0),
                TextColor(HUD_ACCENT),
            ));
            body(root);
        });
}

/// Label and action for one generated menu page button.
#[derive(Clone, Copy)]
struct MenuActionButton {
    /// Text shown on the button row.
    label: &'static str,

    /// Action dispatched when the row is activated.
    action: Action,
}

/// Buttons shared by the title and pause menu pages.
const SHARED_PAGE_ACTIONS: [MenuActionButton; 4] = [
    MenuActionButton {
        label: "Load",
        action: Action::LoadPage,
    },
    MenuActionButton {
        label: "Settings",
        action: Action::SettingsPage,
    },
    MenuActionButton {
        label: "Help",
        action: Action::HelpPage,
    },
    MenuActionButton {
        label: "Quit",
        action: Action::QuitPage,
    },
];

/// Spawns one button for every label and action pair in order.
fn spawn_action_buttons(
    page: &mut ChildSpawnerCommands<'_>,
    buttons: impl IntoIterator<Item = MenuActionButton>,
) {
    for button in buttons {
        spawn_button(page, button.label, button.action);
    }
}

/// Builds the launch title menu page.
fn spawn_title_page(panel: &mut ChildSpawnerCommands<'_>) {
    spawn_page(panel, Page::Title, "OpenFNV", |page| {
        let leading = [MenuActionButton {
            label: "New Game",
            action: Action::TitleNewGame,
        }];

        spawn_action_buttons(page, leading.into_iter().chain(SHARED_PAGE_ACTIONS));
    });
}

/// Builds the New Game confirmation prompt.
fn spawn_new_game_confirm_page(panel: &mut ChildSpawnerCommands<'_>) {
    spawn_page(panel, Page::ConfirmNewGame, "New Game", |page| {
        page.spawn(crate::ui::UiText::body(
            "Are you sure you want to start a new game?",
        ));
        spawn_button(page, "Yes", Action::ConfirmNewGame);
        spawn_button(page, "No", Action::CancelNewGame);
    });
}

/// Builds the pause menu's main action page.
fn spawn_main_page(panel: &mut ChildSpawnerCommands<'_>) {
    spawn_page(panel, Page::Main, "OpenFNV", |page| {
        let leading = [
            MenuActionButton {
                label: "Continue",
                action: Action::Continue,
            },
            MenuActionButton {
                label: "Save",
                action: Action::SavePage,
            },
        ];

        spawn_action_buttons(page, leading.into_iter().chain(SHARED_PAGE_ACTIONS));
    });
}

/// Builds a save or load page with a dynamic list container.
fn spawn_list_page(
    panel: &mut ChildSpawnerCommands<'_>,
    page: Page,
    title: &str,
    kind: SaveListKind,
) {
    spawn_page(panel, page, title, |root| {
        root.spawn((
            Node {
                width: full_percent(),
                flex_direction: column_flex(),
                row_gap: Val::Px(6.0),
                ..Node::default()
            },
            SaveListRoot { kind },
        ));
        spawn_button(root, "Back", Action::Back);
    });
}

/// Builds the settings category list and every generated settings page.
fn spawn_settings_pages(panel: &mut ChildSpawnerCommands<'_>, in_game: &InGameSettings) {
    let titles: Vec<String> = in_game
        .pages()
        .iter()
        .map(|page| page.title.clone())
        .collect();
    spawn_page(panel, Page::Settings, "Settings", |root| {
        for (index, title) in titles.iter().enumerate() {
            spawn_button(root, title, Action::OpenSettings { index });
        }

        spawn_button(root, "Back", Action::Back);
    });

    for (index, page) in in_game.pages().iter().enumerate() {
        spawn_page(panel, Page::Section { index }, &page.title, |root| {
            settings::spawn_page(root, page);
            spawn_button(root, "Back", Action::Back);
        });
    }
}

/// Builds the help page with the current keyboard controls.
fn spawn_help_page(panel: &mut ChildSpawnerCommands<'_>) {
    spawn_page(panel, Page::Help, "Help", |root| {
        let lines = [
            "WASD - move",
            "Mouse - look",
            "Space - jump",
            "E - use",
            "~ - console",
            "F5 - quicksave",
            "F9 - quickload",
            "Esc - pause menu",
        ];

        for line in lines {
            root.spawn(crate::ui::UiText::body(line));
        }

        spawn_button(root, "Back", Action::Back);
    });
}

/// Builds the quit confirmation page.
fn spawn_quit_page(panel: &mut ChildSpawnerCommands<'_>) {
    spawn_page(panel, Page::Quit, "Quit", |root| {
        root.spawn(crate::ui::UiText::body("Are you sure you want to quit?"));
        spawn_button(root, "Exit Game", Action::ExitGame);
        spawn_button(root, "Cancel", Action::Back);
    });
}

/// Builds one clickable save-list row with a dimmed state when disabled.
pub(crate) fn spawn_list_row(
    parent: &mut ChildSpawnerCommands<'_>,
    label: &str,
    action: Action,
    enabled: bool,
) {
    let background = if enabled {
        BUTTON_BACKGROUND
    } else {
        PANEL_BACKGROUND
    };
    let color = if enabled {
        Color::WHITE
    } else {
        Color::srgb(0.5, 0.5, 0.5)
    };
    spawn_row(parent, label, action, enabled, background, color, 16.0);
}

/// Builds one full-width clickable button row.
pub(crate) fn spawn_button(parent: &mut ChildSpawnerCommands<'_>, label: &str, action: Action) {
    spawn_row(
        parent,
        label,
        action,
        true,
        BUTTON_BACKGROUND,
        Color::WHITE,
        18.0,
    );
}

/// Builds one full-width clickable row with a background and label.
fn spawn_row(
    parent: &mut ChildSpawnerCommands<'_>,
    label: &str,
    action: Action,
    enabled: bool,
    background: Color,
    text_color: Color,
    font_size: f32,
) {
    parent
        .spawn((
            Node {
                width: full_percent(),
                padding: UiRect::axes(Val::Px(12.0), Val::Px(8.0)),
                ..Node::default()
            },
            BackgroundColor(background),
            RelativeCursorPosition::default(),
            MenuButton { action, enabled },
        ))
        .with_children(|row| {
            let mut text = crate::ui::UiText::new(label, font_size);
            text.color = TextColor(text_color);
            row.spawn(text);
        });
}
