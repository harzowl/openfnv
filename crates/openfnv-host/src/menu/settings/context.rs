//! Shared pause-menu and debug-panel context for settings controls.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use crate::debug::DebugUi;
use crate::menu::{Page, StartMenu};

/// Pause menu and F4 panel state that owns the shared settings controls.
#[derive(SystemParam)]
pub(crate) struct SettingsContext<'w> {
    /// Pause menu state.
    menu: Res<'w, StartMenu>,

    /// F4 debug panel state.
    debug: Option<Res<'w, DebugUi>>,
}

impl SettingsContext<'_> {
    /// Returns whether a settings page or the F4 panel accepts pointer input.
    pub(super) fn active(&self) -> bool {
        self.debug.as_deref().is_some_and(|ui| ui.panel_visible())
            || (self.menu.is_open() && matches!(self.menu.page(), Page::Section { .. }))
    }
}
