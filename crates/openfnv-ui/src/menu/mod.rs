//! Start menu page, action and pagination model.

use std::path::PathBuf;

use openfnv_save::SaveEntry;

use crate::PagedList;

mod model;

pub use model::{Action, MenuMode, Page};

/// Maximum numbered saves the retail save list counts.
const MAX_SAVES: usize = 1000;

/// Maximum save-list rows spawned or navigated on one page.
const SAVE_ROWS_PER_PAGE: usize = 8;

/// Open state, selection, status line and list revision of the start menu.
#[derive(Debug)]
struct MenuInteraction {
    /// Whether the menu currently owns input and pauses the session.
    open: bool,

    /// Selected action on the current page.
    selected: usize,

    /// Status line shown below the active page.
    status: String,

    /// Incremented when the rendered save lists must be rebuilt.
    list_revision: u64,
}

impl MenuInteraction {
    /// Builds a closed menu with revision one and no selected action.
    fn new() -> Self {
        Self {
            open: false,
            selected: 0,
            status: String::new(),
            list_revision: 1,
        }
    }

    /// Returns whether the menu is open.
    const fn is_open(&self) -> bool {
        self.open
    }

    /// Sets whether the menu is open.
    fn set_open(&mut self, open: bool) {
        self.open = open;
    }

    /// Returns the selected action index.
    const fn selected(&self) -> usize {
        self.selected
    }

    /// Selects one action index.
    fn select(&mut self, selected: usize) {
        self.selected = selected;
    }

    /// Returns the status line shown below the active page.
    fn status(&self) -> &str {
        &self.status
    }

    /// Replaces the status line shown below the active page.
    fn set_status(&mut self, status: String) {
        self.status = status;
    }

    /// Clears the status line shown below the active page.
    fn clear_status(&mut self) {
        self.status.clear();
    }

    /// Returns the revision used to rebuild rendered save lists.
    const fn list_revision(&self) -> u64 {
        self.list_revision
    }

    /// Records a rendered save-list rebuild.
    fn bump_list_revision(&mut self) {
        self.list_revision = self.list_revision.wrapping_add(1);
    }
}

/// Start menu page, selection, save entries and pagination state.
#[derive(Debug)]
pub struct StartMenu {
    /// Menu open state, selection, status line and list revision.
    interaction: MenuInteraction,

    /// Page currently displayed by the start menu.
    pub page: Page,

    /// Whether this menu is the title menu or the pause menu.
    pub mode: MenuMode,

    /// Save entries from the last directory scan.
    pub entries: Vec<SaveEntry>,

    /// Pagination cursor for the save page.
    pub save_page: PagedList,

    /// Pagination cursor for the load page.
    pub load_page: PagedList,

    /// Save directory represented by the current entries and pending scan.
    pub scan_directory: Option<PathBuf>,
}

impl Default for StartMenu {
    fn default() -> Self {
        Self {
            interaction: MenuInteraction::new(),
            page: Page::Main,
            mode: MenuMode::Pause,
            entries: Vec::new(),
            save_page: PagedList::new(SAVE_ROWS_PER_PAGE),
            load_page: PagedList::new(SAVE_ROWS_PER_PAGE),
            scan_directory: None,
        }
    }
}

impl StartMenu {
    /// Returns the maximum numbered saves the retail list counts.
    #[must_use]
    pub const fn max_saves() -> usize {
        MAX_SAVES
    }

    /// Returns the number of save-list rows shown on one page.
    #[must_use]
    pub const fn rows_per_page() -> usize {
        SAVE_ROWS_PER_PAGE
    }

    /// Returns whether the menu is open.
    #[must_use]
    pub fn is_open(&self) -> bool {
        self.interaction.is_open()
    }

    /// Returns the active page.
    #[must_use]
    pub fn page(&self) -> Page {
        self.page
    }

    /// Returns the selected action index.
    #[must_use]
    pub fn selected(&self) -> usize {
        self.interaction.selected()
    }

    /// Returns the status line shown below the active page.
    #[must_use]
    pub fn status(&self) -> &str {
        self.interaction.status()
    }

    /// Replaces the status line shown below the active page.
    pub fn set_status(&mut self, status: impl Into<String>) {
        self.interaction.set_status(status.into());
    }

    /// Returns the revision used to rebuild rendered save lists.
    #[must_use]
    pub const fn list_revision(&self) -> u64 {
        self.interaction.list_revision()
    }

    /// Records a rendered save-list rebuild.
    pub fn bump_list_revision(&mut self) {
        self.interaction.bump_list_revision();
    }

    /// Opens the pause menu on its main page.
    pub fn open(&mut self) {
        self.interaction.set_open(true);
        self.mode = MenuMode::Pause;
        self.page = Page::Main;
        self.interaction.select(0);
        self.interaction.clear_status();
    }

    /// Opens the launch title menu on its main page.
    pub fn open_title(&mut self) {
        self.interaction.set_open(true);
        self.mode = MenuMode::Title;
        self.page = Page::Title;
        self.interaction.select(0);
        self.interaction.clear_status();
        self.interaction.bump_list_revision();
    }

    /// Returns whether the title menu is active rather than the pause menu.
    #[must_use]
    pub const fn is_title(&self) -> bool {
        matches!(self.mode, MenuMode::Title)
    }

    /// Returns the active menu mode.
    #[must_use]
    pub const fn mode(&self) -> MenuMode {
        self.mode
    }

    /// Closes the menu and returns to gameplay.
    pub fn close(&mut self) {
        self.interaction.set_open(false);
    }

    /// Replaces the cached save entries and clamps both list pages.
    pub fn set_entries(&mut self, entries: Vec<SaveEntry>) {
        self.entries = entries;
        self.save_page.set_total(self.entries.len());
        self.load_page.set_total(self.entries.len());
    }

    /// Applies a completed background scan when it matches the active directory.
    pub fn apply_save_entries(&mut self, directory: PathBuf, entries: Vec<SaveEntry>) {
        if self.scan_directory.as_ref() != Some(&directory) || self.entries == entries {
            return;
        }

        self.set_entries(entries);
        self.interaction.select(0);
        self.interaction.bump_list_revision();
    }

    /// Changes page, resets selection and bumps the list revision.
    pub fn open_page(&mut self, page: Page) {
        self.page = page;
        self.interaction.select(usize::from(matches!(
            page,
            Page::Quit | Page::ConfirmNewGame
        )));
        self.interaction.clear_status();
        self.interaction.bump_list_revision();
    }

    /// Returns the previous page for Back, or `None` when the main page closes.
    #[must_use]
    pub fn previous_page_target(&self) -> Option<Page> {
        let root = if self.is_title() {
            Page::Title
        } else {
            Page::Main
        };

        match self.page {
            Page::Section { .. } => Some(Page::Settings),
            Page::ConfirmNewGame => Some(Page::Title),
            Page::Title | Page::Main => None,
            Page::Save | Page::Load | Page::Settings | Page::Help | Page::Quit => Some(root),
        }
    }

    /// Returns the save-list pagination cursor.
    #[must_use]
    pub fn save_page_state(&self) -> &PagedList {
        &self.save_page
    }

    /// Returns the load-list pagination cursor.
    #[must_use]
    pub fn load_page_state(&self) -> &PagedList {
        &self.load_page
    }

    /// Moves the active save or load list in one direction and clears selection.
    pub fn move_page(&mut self, forward: bool) -> bool {
        let moved = match self.page {
            Page::Save => {
                if forward {
                    self.save_page.next_page()
                } else {
                    self.save_page.previous_page()
                }
            }
            Page::Load => {
                if forward {
                    self.load_page.next_page()
                } else {
                    self.load_page.previous_page()
                }
            }
            _ => false,
        };

        if moved {
            self.interaction.select(0);
            self.interaction.bump_list_revision();
        }

        moved
    }

    /// Moves the selection by one step around a list of actions.
    pub fn move_selection(&mut self, delta: isize, len: usize) {
        if len == 0 {
            self.interaction.select(0);

            return;
        }

        let current = self.interaction.selected().min(len - 1) as isize;
        self.interaction
            .select((current + delta).rem_euclid(len as isize) as usize);
    }

    /// Selects a visible button's action when it is part of the current page.
    pub fn select_action(&mut self, actions: &[Action], action: Action) {
        if let Some(index) = actions.iter().position(|entry| *entry == action) {
            self.interaction.select(index);
        }
    }

    /// Returns the actions available on the current page.
    #[must_use]
    pub fn actions(&self, settings_pages: usize) -> Vec<Action> {
        match self.page {
            Page::Title => vec![
                Action::TitleNewGame,
                Action::LoadPage,
                Action::SettingsPage,
                Action::HelpPage,
                Action::QuitPage,
            ],
            Page::ConfirmNewGame => vec![Action::ConfirmNewGame, Action::CancelNewGame],
            Page::Main => vec![
                Action::Continue,
                Action::SavePage,
                Action::LoadPage,
                Action::SettingsPage,
                Action::HelpPage,
                Action::QuitPage,
            ],
            Page::Save => {
                let mut actions = vec![Action::NewSave];
                actions.extend(
                    self.save_page
                        .range()
                        .map(|index| Action::OverwriteSave { index }),
                );
                append_page_actions(&mut actions, &self.save_page);
                actions.push(Action::Back);

                actions
            }
            Page::Load => {
                let mut actions = self
                    .load_page
                    .range()
                    .map(|index| Action::LoadSave { index })
                    .collect::<Vec<_>>();
                append_page_actions(&mut actions, &self.load_page);
                actions.push(Action::Back);

                actions
            }
            Page::Settings => {
                let mut actions = (0..settings_pages)
                    .map(|index| Action::OpenSettings { index })
                    .collect::<Vec<_>>();
                actions.push(Action::Back);

                actions
            }
            Page::Section { .. } | Page::Help => vec![Action::Back],
            Page::Quit => vec![Action::ExitGame, Action::Back],
        }
    }

    /// Returns the number of numbered saves shown in the save list.
    #[must_use]
    pub fn user_save_count(&self) -> usize {
        self.entries
            .iter()
            .filter(|entry| entry.header.is_some() && !is_quick_or_auto(entry))
            .count()
    }

    /// Returns the next numbered save slot.
    #[must_use]
    pub fn next_save_number(&self) -> u32 {
        openfnv_save::next_save_number(&self.entries)
    }
}

/// Save-list display helpers attached to loaded save entries.
pub trait SaveEntryExt {
    /// Returns the save entry's list prefix: `#0001`, `QUICK` or `AUTO`.
    #[must_use]
    fn entry_prefix(&self) -> String;

    /// Returns the save entry's location or `Corrupt` for an unreadable header.
    #[must_use]
    fn entry_place(&self) -> String;
}

impl SaveEntryExt for SaveEntry {
    fn entry_prefix(&self) -> String {
        if let Some(header) = &self.header {
            return format!("#{:04}", header.save_number);
        }

        if is_quick_or_auto(self) {
            return "QUICK".to_string();
        }

        "---".to_string()
    }

    fn entry_place(&self) -> String {
        self.header
            .as_ref()
            .map_or_else(|| "Corrupt".to_string(), |header| header.location.clone())
    }
}

/// Returns whether a save entry is a quicksave or autosave by its path.
fn is_quick_or_auto(entry: &SaveEntry) -> bool {
    let Some(name) = entry.path.file_name().and_then(|name| name.to_str()) else {
        return false;
    };
    let lower = name.to_ascii_lowercase();

    lower.starts_with("quicksave") || lower.starts_with("autosave")
}

/// Appends page navigation actions in the same order the list view spawns them.
fn append_page_actions(actions: &mut Vec<Action>, page: &PagedList) {
    if page.page() > 0 {
        actions.push(Action::PreviousPage);
    }

    if page.page() + 1 < page.page_count() {
        actions.push(Action::NextPage);
    }
}
