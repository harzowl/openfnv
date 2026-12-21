//! Start menu key, mouse and action handling.

use bevy::app::AppExit;
use bevy::ecs::message::MessageWriter;
use bevy::ecs::query::QueryData;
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
use crate::{DataDirectory, InGameSettings, PendingWorld, SessionHost};

/// Opening interior cell loaded by New Game.
const DOC_MITCHELL_HOUSE: u32 = 0x0010_3df9;

/// Fallback exterior cell when starting a session for a title-menu load.
const GOODSPRINGS: u32 = 0x000d_aebb;

/// Pointer state queried for one menu row.
#[derive(QueryData)]
struct MenuButtonPointer {
    /// Cursor coordinates normalized within the row.
    cursor: &'static RelativeCursorPosition,

    /// Declared visibility checked before accepting a click.
    visibility: &'static InheritedVisibility,
}

/// Menu row hit target and enabled state queried together.
#[derive(QueryData)]
pub(crate) struct MenuButtonQuery {
    /// Action and enabled flag carried by the row.
    button: &'static MenuButton,

    /// Cursor and visibility state of the row.
    pointer: MenuButtonPointer,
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

    /// Deferred startup world consumed by New Game or a title-menu load.
    pending: Option<ResMut<'w, PendingWorld>>,

    /// Live settings providing the cell window radius for a new session.
    render_settings: Option<Res<'w, openfnv_render::RenderSettings>>,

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

    /// Deferred startup world for title-menu session starts.
    pending: Option<&'a mut PendingWorld>,

    /// Cell window radius used when starting a new session.
    radius: i32,
}

/// Handles Escape, navigation, clicks and the chosen menu action.
pub(crate) fn interact(
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    buttons: Query<MenuButtonQuery>,
    mut state: MenuState<'_>,
) {
    let console_open = state.console.as_deref().is_some_and(ConsoleState::is_open);
    let radius = state
        .render_settings
        .as_deref()
        .map_or(2, |settings| settings.cell_radius());

    if keys.just_pressed(KeyCode::Escape) && !console_open {
        handle_escape(
            &mut state.menu,
            state.data.as_deref(),
            state.catalog.as_deref_mut(),
        );

        return;
    }

    if !state.menu.is_open() {
        return;
    }

    let menu = &mut *state.menu;
    let host = &mut *state.host;
    let pages = state
        .in_game
        .as_ref()
        .map_or(0, |settings| settings.pages().len());
    let actions = menu.actions(pages);

    if let Some(action) = handle_menu_input(&keys, &mouse, &buttons, menu, &actions) {
        let save = SaveContext {
            data: state.data.as_deref(),
            catalog: state.catalog.as_deref_mut(),
            toasts: state.toasts.as_deref_mut(),
            pending: state.pending.as_deref_mut(),
            radius,
        };
        execute(action, menu, host, pages, &mut state.exit, save);
    }
}

/// Opens, backs out of or closes the menu for one Escape press.
fn handle_escape(
    menu: &mut StartMenu,
    data: Option<&DataDirectory>,
    catalog: Option<&mut SaveCatalog>,
) {
    if !menu.is_open() {
        menu.open(data, catalog);

        return;
    }

    if menu.is_title() && menu.page() == Page::Title {
        return;
    }

    menu.go_back(data, catalog);
}

/// Applies arrow keys, Enter and mouse clicks, returning the chosen action.
fn handle_menu_input(
    keys: &ButtonInput<KeyCode>,
    mouse: &ButtonInput<MouseButton>,
    buttons: &Query<MenuButtonQuery>,
    menu: &mut StartMenu,
    actions: &[Action],
) -> Option<Action> {
    if keys.just_pressed(KeyCode::ArrowDown) {
        menu.move_selection(1, actions.len());
    }

    if keys.just_pressed(KeyCode::ArrowUp) {
        menu.move_selection(-1, actions.len());
    }

    if keys.just_pressed(KeyCode::Enter) {
        return actions.get(menu.selected()).copied();
    }

    if mouse.just_pressed(MouseButton::Left)
        && let Some(action) = clicked_action(buttons)
        && actions.contains(&action)
    {
        menu.select_action(actions, action);

        return Some(action);
    }

    None
}

/// Returns the action of the topmost visible clicked row, if any.
fn clicked_action(buttons: &Query<MenuButtonQuery>) -> Option<Action> {
    buttons
        .iter()
        .find(|row| {
            row.pointer.cursor.cursor_over && row.button.enabled && row.pointer.visibility.get()
        })
        .map(|row| row.button.action)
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
        pending,
        radius,
    } = save;

    match action {
        Action::TitleNewGame => menu.set_page(Page::ConfirmNewGame, data, catalog),
        Action::ConfirmNewGame => {
            if start_new_game(menu, host, pending, radius, toasts) {
                menu.close();
            }
        }
        Action::CancelNewGame => menu.set_page(Page::Title, data, catalog),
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
        Action::LoadSave { index } => load_save(menu, host, pending, radius, index, toasts),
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
        menu.set_status("Save limit reached.");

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
        menu.set_status("Corrupt");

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
    menu.set_status("Save failed.");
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
        None => data.map(|data| data.saves_directory().join(document.header.file_name())),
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

/// Loads one save entry into a session, starting one first from the title menu.
fn load_save(
    menu: &mut StartMenu,
    host: &mut SessionHost,
    pending: Option<&mut PendingWorld>,
    radius: i32,
    index: usize,
    mut toasts: Option<&mut Toasts>,
) {
    let Some(entry) = menu.entries.get(index).cloned() else {
        return;
    };

    if entry.header.is_none() {
        menu.set_status("Corrupt");
        notify(toasts, "Load failed.");

        return;
    }

    if host.session.is_none()
        && !start_session_at(
            menu,
            host,
            pending,
            radius,
            openfnv_core::FormId::from_raw(GOODSPRINGS),
            toasts.as_deref_mut(),
        )
    {
        return;
    }

    if crate::save::load_save(host, &entry.path).is_err() {
        menu.set_status("Load failed.");
        notify(toasts, "Load failed.");

        return;
    }

    notify(toasts, &crate::save::loaded_toast(&entry.path));
    menu.close();
}

/// Creates the opening Doc Mitchell house session from the pending world.
fn start_new_game(
    menu: &mut StartMenu,
    host: &mut SessionHost,
    pending: Option<&mut PendingWorld>,
    radius: i32,
    toasts: Option<&mut Toasts>,
) -> bool {
    if !start_session_at(
        menu,
        host,
        pending,
        radius,
        openfnv_core::FormId::from_raw(DOC_MITCHELL_HOUSE),
        toasts,
    ) {
        return false;
    }

    if let Some(session) = host.session.as_mut() {
        session.hold_for_collision();

        if !session.start_opening() {
            tracing::warn!("opening quest VCG00 was not available");
        }
    }

    true
}

/// Replaces the host session from the deferred startup world.
fn start_session_at(
    menu: &mut StartMenu,
    host: &mut SessionHost,
    pending: Option<&mut PendingWorld>,
    radius: i32,
    cell: openfnv_core::FormId,
    toasts: Option<&mut Toasts>,
) -> bool {
    let Some(pending) = pending else {
        menu.set_status("World is not loaded.");
        notify(toasts, "New Game failed.");

        return false;
    };

    match pending.start_session(cell, radius) {
        Ok(session) => {
            host.session = Some(session);
            host.set_selected_reference(None);
            tracing::info!(cell = cell.raw(), "session started from menu");

            true
        }
        Err(error) => {
            tracing::warn!(cell = cell.raw(), %error, "session start failed");
            menu.set_status("New Game failed.");
            notify(toasts, "New Game failed.");

            false
        }
    }
}
