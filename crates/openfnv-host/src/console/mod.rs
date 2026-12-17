//! Retail-style developer console state.

pub(crate) mod commands;
mod ui;

use bevy::prelude::*;

/// Number of command history entries kept (`iConsoleHistorySize` default).
const CONSOLE_HISTORY_SIZE: usize = 50;

/// Number of output lines shown at once (`iConsoleVisibleLines` default).
pub(crate) const CONSOLE_VISIBLE_LINES: usize = 15;

/// Maximum editable input length from the retail console text buffer.
pub(crate) const MAX_INPUT_CHARS: usize = 2046;

/// Open console input, output lines and command history.
#[derive(Resource, Debug, Default)]
pub struct ConsoleState {
    /// Whether the console overlay accepts input.
    open: bool,

    /// Current command line being edited.
    input: String,

    /// Output and echoed command lines.
    lines: Vec<String>,

    /// Recent submitted commands.
    history: Vec<String>,
}

impl ConsoleState {
    /// Returns whether the console is open.
    #[must_use]
    pub fn is_open(&self) -> bool {
        self.open
    }

    /// Opens or closes the console overlay.
    pub(crate) fn set_open(&mut self, open: bool) {
        self.open = open;

        if !open {
            self.input.clear();
        }
    }

    /// Closes the console.
    pub(crate) fn close(&mut self) {
        self.set_open(false);
    }

    /// Appends one output line.
    pub(crate) fn push_line(&mut self, line: impl Into<String>) {
        self.lines.push(line.into());
    }

    /// Records a submitted command in the bounded history.
    pub(crate) fn record_history(&mut self, line: String) {
        if self.history.len() == CONSOLE_HISTORY_SIZE {
            self.history.remove(0);
        }

        self.history.push(line);
    }

    /// Returns the editable input line for tests.
    #[cfg(test)]
    #[must_use]
    pub(crate) fn input(&self) -> &str {
        &self.input
    }

    /// Returns the output lines for tests.
    #[cfg(test)]
    #[must_use]
    pub(crate) fn lines(&self) -> &[String] {
        &self.lines
    }
}

pub(crate) use ui::{interact, setup, update};
