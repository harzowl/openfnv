//! Command hints and Tab completion derived from the retail command table.

use std::ops::Range;
use std::sync::OnceLock;

use openfnv_obscript::{CommandInfo, CommandParameterKind, CommandScope, command_table};

use super::text::{char_len, char_slice};
use super::types::{ActorValueName, Axis, GlobalName};

/// Maximum candidate rows shown in the suggestion popup at once.
pub(crate) const MAX_SUGGESTION_ROWS: usize = 8;

/// Metadata source for one completable console command.
#[derive(Clone, Copy)]
enum CommandSource {
    /// Entry from the retail console or script command table.
    Table {
        /// Matching retail command metadata.
        command: &'static CommandInfo,
    },

    /// `set <global> to <value>` parser keyword syntax.
    Set,
}

/// Completion metadata for one console command.
struct CommandSpec {
    /// Table entry or special syntax that owns the command's metadata.
    source: CommandSource,

    /// Canonical name followed by retail aliases accepted on input.
    names: Vec<String>,

    /// Popup description, falling back to a readable command name when blank.
    description: String,
}

impl CommandSpec {
    /// Returns the popup description for this command.
    fn description(&self) -> &str {
        &self.description
    }
}

/// One computed candidate list for the token under the cursor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompletionHint {
    /// Candidate replacements for the current token, in display order.
    pub candidates: Vec<String>,

    /// Command descriptions aligned with the candidate list.
    pub descriptions: Vec<String>,

    /// Character range replaced when accepting a candidate.
    pub range: Range<usize>,

    /// Whether the replaced token is the command name rather than an argument.
    pub command_token: bool,
}

/// Suggestion popup content shown above the command line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompletionPopup {
    /// Candidate rows in display order.
    pub candidates: Vec<String>,

    /// Descriptions aligned with the candidate rows.
    pub descriptions: Vec<String>,

    /// Currently highlighted candidate row.
    pub selected: usize,

    /// Character index where the hinted argument token begins.
    pub anchor: usize,

    /// First candidate index visible in the popup window.
    pub window_start: usize,
}

impl CompletionHint {
    /// Converts a fresh hint into popup content with its first row selected.
    pub fn popup(self) -> CompletionPopup {
        CompletionPopup {
            candidates: self.candidates,
            descriptions: self.descriptions,
            selected: 0,
            anchor: self.range.start,
            window_start: 0,
        }
    }
}

impl CompletionPopup {
    /// Returns the maximum candidate rows shown in the popup at once.
    #[must_use]
    pub const fn max_rows() -> usize {
        MAX_SUGGESTION_ROWS
    }
}

/// Active Tab-completion cycle over one token.
#[derive(Debug, Clone)]
pub struct CompletionCycle {
    /// First character of the token being replaced.
    pub start: usize,

    /// Character index just past the currently inserted candidate.
    pub end: usize,

    /// Candidates collected when the cycle started.
    pub candidates: Vec<String>,

    /// Descriptions aligned with the collected candidates.
    pub descriptions: Vec<String>,

    /// Candidate currently inserted into the token.
    pub index: usize,
}

impl CompletionCycle {
    /// Converts the active cycle into popup content with its current selection.
    pub fn popup(&self) -> CompletionPopup {
        CompletionPopup {
            candidates: self.candidates.clone(),
            descriptions: self.descriptions.clone(),
            selected: self.index,
            anchor: self.start,
            window_start: 0,
        }
    }
}

/// Cached command metadata extracted once from the retail command table.
fn catalog() -> &'static [CommandSpec] {
    static CATALOG: OnceLock<Vec<CommandSpec>> = OnceLock::new();

    CATALOG.get_or_init(build_catalog)
}

/// Builds completion specs from embedded command table metadata.
fn build_catalog() -> Vec<CommandSpec> {
    let table = command_table();
    let mut specs = Vec::with_capacity(table.commands().len());

    if let Some(keyword) = table.find_parser("Set") {
        specs.push(CommandSpec {
            source: CommandSource::Set,
            names: vec![keyword.name.clone()],
            description: "Set a global or quest variable.".to_string(),
        });
    }

    for command in table.commands() {
        if command.scope == CommandScope::Parser {
            continue;
        }

        let mut names = vec![command.name.clone()];

        if !command.alias.is_empty() {
            names.push(command.alias.clone());
        }

        let description = if command.description.is_empty() {
            humanize_command_name(&command.name)
        } else {
            command.description.clone()
        };

        specs.push(CommandSpec {
            source: CommandSource::Table { command },
            names,
            description,
        });
    }

    specs
}

/// Builds a readable fallback sentence from a command name with no description.
fn humanize_command_name(name: &str) -> String {
    let chars: Vec<char> = name.chars().collect();
    let mut words = String::new();

    for (index, character) in chars.iter().copied().enumerate() {
        if character == '_' {
            words.push(' ');

            continue;
        }

        if index > 0 && character.is_uppercase() {
            let previous = chars[index - 1];
            let next = chars.get(index + 1).copied();

            if previous.is_lowercase()
                || previous.is_ascii_digit()
                || next.is_some_and(char::is_lowercase)
            {
                words.push(' ');
            }
        }

        words.push(character.to_ascii_lowercase());
    }

    let mut sentence = String::with_capacity(words.len() + 2);
    let mut chars = words.chars();

    if let Some(first) = chars.next() {
        sentence.extend(first.to_uppercase());
        sentence.extend(chars);
    }

    sentence.push('.');

    sentence
}

/// Returns the hint and candidates for the token containing or preceding `cursor`.
pub fn hint_for(input: &str, cursor: usize) -> Option<CompletionHint> {
    if input.trim().is_empty() {
        return None;
    }

    let cursor = cursor.min(char_len(input));
    let tokens = input_tokens(input);
    let current = tokens
        .iter()
        .position(|token| cursor >= token.start && cursor <= token.end);
    let (token_index, range, prefix) = match current {
        Some(index) => {
            let token = &tokens[index];

            (
                index,
                token.start..token.end,
                char_slice(input, token.start..cursor),
            )
        }
        None => {
            let index = tokens
                .iter()
                .take_while(|token| token.end <= cursor)
                .count();

            (index, cursor..cursor, String::new())
        }
    };

    if token_index == 0 {
        return Some(command_hint(&prefix, range));
    }

    let command_token = tokens.first()?;

    Some(argument_completion(
        &command_token.text,
        token_index - 1,
        &prefix,
        range,
    ))
}

/// Builds command-name completion candidates and hint text.
fn command_hint(prefix: &str, range: Range<usize>) -> CompletionHint {
    let (reference_prefix, typed) = split_command_prefix(prefix);
    let mut candidates = Vec::new();
    let mut descriptions = Vec::new();

    for spec in catalog() {
        for name in &spec.names {
            if !starts_with_ignore_case(name, typed) {
                continue;
            }

            let candidate = format!("{reference_prefix}{name}");

            if !contains_ignore_case(&candidates, &candidate) {
                candidates.push(candidate);
                descriptions.push(spec.description().to_string());
            }
        }
    }

    CompletionHint {
        candidates,
        descriptions,
        range,
        command_token: true,
    }
}

/// Builds argument candidates and syntax hint for a matched command.
fn argument_completion(
    command: &str,
    argument_index: usize,
    prefix: &str,
    range: Range<usize>,
) -> CompletionHint {
    let (_, command_name) = split_command_prefix(command);
    let Some(spec) = find_spec(command_name) else {
        return CompletionHint {
            candidates: Vec::new(),
            descriptions: Vec::new(),
            range,
            command_token: false,
        };
    };
    let candidates: Vec<String> = argument_candidates(spec, argument_index)
        .into_iter()
        .filter(|candidate| starts_with_ignore_case(candidate, prefix))
        .collect();
    let descriptions = vec![String::new(); candidates.len()];

    CompletionHint {
        candidates,
        descriptions,
        range,
        command_token: false,
    }
}

/// Finds the completion spec for a canonical command name or alias.
fn find_spec(command: &str) -> Option<&'static CommandSpec> {
    catalog().iter().find(|spec| {
        spec.names
            .iter()
            .any(|name| name.eq_ignore_ascii_case(command))
    })
}

/// Returns fixed completion values for one argument position.
fn argument_candidates(spec: &CommandSpec, argument_index: usize) -> Vec<String> {
    match spec.source {
        CommandSource::Set => set_argument_candidates(argument_index),
        CommandSource::Table { command } => command
            .parameters
            .get(argument_index)
            .map(|parameter| parameter_candidates(parameter.kind))
            .unwrap_or_default(),
    }
}

/// Returns completion values owned by one parameter category type.
fn parameter_candidates(kind: CommandParameterKind) -> Vec<String> {
    match kind {
        CommandParameterKind::Axis => Axis::labels(),
        CommandParameterKind::ActorValue => ActorValueName::labels(),
        CommandParameterKind::String
        | CommandParameterKind::Integer
        | CommandParameterKind::Float
        | CommandParameterKind::Reference
        | CommandParameterKind::Weather
        | CommandParameterKind::Other { .. } => Vec::new(),
    }
}

/// Returns completion values for one `set` statement argument position.
fn set_argument_candidates(argument_index: usize) -> Vec<String> {
    match argument_index {
        0 => GlobalName::labels(),
        1 => vec![GlobalName::separator().to_string()],
        _ => Vec::new(),
    }
}

/// Splits a leading reference prefix including its separator from a command token.
fn split_command_prefix(token: &str) -> (&str, &str) {
    if let Some(position) = token.find("->") {
        return token.split_at(position + "->".len());
    }

    if let Some(position) = token.find('.') {
        return token.split_at(position + 1);
    }

    ("", token)
}

/// Returns whether any existing candidate matches ignoring ASCII case.
fn contains_ignore_case(values: &[String], wanted: &str) -> bool {
    values
        .iter()
        .any(|value| value.eq_ignore_ascii_case(wanted))
}

/// One whitespace-separated token with character indices.
struct InputToken {
    /// First character index.
    start: usize,

    /// Character index just past the token.
    end: usize,

    /// Token text.
    text: String,
}

/// Splits input into non-whitespace tokens with character offsets.
fn input_tokens(input: &str) -> Vec<InputToken> {
    let mut tokens = Vec::new();
    let mut start = None;
    let mut text = String::new();

    for (index, character) in input.chars().enumerate() {
        if !character.is_whitespace() {
            start.get_or_insert(index);
            text.push(character);

            continue;
        }

        if let Some(token_start) = start.take() {
            tokens.push(InputToken {
                start: token_start,
                end: index,
                text: std::mem::take(&mut text),
            });
        }
    }

    if let Some(token_start) = start {
        let end = char_len(input);

        tokens.push(InputToken {
            start: token_start,
            end,
            text,
        });
    }

    tokens
}

/// Returns whether `candidate` starts with `prefix`, ignoring ASCII case.
fn starts_with_ignore_case(candidate: &str, prefix: &str) -> bool {
    let mut candidate_chars = candidate.chars();
    let mut prefix_chars = prefix.chars();

    loop {
        let Some(expected) = prefix_chars.next() else {
            return true;
        };
        let Some(actual) = candidate_chars.next() else {
            return false;
        };

        if !actual.eq_ignore_ascii_case(&expected) && actual != expected {
            return false;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn command_hints_describe_every_candidate() {
        let get = hint_for("get", 3).expect("get hint");

        assert!(
            get.descriptions
                .iter()
                .all(|description| !description.is_empty())
        );

        let tc = hint_for("tc", 2).expect("tc hint");

        assert!(
            tc.candidates
                .iter()
                .any(|candidate| candidate.eq_ignore_ascii_case("tcs"))
        );

        for (candidate, description) in tc.candidates.iter().zip(&tc.descriptions) {
            assert!(!description.is_empty(), "{candidate}");

            if candidate.eq_ignore_ascii_case("tcl") {
                assert_eq!(description, "Toggle collision (no clipping).");
            }
        }
    }
}
