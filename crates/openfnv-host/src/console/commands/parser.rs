//! Retail-table-backed console input parser and command invocation resolver.

use openfnv_core::FormId;
use openfnv_obscript::{CommandInfo, CommandParameterKind, command_table};

use super::types::{ActorValueName, ArgumentValue, Axis, GlobalName, set_syntax};
use crate::SessionHost;

/// Player reference FormID used when a reference command omits its prefix.
pub(super) const PLAYER_REFERENCE: FormId = FormId::from_raw(0x0000_0014);

/// Parsed command line ready for execution.
pub(super) enum ParsedInput {
    /// Special `set <global> to <value>` assignment statement.
    Set {
        /// Global selected by the input token.
        global: GlobalName,

        /// Parsed numeric value.
        value: f64,
    },

    /// Resolved table command with parsed arguments and optional owner.
    Command {
        /// Invocation ready for handler dispatch.
        invocation: Invocation,
    },
}

/// One resolved command invocation from the retail command table.
pub(super) struct Invocation {
    /// Matching table entry.
    pub(super) command: &'static CommandInfo,

    /// Reference owner resolved from a prefix or the default player reference.
    pub(super) owner: Option<FormId>,

    /// Positional values parsed using the command's parameter descriptors.
    pub(super) arguments: Vec<ArgumentValue>,
}

impl Invocation {
    /// Returns the text token at one argument position.
    pub(super) fn text(&self, index: usize) -> Option<&str> {
        self.arguments.get(index).and_then(ArgumentValue::text)
    }

    /// Returns the numeric value at one argument position.
    pub(super) fn number(&self, index: usize) -> Option<f64> {
        self.arguments.get(index).and_then(ArgumentValue::number)
    }

    /// Returns the axis at one argument position.
    pub(super) fn axis(&self, index: usize) -> Option<Axis> {
        self.arguments.get(index).and_then(ArgumentValue::axis)
    }

    /// Returns the actor value at one argument position.
    pub(super) fn actor_value(&self, index: usize) -> Option<ActorValueName> {
        self.arguments
            .get(index)
            .and_then(ArgumentValue::actor_value)
    }

    /// Returns the usage line for this command when argument data is invalid.
    pub(super) fn usage(&self) -> Vec<String> {
        vec![format!("Usage: {}", self.command.syntax())]
    }
}

/// Parses one console line using the retail command table metadata.
pub(super) fn parse_input(line: &str, host: &SessionHost) -> Result<ParsedInput, String> {
    let tokens = tokenize(line);

    if tokens.is_empty() {
        return Err(String::new());
    }

    if tokens[0].eq_ignore_ascii_case("set") {
        return parse_set(&tokens);
    }

    let (prefix, name) = split_reference_prefix(&tokens[0]);
    let table = command_table();
    let Some(command) = table.find(name) else {
        return Err(format!("Script command \"{}\" not found.", tokens[0]));
    };
    let explicit_owner = match prefix {
        Some(prefix) => Some(resolve_owner(prefix, host)?),
        None => None,
    };
    let owner = if command.requires_reference {
        explicit_owner
            .or_else(|| default_owner(host))
            .or(Some(PLAYER_REFERENCE))
    } else {
        explicit_owner
    };
    let arguments = parse_arguments(command, &tokens[1..])?;

    Ok(ParsedInput::Command {
        invocation: Invocation {
            command,
            owner,
            arguments,
        },
    })
}

/// Splits a leading whitespace-delimited line into tokens, honoring quotes and comma separators.
fn tokenize(line: &str) -> Vec<String> {
    let mut tokens = Vec::new();
    let mut current = String::new();
    let mut quoted = false;

    for character in line.chars() {
        match character {
            '"' => quoted = !quoted,
            character if character.is_whitespace() && !quoted => {
                push_token(&mut tokens, &mut current);
            }
            ',' if !quoted => push_token(&mut tokens, &mut current),
            _ => current.push(character),
        }
    }

    push_token(&mut tokens, &mut current);

    tokens
}

/// Appends the current token buffer when it contains text.
fn push_token(tokens: &mut Vec<String>, current: &mut String) {
    if !current.is_empty() {
        tokens.push(std::mem::take(current));
    }
}

/// Returns the console-selected reference when it is still loaded.
fn default_owner(host: &SessionHost) -> Option<FormId> {
    let selected = host.selected_reference()?;

    if selected == PLAYER_REFERENCE {
        return Some(selected);
    }

    let session = host.session.as_ref()?;

    session
        .with_world(|world| world.has_reference(selected))
        .then_some(selected)
}

/// Splits a leading `reference.` or `reference->` prefix from a command token.
pub(super) fn split_reference_prefix(token: &str) -> (Option<&str>, &str) {
    if let Some((prefix, name)) = token.split_once("->") {
        return (Some(prefix), name);
    }

    if let Some((prefix, name)) = token.split_once('.') {
        return (Some(prefix), name);
    }

    (None, token)
}

/// Resolves a reference prefix to a loaded player or form ID.
fn resolve_owner(prefix: &str, host: &SessionHost) -> Result<FormId, String> {
    if prefix.eq_ignore_ascii_case("player") {
        return Ok(PLAYER_REFERENCE);
    }

    let hex = prefix
        .strip_prefix("0x")
        .or_else(|| prefix.strip_prefix("0X"))
        .unwrap_or(prefix);

    if let Ok(raw) = u32::from_str_radix(hex, 16) {
        let id = FormId::from_raw(raw);
        let Some(session) = host.session.as_ref() else {
            return Err(format!("Unknown reference: {prefix}"));
        };

        if session.with_world(|world| world.form(id).is_some()) {
            return Ok(id);
        }
    }

    Err(format!("Unknown reference: {prefix}"))
}

/// Parses the special assignment syntax `set <global> to <value>`.
fn parse_set(tokens: &[String]) -> Result<ParsedInput, String> {
    let usage = set_syntax();

    if tokens.len() != 4 || !tokens[2].eq_ignore_ascii_case(GlobalName::separator()) {
        return Err(format!("Usage: {usage}"));
    }

    let global =
        GlobalName::parse(&tokens[1]).ok_or_else(|| format!("Unknown global: {}", tokens[1]))?;
    let value = parse_number(&tokens[3])?;

    Ok(ParsedInput::Set { global, value })
}

/// Parses positional arguments according to the table parameter descriptors.
fn parse_arguments(command: &CommandInfo, tokens: &[String]) -> Result<Vec<ArgumentValue>, String> {
    let required = command
        .parameters
        .iter()
        .filter(|parameter| !parameter.optional)
        .count();

    if tokens.len() < required || tokens.len() > command.parameters.len() {
        return Err(format!("Usage: {}", command.syntax()));
    }

    let mut arguments = Vec::with_capacity(tokens.len());

    for (parameter, token) in command.parameters.iter().zip(tokens) {
        arguments.push(parse_argument(parameter.kind, token)?);
    }

    Ok(arguments)
}

/// Parses one finite numeric token for integer, float or assignment slots.
fn parse_number(token: &str) -> Result<f64, String> {
    token
        .parse::<f64>()
        .ok()
        .filter(|value| value.is_finite())
        .ok_or_else(|| "Invalid numeric value.".to_string())
}

/// Parses one token for a parameter category.
fn parse_argument(kind: CommandParameterKind, token: &str) -> Result<ArgumentValue, String> {
    match kind {
        CommandParameterKind::Integer | CommandParameterKind::Float => Ok(ArgumentValue::Number {
            value: parse_number(token)?,
        }),
        CommandParameterKind::Axis => Axis::parse(token)
            .map(|axis| ArgumentValue::Axis { axis })
            .ok_or_else(|| format!("Invalid axis: {token}")),
        CommandParameterKind::ActorValue => ActorValueName::parse(token)
            .map(|actor_value| ArgumentValue::ActorValue { actor_value })
            .ok_or_else(|| format!("Unknown actor value: {token}")),
        CommandParameterKind::String
        | CommandParameterKind::Reference
        | CommandParameterKind::Weather
        | CommandParameterKind::Other { .. } => Ok(ArgumentValue::Text {
            text: token.to_string(),
        }),
    }
}
