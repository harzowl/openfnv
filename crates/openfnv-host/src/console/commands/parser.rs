//! Declarative-registry-backed console input parser and command invocation resolver.

use openfnv_core::FormId;
use openfnv_obscript::{CommandInfo, CommandParameterKind, CommandTable};

use super::types::{ActorValueName, ArgumentValue, Axis, GlobalName, set_syntax};
use crate::SessionHost;

/// Player reference FormID used when a reference command omits its prefix.
pub(super) const PLAYER_REFERENCE: FormId = FormId::from_raw(0x0000_0014);

/// Numeric value parsed for the console `set` statement.
#[derive(Debug, Clone, Copy)]
pub(super) struct AssignedValue {
    /// Parsed finite number assigned to the selected global.
    value: f64,
}

impl std::ops::Deref for AssignedValue {
    type Target = f64;

    fn deref(&self) -> &Self::Target {
        &self.value
    }
}

/// Parsed command line ready for execution.
pub(super) enum ParsedInput {
    /// Special `set <global> to <value>` assignment statement.
    Set {
        /// Global selected by the input token.
        global: GlobalName,

        /// Parsed numeric value.
        assigned: AssignedValue,
    },

    /// Resolved table command with parsed arguments and optional owner.
    Command {
        /// Invocation ready for handler dispatch.
        invocation: Invocation,
    },
}

/// One resolved command invocation from the declarative command registry.
pub(super) struct Invocation {
    /// Matching table entry.
    pub(super) command: &'static CommandInfo,

    /// Reference owner resolved from a prefix, console selection or player fallback.
    pub(super) owner: Option<FormId>,

    /// Positional values parsed using the command's parameter descriptors.
    pub(super) arguments: Vec<ArgumentValue>,
}

impl ParsedInput {
    /// Parses one console line using declarative command metadata.
    pub(super) fn parse(line: &str, host: &SessionHost) -> Result<Self, String> {
        let tokens = tokenize(line);

        if tokens.is_empty() {
            return Err(String::new());
        }

        if tokens[0].eq_ignore_ascii_case("set") {
            return parse_set(&tokens);
        }

        let ReferencePrefix { prefix, name } = ReferencePrefix::split(&tokens[0]);
        let table = CommandTable::global();
        let Some(command) = table.find(name) else {
            return Err(format!("Script command \"{}\" not found.", tokens[0]));
        };
        let explicit_owner = match prefix {
            Some(prefix) => Some(resolve_owner(prefix, host)?),
            None => None,
        };
        let requires_reference = openfnv_obscript::CommandDefinition::find(&command.name)
            .map_or(command.requires_reference, |definition| {
                definition.ownership.owner
            });
        let owner = explicit_owner
            .or_else(|| default_owner(host))
            .or_else(|| requires_reference.then_some(PLAYER_REFERENCE));
        let arguments = parse_arguments(command, &tokens[1..])?;

        Ok(Self::Command {
            invocation: Invocation {
                command,
                owner,
                arguments,
            },
        })
    }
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

/// Reference prefix and command name split from one console token.
pub(super) struct ReferencePrefix<'a> {
    /// Text before `->` or `.`, or `None` when the token has no prefix.
    pub(super) prefix: Option<&'a str>,

    /// Command name remaining after the reference prefix.
    pub(super) name: &'a str,
}

impl<'a> ReferencePrefix<'a> {
    /// Splits a leading `reference.` or `reference->` prefix from a command token.
    pub(super) fn split(token: &'a str) -> Self {
        if let Some((prefix, name)) = token.split_once("->") {
            return Self {
                prefix: Some(prefix),
                name,
            };
        }

        if let Some((prefix, name)) = token.split_once('.') {
            return Self {
                prefix: Some(prefix),
                name,
            };
        }

        Self {
            prefix: None,
            name: token,
        }
    }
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

    Ok(ParsedInput::Set {
        global,
        assigned: AssignedValue { value },
    })
}

/// Returns the derived argument schema when a canonical definition exists.
fn canonical_schema(command: &CommandInfo) -> Option<&'static [openfnv_obscript::CommandArgument]> {
    openfnv_obscript::command_arguments(&command.name)
}

/// Formats one command usage line from the canonical definition or fallback parameters.
fn command_syntax(command: &CommandInfo) -> String {
    let Some(arguments) = canonical_schema(command) else {
        return command.syntax();
    };
    let mut text = command.name.clone();

    for argument in arguments {
        let label = if argument.name.is_empty() {
            "Value"
        } else {
            argument.name
        };

        if argument.optional {
            text.push_str(&format!(" [<{label}>]"));
        } else {
            text.push_str(&format!(" <{label}>"));
        }
    }

    text
}

/// Optionality carried by one positional parameter.
#[derive(Debug, Clone, Copy)]
struct ParameterOptional {
    /// Whether the argument may be omitted.
    optional: bool,
}

impl std::ops::Deref for ParameterOptional {
    type Target = bool;

    fn deref(&self) -> &Self::Target {
        &self.optional
    }
}

/// Returns one positional parameter kind and optionality.
struct ParameterSpec {
    /// Argument category used by the parser.
    kind: CommandParameterKind,

    /// Whether the argument may be omitted.
    optional: ParameterOptional,
}

/// Returns declaration fallback parameters for non-runnable commands.
fn table_parameters(command: &CommandInfo) -> Vec<ParameterSpec> {
    command
        .parameters
        .iter()
        .map(|parameter| ParameterSpec {
            kind: parameter.kind,
            optional: ParameterOptional {
                optional: parameter.optional,
            },
        })
        .collect()
}

/// Parses positional arguments according to the canonical schema or fallback parameters.
fn parse_arguments(command: &CommandInfo, tokens: &[String]) -> Result<Vec<ArgumentValue>, String> {
    let schema: Vec<ParameterSpec> = match canonical_schema(command) {
        Some(arguments) => arguments
            .iter()
            .map(|argument| ParameterSpec {
                kind: argument.kind,
                optional: ParameterOptional {
                    optional: argument.optional,
                },
            })
            .collect(),
        None => table_parameters(command),
    };
    let required = schema
        .iter()
        .filter(|parameter| !*parameter.optional)
        .count();

    if tokens.len() < required || tokens.len() > schema.len() {
        return Err(format!("Usage: {}", command_syntax(command)));
    }

    let mut arguments = Vec::with_capacity(tokens.len());

    for (parameter, token) in schema.iter().zip(tokens) {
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
