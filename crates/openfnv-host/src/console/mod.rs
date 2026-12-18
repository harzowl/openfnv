//! Retail-style developer console host adapter and Bevy UI.

pub(crate) mod commands;
pub(crate) mod highlight;
mod ui;

use std::ops::{Deref, DerefMut};

use bevy::prelude::*;

pub use openfnv_ui::console::output::OutputScrollbar;
pub(crate) use openfnv_ui::console::{completion, output};
pub(crate) use ui::{ConsoleMetrics, interact, setup, update};

/// Bevy resource wrapping the console model owned by `openfnv-ui`.
#[derive(Resource, Debug, Default)]
pub struct ConsoleState {
    /// Shared input, history, scrollback and completion model.
    model: openfnv_ui::console::ConsoleState,
}

impl Deref for ConsoleState {
    type Target = openfnv_ui::console::ConsoleState;

    fn deref(&self) -> &Self::Target {
        &self.model
    }
}

impl DerefMut for ConsoleState {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.model
    }
}

impl ConsoleState {
    /// Returns whether the console is open.
    #[must_use]
    pub fn is_open(&self) -> bool {
        self.model.is_open()
    }
}
