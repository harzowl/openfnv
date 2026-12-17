//! Retail-style developer console state with a modern terminal editing model.

pub(crate) mod commands;
mod completion;
mod completion_state;
pub(crate) mod highlight;
mod history;
mod input;
pub(crate) mod output;
mod state;
pub(crate) mod text;
mod ui;

/// Number of command history entries kept (`iConsoleHistorySize` default).
const CONSOLE_HISTORY_SIZE: usize = 50;

/// Maximum editable input length from the retail console text buffer.
pub(crate) const MAX_INPUT_CHARS: usize = 2046;

/// Default height of the console panel as a fraction of the window.
pub(crate) const CONSOLE_DEFAULT_HEIGHT: f32 = 0.5;

/// Smallest console height fraction reachable by dragging its top edge.
pub(crate) const CONSOLE_MIN_HEIGHT: f32 = 0.15;

/// Largest console height fraction reachable by dragging its top edge.
pub(crate) const CONSOLE_MAX_HEIGHT: f32 = 0.9;

pub(crate) use output::OutputScrollbar;
pub use state::ConsoleState;
pub(crate) use ui::{ConsoleMetrics, interact, setup, update};
