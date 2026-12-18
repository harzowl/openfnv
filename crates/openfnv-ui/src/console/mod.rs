//! Console input, history, scrollback and completion models.

pub mod completion;
mod completion_state;
mod history;
mod input;
pub mod output;
mod state;
mod text;
pub mod types;

pub use state::ConsoleState;

/// Number of command history entries kept (`iConsoleHistorySize` default).
const CONSOLE_HISTORY_SIZE: usize = 50;

/// Maximum editable input length from the retail console text buffer.
const MAX_INPUT_CHARS: usize = 2046;

/// Default height of the console panel as a fraction of the window.
const CONSOLE_DEFAULT_HEIGHT: f32 = 0.5;

/// Smallest console height fraction reachable by dragging its top edge.
const CONSOLE_MIN_HEIGHT: f32 = 0.15;

/// Largest console height fraction reachable by dragging its top edge.
const CONSOLE_MAX_HEIGHT: f32 = 0.9;
