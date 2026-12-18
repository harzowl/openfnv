//! Start menu visibility, selection styling and save-list rendering.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use crate::InGameSettings;
use bevy::ui::RelativeCursorPosition;

use crate::menu::layout::{
    MenuButton, MenuPageRoot, MenuRoot, MenuStatusText, SaveListKind, SaveListRoot, spawn_list_row,
};
use crate::menu::{
    ACTIVE_BACKGROUND, Action, BUTTON_BACKGROUND, HOVER_BACKGROUND, PANEL_BACKGROUND, StartMenu,
    entry_place, entry_prefix,
};
use crate::ui::set_visibility;

/// Query over the menu root and page containers.
type MenuRootQuery<'w, 's> = Query<
    'w,
    's,
    (
        Option<&'static MenuPageRoot>,
        &'static mut Node,
        &'static mut Visibility,
    ),
    Or<(With<MenuRoot>, With<MenuPageRoot>)>,
>;

/// Queries used to update the StartMenu view.
#[derive(SystemParam)]
pub(crate) struct MenuViews<'w, 's> {
    /// Menu and page containers.
    roots: MenuRootQuery<'w, 's>,

    /// Clickable rows.
    buttons: Query<
        'w,
        's,
        (
            &'static MenuButton,
            &'static RelativeCursorPosition,
            &'static InheritedVisibility,
            &'static mut BackgroundColor,
        ),
    >,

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
    let selected = if menu.is_open() {
        menu.actions(pages).get(menu.selected()).copied()
    } else {
        None
    };

    for (page, mut node, mut visibility) in &mut views.roots {
        let visible = menu.is_open() && page.is_none_or(|page| page.page == menu.page());
        set_visibility(visible, &mut node, &mut visibility);
    }

    for (button, cursor, visibility, mut background) in &mut views.buttons {
        let hovered = button.enabled && visibility.get() && cursor.cursor_over;
        let color = if !button.enabled {
            PANEL_BACKGROUND
        } else if selected == Some(button.action) {
            ACTIVE_BACKGROUND
        } else if hovered {
            HOVER_BACKGROUND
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

/// Builds the new-save row followed by the current page of save entries.
fn spawn_save_page_rows(parent: &mut ChildSpawnerCommands<'_>, menu: &StartMenu) {
    let count = menu.user_save_count();
    let max_saves = StartMenu::max_saves();
    let label = format!("[NEW SAVE] {count}/{max_saves} saves used.");

    spawn_list_row(parent, &label, Action::NewSave, count < max_saves);

    let page = menu.save_page_state();
    spawn_entry_rows(parent, menu, page.range(), |index| Action::OverwriteSave {
        index,
    });
    spawn_page_nav(parent, page);
}

/// Builds the load page rows or the no-saves placeholder.
fn spawn_load_page_rows(parent: &mut ChildSpawnerCommands<'_>, menu: &StartMenu) {
    if menu.entries.is_empty() {
        parent.spawn(crate::ui::text("[NO SAVES FOUND]", 16.0));

        return;
    }

    let page = menu.load_page_state();
    spawn_entry_rows(parent, menu, page.range(), |index| Action::LoadSave {
        index,
    });
    spawn_page_nav(parent, page);
}

/// Builds one row per save entry in the visible page range.
fn spawn_entry_rows(
    parent: &mut ChildSpawnerCommands<'_>,
    menu: &StartMenu,
    range: std::ops::Range<usize>,
    action: impl Fn(usize) -> Action,
) {
    for index in range {
        let Some(entry) = menu.entries.get(index) else {
            continue;
        };
        let label = format!("{}    {}", entry_prefix(entry), entry_place(entry));

        spawn_list_row(parent, &label, action(index), entry.header.is_some());
    }
}

/// Builds previous and next page rows when the list spans multiple pages.
fn spawn_page_nav(parent: &mut ChildSpawnerCommands<'_>, page: &openfnv_ui::PagedList) {
    if page.page() > 0 {
        spawn_list_row(parent, "[PREVIOUS PAGE]", Action::PreviousPage, true);
    }

    if page.page() + 1 < page.page_count() {
        spawn_list_row(parent, "[NEXT PAGE]", Action::NextPage, true);
    }
}
