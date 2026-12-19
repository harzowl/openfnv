//! Retail-table-driven console parsing, dispatch and command execution.

mod definitions;
mod handlers;
mod help;
mod host;
mod parser;
mod save;
pub(crate) use openfnv_ui::console::types;

use openfnv_obscript::command_table;
use openfnv_render::RenderSettings;

use crate::{DataDirectory, SessionHost};
use handlers as command_handlers;
use parser::ParsedInput;

pub(crate) use openfnv_obscript::ConsoleOutcome as CommandResult;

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

/// Returns whether a command token resolves in the retail command table.
pub(crate) fn command_is_known(token: &str) -> bool {
    let table = command_table();

    if token.eq_ignore_ascii_case("set") {
        return table.find_parser("Set").is_some();
    }

    let (_, name) = parser::split_reference_prefix(token);

    table.find(name).is_some()
}
