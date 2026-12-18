//! Start menu key, mouse and action handling.

use bevy::app::AppExit;
use bevy::ecs::message::MessageWriter;
use bevy::ecs::system::SystemParam;
use bevy::input::ButtonInput;
use bevy::input::keyboard::KeyCode;
use bevy::input::mouse::MouseButton;
use bevy::prelude::*;
use bevy::ui::RelativeCursorPosition;

use crate::console::ConsoleState;
use crate::menu::layout::MenuButton;
use crate::menu::{Action, Page, StartMenu};
use crate::save_catalog::SaveCatalog;
use crate::{DataDirectory, InGameSettings, SessionHost};

/// Pointer and keyboard state read by the menu interaction system.
#[derive(SystemParam)]
pub(crate) struct MenuInput<'w, 's> {
    /// Keyboard button state.
    keys: Res<'w, ButtonInput<KeyCode>>,

    /// Mouse button state.
    mouse: Res<'w, ButtonInput<MouseButton>>,

    /// Menu rows under the pointer.
    buttons: Query<
        'w,
        's,
        (
            &'static RelativeCursorPosition,
            &'static MenuButton,
            &'static InheritedVisibility,
        ),
    >,
}

/// Mutable menu resources used by one interaction pass.
#[derive(SystemParam)]
pub(crate) struct MenuState<'w> {
    /// Generated in-game settings pages, when installed.
    in_game: Option<Res<'w, InGameSettings>>,

    /// Save directory resource, when installed.
    data: Option<Res<'w, DataDirectory>>,

    /// Console state used to block menu input while open.
    console: Option<Res<'w, ConsoleState>>,

    /// Background save scanner shared by the menu pages.
    catalog: Option<ResMut<'w, SaveCatalog>>,

    /// Menu page, selection and cached entries.
    menu: ResMut<'w, StartMenu>,

    /// Running session host receiving chosen actions.
    host: ResMut<'w, SessionHost>,

    /// Application exit writer for the quit confirmation.
    exit: MessageWriter<'w, AppExit>,
}

/// Handles Escape, navigation, clicks and the chosen menu action.
pub(crate) fn interact(input: MenuInput<'_, '_>, mut state: MenuState<'_>) {
    let MenuState {
        in_game,
        data,
        console,
        catalog,
        menu,
        host,
        exit,
    } = &mut state;
    let data = data.as_deref();
    let console_open = console.as_deref().is_some_and(ConsoleState::is_open);
    let catalog = catalog.as_deref_mut();
    let menu = &mut **menu;
    let host = &mut **host;

    if input.keys.just_pressed(KeyCode::Escape) && !console_open {
        if menu.is_open() {
            menu.go_back(data, catalog);
        } else {
            menu.open(data, catalog);
        }

        return;
    }

    if !menu.is_open() {
        return;
    }

    let pages = in_game
        .as_ref()
        .map_or(0, |settings| settings.pages().len());
    let actions = menu.actions(pages);

    if let Some(action) = handle_menu_input(&input, menu, &actions) {
        execute(action, menu, host, data, pages, exit, catalog);
    }
}

/// Applies arrow keys, Enter and mouse clicks, returning the chosen action.
fn handle_menu_input(
    input: &MenuInput<'_, '_>,
    menu: &mut StartMenu,
    actions: &[Action],
) -> Option<Action> {
    if input.keys.just_pressed(KeyCode::ArrowDown) {
        menu.move_selection(1, actions.len());
    }

    if input.keys.just_pressed(KeyCode::ArrowUp) {
        menu.move_selection(-1, actions.len());
    }

    if input.keys.just_pressed(KeyCode::Enter) {
        return actions.get(menu.selected).copied();
    }

    if input.mouse.just_pressed(MouseButton::Left)
        && let Some(action) = clicked_action(&input.buttons)
        && actions.contains(&action)
    {
        menu.select_action(actions, action);

        return Some(action);
    }

    None
}

/// Returns the action of the topmost visible clicked row, if any.
fn clicked_action(
    buttons: &Query<(&RelativeCursorPosition, &MenuButton, &InheritedVisibility)>,
) -> Option<Action> {
    buttons
        .iter()
        .find(|(cursor, button, visibility)| {
            cursor.cursor_over && button.enabled && visibility.get()
        })
        .map(|(_, button, _)| button.action)
}

/// Runs one menu action against the session and save directory.
fn execute(
    action: Action,
    menu: &mut StartMenu,
    host: &mut SessionHost,
    data: Option<&DataDirectory>,
    pages: usize,
    exit: &mut MessageWriter<AppExit>,
    catalog: Option<&mut SaveCatalog>,
) {
    match action {
        Action::Continue => menu.close(),
        Action::SavePage => menu.set_page(Page::Save, data, catalog),
        Action::LoadPage => menu.set_page(Page::Load, data, catalog),
        Action::SettingsPage => menu.set_page(Page::Settings, data, None),
        Action::HelpPage => menu.set_page(Page::Help, data, None),
        Action::QuitPage => menu.set_page(Page::Quit, data, None),
        Action::Back => menu.go_back(data, catalog),
        Action::PreviousPage => menu.previous_page(data, catalog),
        Action::NextPage => menu.next_page(data, catalog),
        Action::OpenSettings { index } if index < pages => {
            menu.set_page(Page::Section { index }, data, None);
        }
        Action::OpenSettings { .. } => menu.set_page(Page::Settings, data, None),
        Action::NewSave => start_new_save(menu, host, data, catalog),
        Action::OverwriteSave { index } => overwrite_save(menu, host, data, index, catalog),
        Action::LoadSave { index } => load_save(menu, host, index),
        Action::ExitGame => {
            menu.close();

            let _ = exit.write(AppExit::Success);
        }
    }
}

/// Writes a new numbered save into the normal save directory.
fn start_new_save(
    menu: &mut StartMenu,
    host: &mut SessionHost,
    data: Option<&DataDirectory>,
    catalog: Option<&mut SaveCatalog>,
) {
    if menu.user_save_count() >= StartMenu::max_saves() {
        menu.status = "Save limit reached.".to_string();

        return;
    }

    let number = menu.next_save_number();

    write_save(menu, host, data, None, number, catalog);
}

/// Overwrites one existing save file.
fn overwrite_save(
    menu: &mut StartMenu,
    host: &mut SessionHost,
    data: Option<&DataDirectory>,
    index: usize,
    catalog: Option<&mut SaveCatalog>,
) {
    let Some(entry) = menu.entries.get(index).cloned() else {
        return;
    };
    let Some(number) = entry.header.as_ref().map(|header| header.save_number) else {
        menu.status = "Corrupt".to_string();

        return;
    };

    write_save(menu, host, data, Some(&entry.path), number, catalog);
}

/// Builds and writes one save file, refreshing or closing the menu on success.
fn write_save(
    menu: &mut StartMenu,
    host: &mut SessionHost,
    data: Option<&DataDirectory>,
    path: Option<&std::path::Path>,
    number: u32,
    mut catalog: Option<&mut SaveCatalog>,
) {
    let Some(session) = host.session.as_ref() else {
        menu.status = "Save failed.".to_string();

        return;
    };
    let Ok(document) = session.save_document(number) else {
        menu.status = "Save failed.".to_string();

        return;
    };
    let target = match path {
        Some(path) => path.to_path_buf(),
        None => {
            let Some(data) = data else {
                menu.status = "Save failed.".to_string();

                return;
            };

            data.saves_directory()
                .join(openfnv_save::file_name(&document.header))
        }
    };

    if let Err(error) = openfnv_save::write_document(&target, &document) {
        tracing::warn!(%error, "save failed");
        menu.status = "Save failed.".to_string();

        return;
    }

    if let (Some(data), Some(catalog)) = (data, catalog.as_deref_mut()) {
        catalog.record_saved(&data.saves_directory(), target, document.header.clone());
    }

    tracing::info!(save = number, "game saved");
    menu.refresh(data, catalog);
    menu.close();
}

/// Loads one save entry into the running session.
fn load_save(menu: &mut StartMenu, host: &mut SessionHost, index: usize) {
    let Some(entry) = menu.entries.get(index).cloned() else {
        return;
    };

    if entry.header.is_none() {
        menu.status = "Corrupt".to_string();

        return;
    }

    let Some(session) = host.session.as_mut() else {
        menu.status = "Load failed.".to_string();

        return;
    };

    if let Err(error) = session.load(&entry.path) {
        tracing::warn!(%error, "load failed");
        menu.status = "Load failed.".to_string();

        return;
    }

    tracing::info!(path = ?entry.path.file_name(), "game loaded");
    menu.close();
}
