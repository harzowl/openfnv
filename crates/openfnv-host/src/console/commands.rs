//! Retail-table-driven console parsing, dispatch and command execution.

mod handlers;
mod help;
mod parser;
mod save;
pub(crate) use openfnv_ui::console::types;

use openfnv_obscript::command_table;
use openfnv_render::RenderSettings;

use crate::{DataDirectory, SessionHost};
use handlers as command_handlers;
use parser::ParsedInput;

/// Outcome of one executed console line with its printed lines and status.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct CommandResult {
    /// Lines printed to the console output buffer.
    pub(crate) lines: Vec<String>,

    /// Whether the command completed without a failure message.
    pub(crate) success: bool,

    /// Optional toast queued by host-facing commands.
    pub(crate) toast: Option<String>,

    /// Whether the command mutated the live settings view.
    pub(crate) settings_changed: bool,

    /// Whether the command requested closing the console overlay.
    pub(crate) close_console: bool,
}

impl CommandResult {
    /// Builds a successful result carrying optional output lines.
    pub(crate) fn ok(lines: Vec<String>) -> Self {
        Self {
            lines,
            success: true,
            toast: None,
            settings_changed: false,
            close_console: false,
        }
    }

    /// Builds a silent successful result.
    pub(crate) fn done() -> Self {
        Self::ok(Vec::new())
    }

    /// Builds a failed result carrying failure output lines.
    pub(crate) fn failed(lines: Vec<String>) -> Self {
        Self {
            lines,
            success: false,
            toast: None,
            settings_changed: false,
            close_console: false,
        }
    }

    /// Marks that this command mutated the live settings view.
    pub(crate) fn with_settings_change(mut self) -> Self {
        self.settings_changed = true;

        self
    }

    /// Marks that this command requested closing the console overlay.
    pub(crate) fn with_close_console(mut self) -> Self {
        self.close_console = true;

        self
    }

    /// Builds a failed result with one error line.
    pub(crate) fn error(message: impl Into<String>) -> Self {
        Self::failed(vec![message.into()])
    }

    /// Attaches one top-right toast message to this result.
    pub(crate) fn with_toast(mut self, message: impl Into<String>) -> Self {
        self.toast = Some(message.into());

        self
    }
}

/// Runs one console line and returns printed output lines.
///
/// Retail compiles each line as a temporary script and resolves command names
/// case-insensitively, so only command tokens are matched case-insensitively;
/// save names, editor IDs and other arguments keep their original text.
#[cfg(test)]
pub(crate) fn execute_line(
    line: &str,
    host: &mut SessionHost,
    data: Option<&DataDirectory>,
) -> Vec<String> {
    execute_line_result(line, host, data, None).lines
}

/// Runs one console line and returns its printed lines and success status.
pub(crate) fn execute_line_result(
    line: &str,
    host: &mut SessionHost,
    data: Option<&DataDirectory>,
    settings: Option<&mut RenderSettings>,
) -> CommandResult {
    match parser::parse_input(line, host) {
        Ok(ParsedInput::Set { global, value }) => command_handlers::run_set(global, value, host),
        Ok(ParsedInput::Command { invocation }) => {
            command_handlers::execute(invocation, host, data, settings)
        }
        Err(error) if error.is_empty() => CommandResult::done(),
        Err(error) => CommandResult::error(error),
    }
}

/// Returns every registered console handler name for registry tests.
#[cfg(test)]
pub(crate) fn registered_handler_names() -> Vec<&'static str> {
    command_handlers::registered_names()
}

/// Returns whether a command token resolves in the retail command table.
pub(crate) fn command_is_known(token: &str) -> bool {
    let table = command_table();

    if token.eq_ignore_ascii_case("set") {
        return table.find_parser("Set").is_some();
    }

    let (_, name) = parser::split_reference_prefix(token);

    table.find(name).is_some()
}
