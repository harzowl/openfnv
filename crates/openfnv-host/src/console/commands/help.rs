//! Retail table-backed `help` output and handler.

use openfnv_obscript::{CommandScope, command_table};

use super::CommandResult;
use super::handlers::HandlerRegistration;
use super::parser::Invocation;
use crate::{DataDirectory, SessionHost};

/// Header printed before console commands in `help` output.
const CONSOLE_HEADER: &str = "----CONSOLE COMMANDS--------------------";

/// Header printed before script functions in `help` output.
const SCRIPT_HEADER: &str = "----SCRIPT FUNCTIONS--------------------";

/// Header printed before filtered game settings in `help` output.
const SETTINGS_HEADER: &str = "----GAME SETTINGS--------------------";

/// Lists console and script commands matching an optional search string.
fn run_help(
    invocation: Invocation,
    host: &mut SessionHost,
    _data: Option<&DataDirectory>,
) -> CommandResult {
    let query = invocation.text(0).unwrap_or("");
    let mut lines = vec![CONSOLE_HEADER.to_string()];

    append_scope(&mut lines, CommandScope::Console, query);
    lines.push(SCRIPT_HEADER.to_string());
    append_scope(&mut lines, CommandScope::Script, query);

    if !query.is_empty() {
        lines.push(SETTINGS_HEADER.to_string());
        append_settings(&mut lines, host, query);
    }

    CommandResult::ok(lines)
}

inventory::submit! {
    HandlerRegistration::new("Help", run_help)
}

/// Appends formatted lines for one command table scope matching the query.
fn append_scope(lines: &mut Vec<String>, scope: CommandScope, query: &str) {
    for command in command_table().commands() {
        if command.scope == scope && command.matches_search(query) {
            lines.push(command.help_line());
        }
    }
}

/// Appends sorted game setting editor IDs matching a filtered help search.
fn append_settings(lines: &mut Vec<String>, host: &SessionHost, query: &str) {
    let Some(session) = host.session.as_ref() else {
        return;
    };
    let lowered = query.to_ascii_lowercase();
    let mut names: Vec<String> = session.with_world(|world| {
        world
            .game_settings()
            .filter_map(|setting| setting.editor_id.as_deref())
            .filter(|name| name.to_ascii_lowercase().contains(&lowered))
            .map(str::to_string)
            .collect()
    });

    names.sort_unstable();
    names.dedup();
    lines.extend(names);
}
