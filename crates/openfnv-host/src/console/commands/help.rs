//! Declarative registry-backed `help` output.

use openfnv_obscript::{CommandScope, CommandTable};

use crate::SessionHost;

/// Header printed before console commands in `help` output.
const CONSOLE_HEADER: &str = "----CONSOLE COMMANDS--------------------";

/// Header printed before script functions in `help` output.
const SCRIPT_HEADER: &str = "----SCRIPT FUNCTIONS--------------------";

/// Header printed before filtered game settings in `help` output.
const SETTINGS_HEADER: &str = "----GAME SETTINGS--------------------";

/// Lists console and script commands matching an optional search string.
pub(super) fn lines(host: &SessionHost, query: &str) -> Vec<String> {
    let mut lines = vec![CONSOLE_HEADER.to_string()];

    append_scope(&mut lines, CommandScope::Console, query);
    lines.push(SCRIPT_HEADER.to_string());
    append_scope(&mut lines, CommandScope::Script, query);

    if !query.is_empty() {
        lines.push(SETTINGS_HEADER.to_string());
        append_settings(&mut lines, host, query);
    }

    lines
}

/// Appends formatted lines for one command scope matching the query.
fn append_scope(lines: &mut Vec<String>, scope: CommandScope, query: &str) {
    for command in CommandTable::global().commands() {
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
