//! Start menu visibility, selection styling and save-list rendering.

use bevy::ecs::query::{QueryData, QueryFilter};
use bevy::ecs::system::SystemParam;
use bevy::prelude::Node as UiNode;
use bevy::prelude::*;

use crate::InGameSettings;
use bevy::ui::RelativeCursorPosition;

use crate::menu::layout::{
    MenuButton, MenuPageRoot, MenuRoot, MenuStatusText, SaveListKind, SaveListRoot, spawn_list_row,
};
use crate::menu::{
    ACTIVE_BACKGROUND, Action, BUTTON_BACKGROUND, HOVER_BACKGROUND, PANEL_BACKGROUND, SaveEntryExt,
    StartMenu,
};
use crate::ui::{NodeVisibilityQuery, set_visibility};

/// Mutable layout and visibility pair queried for one menu page.
#[derive(QueryData)]
#[query_data(mutable)]
struct MenuPageLayout {
    /// Layout node whose display property follows page visibility.
    node: &'static mut UiNode,

    /// Bevy visibility paired with the page layout node.
    visibility: &'static mut Visibility,
}

/// Menu page container paired with its layout node and visibility.
#[derive(QueryData)]
#[query_data(mutable)]
struct MenuPageQuery {
    /// Page shown by this container.
    page: &'static MenuPageRoot,

    /// Layout node and visibility for the page.
    layout: MenuPageLayout,
}

/// Pointer state and background queried for one clickable menu row.
#[derive(QueryData)]
#[query_data(mutable)]
struct MenuButtonPointer {
    /// Cursor coordinates normalized within the row.
    cursor: &'static RelativeCursorPosition,

    /// Declared visibility checked before applying hover styling.
    visibility: &'static InheritedVisibility,

    /// Background colour updated for selection and hover state.
    background: &'static mut BackgroundColor,
}

/// Clickable menu row paired with its pointer state and background.
#[derive(QueryData)]
#[query_data(mutable)]
struct MenuButtonView {
    /// Action and enabled flag carried by the row.
    button: &'static MenuButton,

    /// Pointer state and background of the row.
    pointer: MenuButtonPointer,
}

/// Entity queried for one save-list container.
#[derive(QueryData)]
struct SaveListEntity {
    /// Entity whose children are respawned when the save list changes.
    entity: Entity,
}

/// Save-list container entity paired with the list kind it renders.
#[derive(QueryData)]
struct SaveListQuery {
    /// Entity owning the rendered save rows.
    target: SaveListEntity,

    /// Save or load list kind rendered under the entity.
    root: &'static SaveListRoot,
}

/// Filter selecting the menu overlay root outside page containers.
#[derive(QueryFilter)]
struct MenuRootFilter {
    /// Restricts updates to the overlay root entity.
    root: With<MenuRoot>,

    /// Keeps root layout access disjoint from page containers.
    no_page: Without<MenuPageRoot>,
}

/// Filter selecting menu page containers outside the overlay root.
#[derive(QueryFilter)]
struct MenuPageFilter {
    /// Restricts updates to page container entities.
    page: With<MenuPageRoot>,

    /// Keeps page layout access disjoint from the overlay root.
    no_root: Without<MenuRoot>,
}

/// Queries used to update the StartMenu view.
#[derive(SystemParam)]
pub(crate) struct MenuViews<'w, 's> {
    /// Menu root containers.
    roots: Query<'w, 's, NodeVisibilityQuery, MenuRootFilter>,

    /// Menu page containers.
    pages: Query<'w, 's, MenuPageQuery, MenuPageFilter>,

    /// Clickable rows.
    buttons: Query<'w, 's, MenuButtonView>,

    /// Status line text showing the active hint or error message.
    ///
    /// Updated from the current page and selection each frame.
    status: Query<'w, 's, &'static mut Text, With<MenuStatusText>>,

    /// Save and load list containers.
    lists: Query<'w, 's, SaveListQuery>,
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

    for mut root in &mut views.roots {
        set_visibility(menu.is_open(), &mut root.node, &mut root.visibility);
    }

    for mut page in &mut views.pages {
        let visible = menu.is_open() && page.page.page == menu.page();
        set_visibility(visible, &mut page.layout.node, &mut page.layout.visibility);
    }

    update_buttons(&mut views.buttons, selected);
    update_status(&mut views.status, &menu);
    rebuild_lists(&mut commands, &mut rendered_revision, &views.lists, &menu);
}

/// Applies selection and hover colours to menu buttons.
fn update_buttons(buttons: &mut Query<MenuButtonView>, selected: Option<Action>) {
    for mut row in buttons.iter_mut() {
        let hovered =
            row.button.enabled && row.pointer.visibility.get() && row.pointer.cursor.cursor_over;
        let color = if !row.button.enabled {
            PANEL_BACKGROUND
        } else if selected == Some(row.button.action) {
            ACTIVE_BACKGROUND
        } else if hovered {
            HOVER_BACKGROUND
        } else {
            BUTTON_BACKGROUND
        };

        if row.pointer.background.0 != color {
            row.pointer.background.0 = color;
        }
    }
}

/// Copies the current menu status line into its text node when changed.
fn update_status(status: &mut Query<&mut Text, With<MenuStatusText>>, menu: &StartMenu) {
    if let Ok(mut status) = status.single_mut()
        && status.0 != menu.status()
    {
        status.0 = menu.status().to_string();
    }
}

/// Rebuilds save list rows when the menu list revision changes.
fn rebuild_lists(
    commands: &mut Commands,
    rendered_revision: &mut Local<u64>,
    lists: &Query<SaveListQuery>,
    menu: &StartMenu,
) {
    if **rendered_revision == menu.list_revision() {
        return;
    }

    **rendered_revision = menu.list_revision();

    for list in lists {
        commands.entity(list.target.entity).despawn_children();
        commands
            .entity(list.target.entity)
            .with_children(|parent| spawn_save_rows(parent, list.root.kind, menu));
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
        parent.spawn(crate::ui::UiText::body("[NO SAVES FOUND]"));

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
        let label = format!("{}    {}", entry.entry_prefix(), entry.entry_place());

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
