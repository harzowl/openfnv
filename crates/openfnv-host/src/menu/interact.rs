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
use crate::menu::{Action, MAX_SAVES, Page, StartMenu};
use crate::{DataDirectory, InGameSettings, SessionHost};

/// Pointer and keyboard state read by the menu interaction system.
#[derive(SystemParam)]
pub(crate) struct MenuInput<'w, 's> {
    /// Keyboard button state.
    keys: Res<'w, ButtonInput<KeyCode>>,

    /// Mouse button state.
    mouse: Res<'w, ButtonInput<MouseButton>>,

    /// Menu rows under the pointer.
    buttons: Query<'w, 's, (&'static RelativeCursorPosition, &'static MenuButton)>,
}

/// Handles Escape, navigation, clicks and the chosen menu action.
pub(crate) fn interact(
    input: MenuInput<'_, '_>,
    in_game: Option<Res<InGameSettings>>,
    data: Option<Res<DataDirectory>>,
    console: Option<Res<ConsoleState>>,
    mut menu: ResMut<StartMenu>,
    mut host: ResMut<SessionHost>,
    mut exit: MessageWriter<AppExit>,
) {
    let data = data.as_deref();
    let console_open = console.as_deref().is_some_and(ConsoleState::is_open);

    if input.keys.just_pressed(KeyCode::Escape) && !console_open {
        if menu.is_open() {
            menu.go_back(data);
        } else {
            menu.open(data);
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

    if input.keys.just_pressed(KeyCode::ArrowDown) {
        menu.move_selection(1, actions.len());
    }

    if input.keys.just_pressed(KeyCode::ArrowUp) {
        menu.move_selection(-1, actions.len());
    }

    if input.keys.just_pressed(KeyCode::Enter)
        && let Some(action) = actions.get(menu.selected).copied()
    {
        execute(action, &mut menu, &mut host, data, pages, &mut exit);

        return;
    }

    if input.mouse.just_pressed(MouseButton::Left)
        && let Some(action) = clicked_action(&input.buttons)
    {
        menu.select_action(&actions, action);
        execute(action, &mut menu, &mut host, data, pages, &mut exit);
    }
}

/// Returns the action of the topmost clicked row, if any.
fn clicked_action(buttons: &Query<(&RelativeCursorPosition, &MenuButton)>) -> Option<Action> {
    buttons
        .iter()
        .find(|(cursor, _)| cursor.cursor_over)
        .map(|(_, button)| button.action)
}

/// Runs one menu action against the session and save directory.
fn execute(
    action: Action,
    menu: &mut StartMenu,
    host: &mut SessionHost,
    data: Option<&DataDirectory>,
    pages: usize,
    exit: &mut MessageWriter<AppExit>,
) {
    match action {
        Action::Continue => menu.close(),
        Action::SavePage => menu.set_page(Page::Save, data),
        Action::LoadPage => menu.set_page(Page::Load, data),
        Action::SettingsPage => menu.set_page(Page::Settings, data),
        Action::HelpPage => menu.set_page(Page::Help, data),
        Action::QuitPage => menu.set_page(Page::Quit, data),
        Action::Back => menu.go_back(data),
        Action::OpenSettings { index } if index < pages => {
            menu.set_page(Page::Section { index }, data);
        }
        Action::OpenSettings { .. } => menu.set_page(Page::Settings, data),
        Action::NewSave => start_new_save(menu, host, data),
        Action::OverwriteSave { index } => overwrite_save(menu, host, data, index),
        Action::LoadSave { index } => load_save(menu, host, index),
        Action::ExitGame => {
            menu.close();

            let _ = exit.write(AppExit::Success);
        }
    }
}

/// Writes a new numbered save into the normal save directory.
fn start_new_save(menu: &mut StartMenu, host: &mut SessionHost, data: Option<&DataDirectory>) {
    if menu.user_save_count() >= MAX_SAVES {
        menu.status = "Save limit reached.".to_string();

        return;
    }

    let number = menu.next_save_number();

    write_save(menu, host, data, None, number);
}

/// Overwrites one existing save file.
fn overwrite_save(
    menu: &mut StartMenu,
    host: &mut SessionHost,
    data: Option<&DataDirectory>,
    index: usize,
) {
    let Some(entry) = menu.entries.get(index).cloned() else {
        return;
    };
    let Some(number) = entry.header.as_ref().map(|header| header.save_number) else {
        menu.status = "Corrupt".to_string();

        return;
    };

    write_save(menu, host, data, Some(&entry.path), number);
}

/// Builds and writes one save file, refreshing or closing the menu on success.
fn write_save(
    menu: &mut StartMenu,
    host: &mut SessionHost,
    data: Option<&DataDirectory>,
    path: Option<&std::path::Path>,
    number: u32,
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

    tracing::info!(save = number, "game saved");
    menu.refresh(data);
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
