//! Retail-table-driven console parsing, dispatch and command execution.

mod handlers;
mod help;
mod host;
mod parser;
mod save;
pub(crate) use openfnv_ui::console::types;

use openfnv_obscript::CommandTable;
use openfnv_render::RenderSettings;

use crate::{DataDirectory, SessionHost};
use handlers as command_handlers;
use parser::{ParsedInput, ReferencePrefix};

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
    match ParsedInput::parse(line, host) {
        Ok(ParsedInput::Set { global, assigned }) => {
            command_handlers::run_set(global, *assigned, host)
        }
        Ok(ParsedInput::Command { invocation }) => invocation.execute(host, data, settings),
        Err(error) if error.is_empty() => CommandResult::done(),
        Err(error) => CommandResult::error(error),
    }
}

/// Returns whether a command token resolves in the declarative command registry.
pub(crate) fn command_is_known(token: &str) -> bool {
    let table = CommandTable::global();

    if token.eq_ignore_ascii_case("set") {
        return table.find_parser("Set").is_some();
    }

    let parsed = ReferencePrefix::split(token);

    table.find(parsed.name).is_some()
}
