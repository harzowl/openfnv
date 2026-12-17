//! Start menu visibility, selection styling and save-list rendering.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use crate::InGameSettings;
use crate::menu::layout::{
    MenuButton, MenuPageRoot, MenuStatusText, SaveListKind, SaveListRoot, spawn_list_row,
};
use crate::menu::{
    ACTIVE_BACKGROUND, Action, BUTTON_BACKGROUND, MAX_SAVES, StartMenu, entry_place, entry_prefix,
};
use crate::ui::set_visibility;

/// Queries used to update the StartMenu view.
#[derive(SystemParam)]
pub(crate) struct MenuViews<'w, 's> {
    /// Page containers.
    roots: Query<
        'w,
        's,
        (
            &'static MenuPageRoot,
            &'static mut Node,
            &'static mut Visibility,
        ),
    >,

    /// Clickable rows.
    buttons: Query<'w, 's, (&'static MenuButton, &'static mut BackgroundColor)>,

    /// Status line text showing the active hint or error message.
    ///
    /// Updated from the current page and selection each frame.
    status: Query<'w, 's, &'static mut Text, With<MenuStatusText>>,

    /// Save and load list containers.
    lists: Query<'w, 's, (Entity, &'static SaveListRoot)>,
}

/// Shows the active page, styles the selection and rebuilds save lists.
pub(crate) fn update(
    menu: Res<StartMenu>,
    in_game: Option<Res<InGameSettings>>,
    mut commands: Commands,
    mut rendered_revision: Local<u64>,
    mut views: MenuViews<'_, '_>,
) {
    let pages = in_game
        .as_ref()
        .map_or(0, |settings| settings.pages().len());
    let actions = menu.actions(pages);
    let selected = if menu.is_open() {
        actions.get(menu.selected()).copied()
    } else {
        None
    };

    for (root, mut node, mut visibility) in &mut views.roots {
        let visible = menu.is_open() && root.page == menu.page();
        set_visibility(visible, &mut node, &mut visibility);
    }

    for (button, mut background) in &mut views.buttons {
        let color = if selected == Some(button.action) {
            ACTIVE_BACKGROUND
        } else {
            BUTTON_BACKGROUND
        };

        if background.0 != color {
            background.0 = color;
        }
    }

    if let Ok(mut status) = views.status.single_mut()
        && status.0 != menu.status
    {
        status.0 = menu.status.clone();
    }

    if *rendered_revision != menu.list_revision {
        *rendered_revision = menu.list_revision;

        for (entity, root) in &views.lists {
            commands.entity(entity).despawn_children();
            commands
                .entity(entity)
                .with_children(|parent| spawn_save_rows(parent, root.kind, &menu));
        }
    }
}

/// Builds the rows for one save list kind.
///
/// Save pages get the new-save row before entries; load pages list only the
/// stored entries.
fn spawn_save_rows(parent: &mut ChildSpawnerCommands<'_>, kind: SaveListKind, menu: &StartMenu) {
    match kind {
        SaveListKind::Save => spawn_save_page_rows(parent, menu),
        SaveListKind::Load => spawn_load_page_rows(parent, menu),
    }
}

/// Builds the new-save row followed by every save entry.
fn spawn_save_page_rows(parent: &mut ChildSpawnerCommands<'_>, menu: &StartMenu) {
    let count = menu.user_save_count();
    let label = format!("[NEW SAVE] {count}/{MAX_SAVES} saves used.");

    spawn_list_row(parent, &label, Action::NewSave, count < MAX_SAVES);
    spawn_entry_rows(parent, menu, |index| Action::OverwriteSave { index });
}

/// Builds the load page rows or the no-saves placeholder.
fn spawn_load_page_rows(parent: &mut ChildSpawnerCommands<'_>, menu: &StartMenu) {
    if menu.entries.is_empty() {
        parent.spawn(crate::ui::text("[NO SAVES FOUND]", 16.0));

        return;
    }

    spawn_entry_rows(parent, menu, |index| Action::LoadSave { index });
}

/// Builds one row per save entry with the supplied action constructor.
fn spawn_entry_rows(
    parent: &mut ChildSpawnerCommands<'_>,
    menu: &StartMenu,
    action: impl Fn(usize) -> Action,
) {
    for (index, entry) in menu.entries.iter().enumerate() {
        let label = format!("{}    {}", entry_prefix(entry), entry_place(entry));

        spawn_list_row(parent, &label, action(index), entry.header.is_some());
    }
}
