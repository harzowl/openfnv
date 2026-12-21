//! Command hints and Tab completion derived from the declarative command registry.

use std::ops::Range;

mod catalog;

use openfnv_obscript::{CommandArgument, CommandParameterKind, command_arguments};

use super::text::{char_len, char_slice};
use super::types::{ActorValueName, Axis, GlobalName};
use catalog::{CommandSource, CommandSpec, catalog};

/// Maximum candidate rows shown in the suggestion popup at once.
pub(crate) const MAX_SUGGESTION_ROWS: usize = 8;

/// One computed candidate list for the token under the cursor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompletionHint {
    /// Candidate replacements for the current token, in display order.
    pub candidates: Vec<String>,

    /// Command descriptions aligned with the candidate list.
    pub descriptions: Vec<String>,

    /// Whether each aligned row can be accepted or highlighted.
    pub selectable: Vec<bool>,

    /// Whether the hinted argument may be omitted.
    pub optional: bool,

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

    /// Whether each aligned row can be accepted or highlighted.
    pub selectable: Vec<bool>,

    /// Currently highlighted candidate row.
    pub selected: usize,

    /// Character index where the hinted argument token begins.
    pub anchor: usize,

    /// First candidate index visible in the popup window.
    pub window_start: usize,
}

#[bon::bon]
impl CompletionHint {
    /// Returns the hint and candidates for the token containing or preceding
    /// `cursor`.
    #[builder(start_fn = builder, finish_fn = build)]
    pub fn for_input(input: &str, cursor: usize) -> Option<Self> {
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

    /// Converts a fresh hint into popup content with its first row selected.
    pub fn popup(self) -> CompletionPopup {
        CompletionPopup {
            candidates: self.candidates,
            descriptions: self.descriptions,
            selectable: self.selectable,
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
            selectable: vec![true; self.candidates.len()],
            selected: self.index,
            anchor: self.start,
            window_start: 0,
        }
    }
}

/// Builds command-name completion candidates and hint text.
fn command_hint(prefix: &str, range: Range<usize>) -> CompletionHint {
    let parts = split_command_prefix(prefix);
    let mut candidates = Vec::new();
    let mut descriptions = Vec::new();

    for spec in catalog() {
        for name in spec.names() {
            if !starts_with_ignore_case(name, parts.typed) {
                continue;
            }

            let candidate = format!("{}{name}", parts.reference);

            if !contains_ignore_case(&candidates, &candidate) {
                candidates.push(candidate);
                descriptions.push(spec.description().to_string());
            }
        }
    }

    let selectable = vec![true; candidates.len()];

    CompletionHint {
        candidates,
        descriptions,
        selectable,
        optional: false,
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
    let command_name = split_command_prefix(command).typed;
    let Some(spec) = CommandSpec::find(command_name) else {
        return empty_argument_hint(range);
    };

    if let Some(arguments) = canonical_arguments(spec) {
        return canonical_argument_hint(arguments, argument_index, prefix, range);
    }

    selectable_argument_hint(
        argument_candidates(spec, argument_index),
        prefix,
        range,
        argument_optional(spec, argument_index),
    )
}

/// Builds one hint for a derived canonical command argument schema.
fn canonical_argument_hint(
    arguments: &[CommandArgument],
    argument_index: usize,
    prefix: &str,
    range: Range<usize>,
) -> CompletionHint {
    let Some(argument) = arguments.get(argument_index) else {
        return empty_argument_hint(range);
    };
    let fixed = parameter_candidates(argument.kind);

    if !fixed.is_empty() {
        return selectable_argument_hint(fixed, prefix, range, argument.optional);
    }

    if prefix.is_empty() {
        return hint_row(
            format!(
                "<{}: {}>",
                argument.name,
                parameter_hint_type(argument.kind)
            ),
            false,
            argument.optional,
            range,
        );
    }

    empty_argument_hint(range)
}

/// Returns an empty argument hint covering the requested token range.
fn empty_argument_hint(range: Range<usize>) -> CompletionHint {
    CompletionHint {
        candidates: Vec::new(),
        descriptions: Vec::new(),
        selectable: Vec::new(),
        optional: false,
        range,
        command_token: false,
    }
}

/// Returns whether one table command argument may be omitted.
fn argument_optional(spec: &CommandSpec, argument_index: usize) -> bool {
    match spec.source {
        CommandSource::Set => false,
        CommandSource::Table { command } => command
            .parameters
            .get(argument_index)
            .is_some_and(|parameter| parameter.optional),
    }
}

/// Returns the derived command argument schema for one table command.
fn canonical_arguments(spec: &CommandSpec) -> Option<&'static [CommandArgument]> {
    match spec.source {
        CommandSource::Table { command } => command_arguments(&command.name),
        CommandSource::Set => None,
    }
}

/// Filters selectable fixed candidate values against the current token prefix.
fn selectable_argument_hint(
    values: Vec<String>,
    prefix: &str,
    range: Range<usize>,
    optional: bool,
) -> CompletionHint {
    let candidates: Vec<String> = values
        .into_iter()
        .filter(|candidate| starts_with_ignore_case(candidate, prefix))
        .collect();
    let selectable = vec![true; candidates.len()];
    let descriptions = vec![String::new(); candidates.len()];

    CompletionHint {
        candidates,
        descriptions,
        selectable,
        optional,
        range,
        command_token: false,
    }
}

/// Builds one single-row argument hint with the requested selectable state.
fn hint_row(
    label: String,
    selectable_row: bool,
    optional: bool,
    range: Range<usize>,
) -> CompletionHint {
    CompletionHint {
        candidates: vec![label],
        descriptions: vec![String::new()],
        selectable: vec![selectable_row],
        optional,
        range,
        command_token: false,
    }
}

/// Returns the popup type label for one derived argument kind.
const fn parameter_hint_type(kind: CommandParameterKind) -> &'static str {
    match kind {
        CommandParameterKind::Integer | CommandParameterKind::Float => "number",
        CommandParameterKind::String => "text",
        CommandParameterKind::Reference | CommandParameterKind::Weather => "reference",
        CommandParameterKind::Axis
        | CommandParameterKind::ActorValue
        | CommandParameterKind::Other { .. } => "value",
    }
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

/// Leading reference prefix and command name within one command token.
struct CommandPrefix<'a> {
    /// Prefix including its trailing separator, empty when no reference is used.
    reference: &'a str,

    /// Command name or remaining token text after the prefix.
    typed: &'a str,
}

/// Splits a leading reference prefix including its separator from a command token.
fn split_command_prefix(token: &str) -> CommandPrefix<'_> {
    if let Some(position) = token.find("->") {
        let (reference, typed) = token.split_at(position + "->".len());

        return CommandPrefix { reference, typed };
    }

    if let Some(position) = token.find('.') {
        let (reference, typed) = token.split_at(position + 1);

        return CommandPrefix { reference, typed };
    }

    CommandPrefix {
        reference: "",
        typed: token,
    }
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
mod tests;
