//! Start menu state, pages and shared menu styling.

pub(crate) mod display;
pub(crate) mod interact;
pub(crate) mod layout;
pub(crate) mod settings;
pub(crate) mod update;

use bevy::prelude::*;
use openfnv_save::{SaveEntry, list_saves};

use crate::DataDirectory;
use crate::console::ConsoleState;
use crate::save_catalog::SaveCatalog;

pub(crate) use display::control_color;
pub(crate) use openfnv_ui::menu::{entry_place, entry_prefix};

pub(crate) use openfnv_ui::menu::{Action, Page};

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

/// Bevy resource wrapping the start menu model owned by `openfnv-ui`.
#[derive(Resource, Debug, Default)]
pub struct StartMenu {
    /// Shared page, action, save-entry and pagination model.
    model: openfnv_ui::menu::StartMenu,
}

impl std::ops::Deref for StartMenu {
    type Target = openfnv_ui::menu::StartMenu;

    fn deref(&self) -> &Self::Target {
        &self.model
    }
}

impl std::ops::DerefMut for StartMenu {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.model
    }
}

impl StartMenu {
    /// Returns the maximum numbered saves the retail list counts.
    #[must_use]
    pub const fn max_saves() -> usize {
        openfnv_ui::menu::StartMenu::max_saves()
    }

    /// Returns whether the menu is open.
    #[must_use]
    pub fn is_open(&self) -> bool {
        self.model.is_open()
    }

    /// Opens the pause menu on its main page and refreshes the save list.
    pub(crate) fn open(&mut self, data: Option<&DataDirectory>, catalog: Option<&mut SaveCatalog>) {
        self.model.open();
        self.refresh(data, catalog);
    }

    /// Opens the launch title menu before any session exists.
    pub(crate) fn open_title(
        &mut self,
        data: Option<&DataDirectory>,
        catalog: Option<&mut SaveCatalog>,
    ) {
        self.model.open_title();
        self.refresh(data, catalog);
    }

    /// Opens the title menu once at startup when the host has no session.
    pub(crate) fn open_for_boot(
        &mut self,
        has_session: bool,
        data: Option<&DataDirectory>,
        catalog: Option<&mut SaveCatalog>,
    ) {
        if has_session || self.is_open() {
            return;
        }

        self.open_title(data, catalog);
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

    /// Changes page, resets selection and refreshes save lists when needed.
    pub(crate) fn set_page(
        &mut self,
        page: Page,
        data: Option<&DataDirectory>,
        catalog: Option<&mut SaveCatalog>,
    ) {
        self.model.open_page(page);

        if matches!(page, Page::Save | Page::Load) {
            self.refresh(data, catalog);
        }
    }

    /// Moves back one page; main page closes the menu.
    pub(crate) fn go_back(
        &mut self,
        data: Option<&DataDirectory>,
        catalog: Option<&mut SaveCatalog>,
    ) {
        let Some(previous) = self.previous_page_target() else {
            self.close();

            return;
        };

        self.set_page(previous, data, catalog);
    }

    /// Moves the active save or load list forward one page.
    pub(crate) fn next_page(
        &mut self,
        _data: Option<&DataDirectory>,
        _catalog: Option<&mut SaveCatalog>,
    ) {
        self.move_page(true);
    }

    /// Moves the active save or load list back one page.
    pub(crate) fn previous_page(
        &mut self,
        _data: Option<&DataDirectory>,
        _catalog: Option<&mut SaveCatalog>,
    ) {
        self.move_page(false);
    }
}
