//! Parsing and validation of declarative command metadata.

pub(crate) use crate::field::{ArgKind, Field};

use syn::{DeriveInput, Fields, Ident};

use crate::attribute::{AttributeState, parse_command_attr};

/// Which retail command family owns one derived command.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum CommandScope {
    /// Gameplay script function entry.
    Script,

    /// Console-only command entry.
    Console,

    /// Compiler parser keyword entry.
    Parser,
}

/// Audit status of one declaration.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum CommandStatus {
    /// Runnable command implementation.
    Implemented,

    /// Non-runnable declaration blocked on a subsystem.
    Blocked,

    /// Non-runnable engine, developer or retail-unused entry.
    Unused,

    /// Non-runnable parser keyword.
    Parser,
}

/// How a script command formats a result when invoked from the console.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum ConsoleResultKind {
    /// Mutating command with no numeric output.
    Silent,

    /// Boolean flag rendered as zero or one.
    Flag,

    /// Integral value rendered as an integer.
    Integer,

    /// Floating-point value rendered with two decimals.
    Float,

    /// Floating-point value labeled by an actor-value field.
    ActorValue,

    /// Floating-point value labeled by an axis field.
    Axis,

    /// Mode toggle rendered as an enabled or disabled sentence.
    Mode,

    /// Encoded form result rendered as `Reference = FORMID`.
    Reference,
}

/// One fallback parameter descriptor parsed from a declaration.
pub(crate) struct ParameterDescriptor {
    /// Raw retail parameter type identifier.
    pub(crate) type_id: u16,

    /// Whether the parameter may be omitted.
    pub(crate) optional: bool,

    /// Human-readable parameter label.
    pub(crate) label: String,
}

/// Struct name, retail code and canonical names of one command.
pub(crate) struct CommandIdentity {
    /// Struct name receiving the generated implementation.
    pub(crate) name: Ident,

    /// Relative gameplay function index for script commands.
    pub(crate) index: u16,

    /// Retail opcode for console and parser commands.
    pub(crate) opcode: u16,

    /// Canonical command name used by registry diagnostics.
    pub(crate) command_name: String,
}

/// Retail help text, alias, documentation and audit paths of one command.
pub(crate) struct CommandText {
    /// Retail short alias, or an empty string when absent.
    pub(crate) alias: String,

    /// Retail help description, possibly empty for non-runnable rows.
    pub(crate) description: String,

    /// Public documentation link for the command.
    pub(crate) documentation: String,

    /// Owning and test source paths for runnable commands.
    pub(crate) audit: String,
}

/// Ownership and non-runnable declaration flags for one command.
pub(crate) struct CommandFlags {
    /// Whether execution requires an owning reference.
    pub(crate) owner: bool,

    /// Whether the command is declared but has no runnable handler yet.
    pub(crate) unimplemented: bool,
}

/// One command definition parsed from a derive input.
pub(crate) struct Command {
    /// Struct name, code and canonical command name.
    pub(crate) identity: CommandIdentity,

    /// Alias, description, documentation and audit paths.
    pub(crate) text: CommandText,

    /// Ownership and implementation flags.
    pub(crate) flags: CommandFlags,

    /// Retail command family of the entry.
    pub(crate) scope: CommandScope,

    /// Audit status of the declaration.
    pub(crate) status: CommandStatus,

    /// Prerequisite subsystem identifier for blocked declarations.
    pub(crate) blocker: Option<String>,

    /// Console result formatting for script commands.
    pub(crate) console_result: ConsoleResultKind,

    /// Optional static console output label override.
    pub(crate) console_label: Option<String>,

    /// Fallback parameter descriptors for non-runnable rows.
    pub(crate) parameters: Vec<ParameterDescriptor>,

    /// Argument fields in wire order.
    pub(crate) fields: Vec<Field>,
}

impl Command {
    /// Builds an empty command record before attributes are parsed.
    fn empty(name: Ident) -> Self {
        Self {
            identity: CommandIdentity {
                name,
                index: 0,
                opcode: 0,
                command_name: String::new(),
            },
            text: CommandText {
                alias: String::new(),
                description: String::new(),
                documentation: String::new(),
                audit: String::new(),
            },
            flags: CommandFlags {
                owner: false,
                unimplemented: false,
            },
            scope: CommandScope::Script,
            status: CommandStatus::Implemented,
            blocker: None,
            console_result: ConsoleResultKind::Silent,
            console_label: None,
            parameters: Vec::new(),
            fields: Vec::new(),
        }
    }

    /// Parses and validates one command struct.
    pub(crate) fn parse(input: DeriveInput) -> syn::Result<Self> {
        let name = input.ident;
        let raw_fields = named_fields(input.data, &name)?;
        let mut command = Self::empty(name);
        let mut state = AttributeState::default();

        for attr in &input.attrs {
            if attr.path().is_ident("command") {
                attr.parse_nested_meta(|meta| parse_command_attr(&meta, &mut command, &mut state))?;
            }
        }

        command.parse_fields(raw_fields)?;
        command.status = command.resolve_status(&state)?;
        validate_command(&command, &state)?;
        validate_console_result(&command)?;

        Ok(command)
    }
}

/// Extracts named fields from the derive input.
fn named_fields(
    data: syn::Data,
    name: &Ident,
) -> syn::Result<syn::punctuated::Punctuated<syn::Field, syn::Token![,]>> {
    let syn::Data::Struct(data) = data else {
        return Err(syn::Error::new(
            name.span(),
            "command must be a named-field struct",
        ));
    };
    let Fields::Named(fields) = data.fields else {
        return Err(syn::Error::new(
            name.span(),
            "command must be a named-field struct",
        ));
    };

    Ok(fields.named)
}

/// Validates required and scope-specific metadata on a parsed command.
fn validate_command(command: &Command, state: &AttributeState) -> syn::Result<()> {
    if !state.name || command.identity.command_name.trim().is_empty() {
        return Err(syn::Error::new(
            command.identity.name.span(),
            "command needs #[command(name = \"...\")]",
        ));
    }

    validate_scope(command, state)?;
    validate_documentation(command)?;
    validate_audit(command)?;
    validate_parameters(command, state)?;

    validate_console_label(command, state)
}

/// Rejects scope and code mismatches.
fn validate_scope(command: &Command, state: &AttributeState) -> syn::Result<()> {
    match command.scope {
        CommandScope::Script if !state.index || state.opcode => Err(syn::Error::new(
            command.identity.name.span(),
            "script command needs #[command(index = ...)] and no opcode",
        )),
        CommandScope::Console if !state.opcode || state.index => Err(syn::Error::new(
            command.identity.name.span(),
            "console command needs #[command(console, opcode = ...)] and no index",
        )),
        CommandScope::Parser if !state.opcode || state.index => Err(syn::Error::new(
            command.identity.name.span(),
            "parser keyword needs #[command(parser, opcode = ...)] and no index",
        )),
        _ => Ok(()),
    }
}

/// Validates documentation, status, blocker and audit consistency.
fn validate_documentation(command: &Command) -> syn::Result<()> {
    if command.text.documentation.starts_with("https://") {
        return Ok(());
    }

    Err(syn::Error::new(
        command.identity.name.span(),
        "command needs #[command(docs = \"https://...\")]",
    ))
}

/// Validates implemented and non-runnable status rules.
fn validate_audit(command: &Command) -> syn::Result<()> {
    match command.status {
        CommandStatus::Implemented => {
            let paths: Vec<&str> = command.text.audit.split(';').collect();
            let valid = paths.len() == 2 && paths.iter().all(|path| !path.is_empty());

            if valid {
                return Ok(());
            }

            Err(syn::Error::new(
                command.identity.name.span(),
                "implemented command needs audit = \"owner;test\"",
            ))
        }
        CommandStatus::Blocked | CommandStatus::Unused | CommandStatus::Parser => {
            if command.text.audit.is_empty() {
                return Ok(());
            }

            Err(syn::Error::new(
                command.identity.name.span(),
                "non-runnable declaration cannot declare audit paths",
            ))
        }
    }
}

/// Validates implicit status plus fallback parameter and field shape rules.
fn validate_parameters(command: &Command, state: &AttributeState) -> syn::Result<()> {
    if state.parameters && !command.flags.unimplemented {
        return Err(syn::Error::new(
            command.identity.name.span(),
            "parameters apply only to unimplemented declarations",
        ));
    }

    if command.flags.unimplemented && !command.fields.is_empty() {
        return Err(syn::Error::new(
            command.identity.name.span(),
            "unimplemented declarations use fallback parameters instead of fields",
        ));
    }

    if command.scope == CommandScope::Parser && !command.parameters.is_empty() {
        return Err(syn::Error::new(
            command.identity.name.span(),
            "parser keywords take no parameters",
        ));
    }

    let needs_description =
        command.scope == CommandScope::Console || command.status == CommandStatus::Implemented;

    if needs_description && command.text.description.trim().is_empty() {
        return Err(syn::Error::new(
            command.identity.name.span(),
            "console and implemented commands need descriptions",
        ));
    }

    Ok(())
}

/// Rejects a static console label on a non-script command.
fn validate_console_label(command: &Command, state: &AttributeState) -> syn::Result<()> {
    if command.scope == CommandScope::Script {
        return Ok(());
    }

    if command.console_label.is_some() || state.console_result {
        return Err(syn::Error::new(
            command.identity.name.span(),
            "console_result and console_label apply only to script commands",
        ));
    }

    Ok(())
}

/// Validates fields required by dynamic console result kinds.
fn validate_console_result(command: &Command) -> syn::Result<()> {
    let required_kind = match command.console_result {
        ConsoleResultKind::ActorValue => Some(ArgKind::ActorValue),
        ConsoleResultKind::Axis => Some(ArgKind::Axis),
        _ => None,
    };
    let Some(kind) = required_kind else {
        return Ok(());
    };

    if command.fields.iter().any(|field| field.kind == kind) {
        return Ok(());
    }

    let message = match kind {
        ArgKind::ActorValue => "console_result = actor_value needs an actor_value field",
        ArgKind::Axis => "console_result = axis needs an axis field",
        _ => unreachable!(),
    };

    Err(syn::Error::new(command.identity.name.span(), message))
}
