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

    /// Revision incremented whenever output lines change.
    lines_revision: u64,

    /// Revision incremented whenever editable input changes.
    input_revision: u64,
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
            self.clear_input();
        }
    }

    /// Closes the console.
    pub(crate) fn close(&mut self) {
        self.set_open(false);
    }

    /// Appends one output line and marks the output text dirty.
    pub(crate) fn push_line(&mut self, line: impl Into<String>) {
        self.lines.push(line.into());
        self.lines_revision = self.lines_revision.wrapping_add(1);
    }

    /// Appends bounded printable input and marks the input text dirty.
    pub(crate) fn push_input(&mut self, text: &str) {
        let mut count = self.input.chars().count();
        let mut changed = false;

        for character in text.chars() {
            if character.is_control() || count >= MAX_INPUT_CHARS {
                continue;
            }

            self.input.push(character);
            count += 1;
            changed = true;
        }

        if changed {
            self.input_revision = self.input_revision.wrapping_add(1);
        }
    }

    /// Removes the last input character and marks the input dirty when changed.
    pub(crate) fn pop_input(&mut self) {
        if self.input.pop().is_some() {
            self.input_revision = self.input_revision.wrapping_add(1);
        }
    }

    /// Clears the editable input and marks it dirty when it was not empty.
    pub(crate) fn clear_input(&mut self) {
        if !self.input.is_empty() {
            self.input.clear();
            self.input_revision = self.input_revision.wrapping_add(1);
        }
    }

    /// Returns the output text revision.
    #[must_use]
    pub(crate) const fn lines_revision(&self) -> u64 {
        self.lines_revision
    }

    /// Counts edits to the editable input line since the console started.
    ///
    /// The renderer compares this value with its last drawn input so an
    /// unchanged line is not reformatted on every frame.
    #[must_use]
    pub(crate) const fn input_revision(&self) -> u64 {
        self.input_revision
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
