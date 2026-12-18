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
use crate::ui::toast::Toasts;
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

    /// Top-right toast notifications for save and load results.
    toasts: Option<ResMut<'w, Toasts>>,

    /// Menu page, selection and cached entries.
    menu: ResMut<'w, StartMenu>,

    /// Running session host receiving chosen actions.
    host: ResMut<'w, SessionHost>,

    /// Application exit writer for the quit confirmation.
    exit: MessageWriter<'w, AppExit>,
}

/// Save-related resources passed to one menu action.
struct SaveContext<'a> {
    /// Save directory resource, when installed.
    data: Option<&'a DataDirectory>,

    /// Background save scanner shared by the menu pages.
    catalog: Option<&'a mut SaveCatalog>,

    /// Top-right toast notifications for save and load results.
    toasts: Option<&'a mut Toasts>,
}

/// Handles Escape, navigation, clicks and the chosen menu action.
pub(crate) fn interact(input: MenuInput<'_, '_>, mut state: MenuState<'_>) {
    let MenuState {
        in_game,
        data,
        console,
        catalog,
        toasts,
        menu,
        host,
        exit,
    } = &mut state;
    let data = data.as_deref();
    let console_open = console.as_deref().is_some_and(ConsoleState::is_open);
    let catalog = catalog.as_deref_mut();
    let toasts = toasts.as_deref_mut();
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
        let save = SaveContext {
            data,
            catalog,
            toasts,
        };
        execute(action, menu, host, pages, exit, save);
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
    pages: usize,
    exit: &mut MessageWriter<AppExit>,
    save: SaveContext<'_>,
) {
    let SaveContext {
        data,
        catalog,
        toasts,
    } = save;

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
        Action::NewSave => start_new_save(menu, host, data, catalog, toasts),
        Action::OverwriteSave { index } => overwrite_save(menu, host, data, index, catalog, toasts),
        Action::LoadSave { index } => load_save(menu, host, index, toasts),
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
    toasts: Option<&mut Toasts>,
) {
    if menu.user_save_count() >= StartMenu::max_saves() {
        menu.status = "Save limit reached.".to_string();

        return;
    }

    let number = menu.next_save_number();

    write_save(menu, host, data, None, number, catalog, toasts);
}

/// Overwrites one existing save file.
fn overwrite_save(
    menu: &mut StartMenu,
    host: &mut SessionHost,
    data: Option<&DataDirectory>,
    index: usize,
    catalog: Option<&mut SaveCatalog>,
    toasts: Option<&mut Toasts>,
) {
    let Some(entry) = menu.entries.get(index).cloned() else {
        return;
    };
    let Some(number) = entry.header.as_ref().map(|header| header.save_number) else {
        menu.status = "Corrupt".to_string();

        return;
    };

    write_save(menu, host, data, Some(&entry.path), number, catalog, toasts);
}

/// Shows one toast message when the toast resource is present.
fn notify(toasts: Option<&mut Toasts>, message: &str) {
    if let Some(toasts) = toasts {
        toasts.push(message);
    }
}

/// Records a failed save on the menu status line and toast column.
fn fail_save(menu: &mut StartMenu, toasts: Option<&mut Toasts>) {
    menu.status = "Save failed.".to_string();
    notify(toasts, "Save failed.");
}

/// Resolves the target path for a save document.
fn save_target(
    data: Option<&DataDirectory>,
    path: Option<&std::path::Path>,
    document: &openfnv_save::SaveDocument,
) -> Option<std::path::PathBuf> {
    match path {
        Some(path) => Some(path.to_path_buf()),
        None => data.map(|data| {
            data.saves_directory()
                .join(openfnv_save::file_name(&document.header))
        }),
    }
}

/// Builds and writes one save file, refreshing or closing the menu on success.
fn write_save(
    menu: &mut StartMenu,
    host: &mut SessionHost,
    data: Option<&DataDirectory>,
    path: Option<&std::path::Path>,
    number: u32,
    mut catalog: Option<&mut SaveCatalog>,
    mut toasts: Option<&mut Toasts>,
) {
    let Ok(document) = crate::save::build_document(host, number) else {
        fail_save(menu, toasts.as_deref_mut());

        return;
    };
    let Some(target) = save_target(data, path, &document) else {
        fail_save(menu, toasts.as_deref_mut());

        return;
    };

    if crate::save::write_document(&target, &document).is_err() {
        fail_save(menu, toasts.as_deref_mut());

        return;
    }

    let message = crate::save::saved_toast(&target);

    if let (Some(data), Some(catalog)) = (data, catalog.as_deref_mut()) {
        catalog.record_saved(&data.saves_directory(), target, document.header.clone());
    }

    notify(toasts, &message);

    menu.refresh(data, catalog);
    menu.close();
}

/// Loads one save entry into the running session.
fn load_save(
    menu: &mut StartMenu,
    host: &mut SessionHost,
    index: usize,
    toasts: Option<&mut Toasts>,
) {
    let Some(entry) = menu.entries.get(index).cloned() else {
        return;
    };

    if entry.header.is_none() {
        menu.status = "Corrupt".to_string();
        notify(toasts, "Load failed.");

        return;
    }

    if crate::save::load_save(host, &entry.path).is_err() {
        menu.status = "Load failed.".to_string();
        notify(toasts, "Load failed.");

        return;
    }

    notify(toasts, &crate::save::loaded_toast(&entry.path));
    menu.close();
}
