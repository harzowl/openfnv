//! Start menu state, pages and shared menu styling.

pub(crate) mod display;
pub(crate) mod interact;
pub(crate) mod layout;
pub(crate) mod settings;
pub(crate) mod update;

use std::path::PathBuf;

use bevy::prelude::*;
use openfnv_save::{SaveEntry, list_saves};
use openfnv_ui::PagedList;

use crate::DataDirectory;
use crate::console::ConsoleState;
use crate::save_catalog::SaveCatalog;

pub(crate) use display::{control_color, entry_place, entry_prefix, is_quick_or_auto};

/// Maximum numbered saves the retail save list counts.
pub(crate) const MAX_SAVES: usize = 1000;

/// Maximum save-list rows spawned or navigated on one page.
pub(crate) const SAVE_ROWS_PER_PAGE: usize = 8;

/// Returns whether the menu or console currently owns input.
pub(crate) fn is_modal_open(menu: Option<&StartMenu>, console: Option<&ConsoleState>) -> bool {
    menu.is_some_and(StartMenu::is_open) || console.is_some_and(ConsoleState::is_open)
}

/// Background colour of the centred menu panel.
pub(crate) const PANEL_BACKGROUND: Color = Color::srgba(0.03, 0.03, 0.03, 0.86);

/// Background colour of an inactive menu button.
pub(crate) const BUTTON_BACKGROUND: Color = Color::srgba(0.18, 0.18, 0.18, 0.92);

/// Background colour of the selected or active control.
pub(crate) const ACTIVE_BACKGROUND: Color = Color::srgb(0.6, 0.45, 0.15);

/// Background colour of a hovered enabled control.
pub(crate) const HOVER_BACKGROUND: Color = Color::srgb(0.36, 0.3, 0.16);

/// Accent colour of the retail HUD's default amber system colour.
pub(crate) const HUD_ACCENT: Color = Color::srgb(1.0, 182.0 / 255.0, 66.0 / 255.0);

/// A start menu page.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Page {
    /// Pause menu's main options.
    Main,

    /// Save list with the new-save row.
    Save,

    /// Load list, newest first.
    Load,

    /// Settings category list.
    Settings,

    /// One settings page by its `InGameSettings` index.
    Section {
        /// Index into the generated linked page list.
        index: usize,
    },

    /// Help text and controls.
    Help,

    /// Quit confirmation.
    Quit,
}

/// One selectable action on the current menu page.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// Resume gameplay.
    Continue,

    /// Open the save list.
    SavePage,

    /// Open the load list.
    LoadPage,

    /// Open the settings category list.
    SettingsPage,

    /// Open the help page.
    HelpPage,

    /// Open the quit confirmation.
    QuitPage,

    /// Return to the previous page or close the pause menu.
    Back,

    /// Move to the previous page of the active save or load list.
    PreviousPage,

    /// Move to the next page of the active save or load list.
    NextPage,

    /// Open one settings page.
    OpenSettings {
        /// Index into the generated linked page list.
        index: usize,
    },

    /// Write a new numbered save.
    NewSave,

    /// Overwrite an existing save entry.
    OverwriteSave {
        /// Index into the current save list.
        index: usize,
    },

    /// Load the selected save entry.
    ///
    /// The index refers to the current `StartMenu::entries` list.
    LoadSave {
        /// Index into the current save list.
        index: usize,
    },

    /// Exit the game process.
    ExitGame,
}

/// Start menu state and the loaded save list.
#[derive(Resource, Debug)]
pub struct StartMenu {
    /// Whether the menu currently owns input and pauses the session.
    open: bool,

    /// Page currently displayed by the start menu.
    ///
    /// Navigation changes this value while the menu owns input.
    page: Page,

    /// Selected action on the current page.
    selected: usize,

    /// Save entries from the last directory scan.
    pub(crate) entries: Vec<SaveEntry>,

    /// Status line shown below the active page.
    pub(crate) status: String,

    /// Incremented when the rendered save lists must be rebuilt.
    pub(crate) list_revision: u64,

    /// Pagination cursor for the save page.
    save_page: PagedList,

    /// Pagination cursor for the load page.
    load_page: PagedList,

    /// Save directory represented by the current entries and pending scan.
    scan_directory: Option<PathBuf>,
}

impl Default for StartMenu {
    fn default() -> Self {
        Self {
            open: false,
            page: Page::Main,
            selected: 0,
            entries: Vec::new(),
            status: String::new(),
            list_revision: 1,
            save_page: PagedList::new(SAVE_ROWS_PER_PAGE),
            load_page: PagedList::new(SAVE_ROWS_PER_PAGE),
            scan_directory: None,
        }
    }
}

impl StartMenu {
    /// Returns whether the menu is open.
    #[must_use]
    pub fn is_open(&self) -> bool {
        self.open
    }

    /// Returns the active page.
    #[must_use]
    pub fn page(&self) -> Page {
        self.page
    }

    /// Returns the selected action index.
    #[must_use]
    pub fn selected(&self) -> usize {
        self.selected
    }

    /// Opens the pause menu on its main page.
    pub(crate) fn open(&mut self, data: Option<&DataDirectory>, catalog: Option<&mut SaveCatalog>) {
        self.open = true;
        self.page = Page::Main;
        self.selected = 0;
        self.status.clear();
        self.refresh(data, catalog);
    }

    /// Closes the menu and returns to gameplay.
    pub(crate) fn close(&mut self) {
        self.open = false;
    }

    /// Refreshes cached save entries and queues a background directory scan.
    pub(crate) fn refresh(
        &mut self,
        data: Option<&DataDirectory>,
        catalog: Option<&mut SaveCatalog>,
    ) {
        let entries = match data {
            Some(data) => {
                let directory = data.saves_directory();
                self.scan_directory = Some(directory.clone());

                if let Some(catalog) = catalog {
                    let cached = catalog
                        .cached_entries(&directory)
                        .map(<[SaveEntry]>::to_vec)
                        .unwrap_or_default();
                    catalog.request(&directory);

                    cached
                } else {
                    match list_saves(&directory) {
                        Ok(entries) => entries,
                        Err(error) => {
                            tracing::warn!(%error, "could not list saves");

                            Vec::new()
                        }
                    }
                }
            }
            None => {
                self.scan_directory = None;

                Vec::new()
            }
        };

        self.set_entries(entries);
        self.list_revision = self.list_revision.wrapping_add(1);
    }

    /// Replaces the cached save entries and clamps both list pages.
    fn set_entries(&mut self, entries: Vec<SaveEntry>) {
        self.entries = entries;
        self.save_page.set_total(self.entries.len());
        self.load_page.set_total(self.entries.len());
    }

    /// Applies a completed background scan when it matches the active directory.
    pub(crate) fn apply_save_entries(&mut self, directory: PathBuf, entries: Vec<SaveEntry>) {
        if self.scan_directory.as_ref() != Some(&directory) || self.entries == entries {
            return;
        }

        self.set_entries(entries);
        self.selected = 0;
        self.list_revision = self.list_revision.wrapping_add(1);
    }

    /// Changes page, resets selection and refreshes save lists when needed.
    pub(crate) fn set_page(
        &mut self,
        page: Page,
        data: Option<&DataDirectory>,
        catalog: Option<&mut SaveCatalog>,
    ) {
        self.page = page;
        self.selected = usize::from(page == Page::Quit);
        self.status.clear();

        if matches!(page, Page::Save | Page::Load) {
            self.refresh(data, catalog);
        }

        self.list_revision = self.list_revision.wrapping_add(1);
    }

    /// Moves back one page; main page closes the menu.
    pub(crate) fn go_back(
        &mut self,
        data: Option<&DataDirectory>,
        catalog: Option<&mut SaveCatalog>,
    ) {
        let previous = match self.page {
            Page::Section { .. } => Page::Settings,
            Page::Main => {
                self.close();

                return;
            }
            Page::Save | Page::Load | Page::Settings | Page::Help | Page::Quit => Page::Main,
        };
        self.set_page(previous, data, catalog);
    }

    /// Returns the save-list pagination cursor.
    #[must_use]
    pub(crate) fn save_page_state(&self) -> &PagedList {
        &self.save_page
    }

    /// Returns the load-list pagination cursor.
    #[must_use]
    pub(crate) fn load_page_state(&self) -> &PagedList {
        &self.load_page
    }

    /// Moves the active save or load list forward one page.
    pub(crate) fn next_page(
        &mut self,
        data: Option<&DataDirectory>,
        catalog: Option<&mut SaveCatalog>,
    ) {
        self.move_page(true, data, catalog);
    }

    /// Moves the active save or load list back one page.
    pub(crate) fn previous_page(
        &mut self,
        data: Option<&DataDirectory>,
        catalog: Option<&mut SaveCatalog>,
    ) {
        self.move_page(false, data, catalog);
    }

    /// Moves the active list cursor in one direction and clears selection.
    fn move_page(
        &mut self,
        forward: bool,
        _data: Option<&DataDirectory>,
        _catalog: Option<&mut SaveCatalog>,
    ) {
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
            self.selected = 0;
            self.list_revision = self.list_revision.wrapping_add(1);
        }
    }

    /// Moves the selection by one step around a list of actions.
    pub(crate) fn move_selection(&mut self, delta: isize, len: usize) {
        if len == 0 {
            self.selected = 0;

            return;
        }

        let current = self.selected.min(len - 1) as isize;
        self.selected = (current + delta).rem_euclid(len as isize) as usize;
    }

    /// Selects a visible button's action when it is part of the current page.
    pub(crate) fn select_action(&mut self, actions: &[Action], action: Action) {
        if let Some(index) = actions.iter().position(|entry| *entry == action) {
            self.selected = index;
        }
    }

    /// Returns the actions available on the current page.
    #[must_use]
    pub(crate) fn actions(&self, settings_pages: usize) -> Vec<Action> {
        match self.page {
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
    pub(crate) fn user_save_count(&self) -> usize {
        self.entries
            .iter()
            .filter(|entry| entry.header.is_some() && !is_quick_or_auto(entry))
            .count()
    }

    /// Returns the next numbered save slot.
    #[must_use]
    pub(crate) fn next_save_number(&self) -> u32 {
        openfnv_save::next_save_number(&self.entries)
    }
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
