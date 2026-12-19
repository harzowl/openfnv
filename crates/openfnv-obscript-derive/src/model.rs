//! Parsing of command metadata and argument fields.

use quote::ToTokens;
use syn::meta::ParseNestedMeta;
use syn::spanned::Spanned;
use syn::{Attribute, DeriveInput, Expr, Fields, Ident, LitInt, LitStr};

/// Which retail command table owns one derived command.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum CommandScope {
    /// Gameplay script function table entry.
    Script,

    /// Console-only command table entry.
    Console,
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

/// One command definition parsed from a derive input.
pub(crate) struct Command {
    /// Struct name receiving the generated implementation.
    pub(crate) name: Ident,

    /// Retail table scope of the entry.
    pub(crate) scope: CommandScope,

    /// Relative gameplay function index for script commands.
    pub(crate) index: u16,

    /// Retail opcode for console-only commands.
    pub(crate) opcode: u16,

    /// Canonical command name used by registry diagnostics.
    pub(crate) command_name: String,

    /// Whether execution requires an owning reference.
    pub(crate) owner: bool,

    /// Whether the command is declared but has no runnable handler yet.
    pub(crate) unimplemented: bool,

    /// Console result formatting for script commands.
    pub(crate) console_result: ConsoleResultKind,

    /// Optional static console output label override.
    pub(crate) console_label: Option<String>,

    /// Argument fields in wire order.
    pub(crate) fields: Vec<Field>,
}

impl Command {
    /// Builds an empty command record before attributes are parsed.
    fn empty(name: Ident) -> Self {
        Self {
            name,
            scope: CommandScope::Script,
            index: 0,
            opcode: 0,
            command_name: String::new(),
            owner: false,
            unimplemented: false,
            console_result: ConsoleResultKind::Silent,
            console_label: None,
            fields: Vec::new(),
        }
    }
}

/// One positional command argument.
pub(crate) struct Field {
    /// Struct field name.
    pub(crate) ident: Ident,

    /// Wire encoding kind.
    pub(crate) kind: ArgKind,

    /// Whether the field may be omitted from the trailing argument count.
    pub(crate) optional: bool,

    /// Value used when an optional field is omitted.
    pub(crate) default: Option<Expr>,
}

/// Argument encodings supported by the derive.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum ArgKind {
    /// One raw axis selector byte (`X`, `Y` or `Z`).
    Axis,

    /// One referenced-object operand.
    Reference,

    /// One weather form reference operand.
    Weather,

    /// One length-prefixed UTF-8 string operand.
    String,

    /// One numeric operand evaluated as `f64`.
    Number,

    /// One numeric operand truncated to `i32`.
    Integer,

    /// One raw two-byte actor-value index operand.
    ActorValue,
}

/// Presence flags tracked while parsing command attributes.
#[derive(Default)]
struct AttributeState {
    /// Whether `index = ...` appeared.
    index: bool,

    /// Whether `opcode = ...` appeared.
    opcode: bool,

    /// Whether `name = ...` appeared.
    name: bool,

    /// Whether `console` appeared.
    scope: bool,
}

/// Parses and validates one command struct.
pub(crate) fn parse(input: DeriveInput) -> syn::Result<Command> {
    let name = input.ident;
    let fields = named_fields(input.data, &name)?;
    let mut command = Command::empty(name);
    let mut state = AttributeState::default();

    for attr in &input.attrs {
        if attr.path().is_ident("command") {
            attr.parse_nested_meta(|meta| parse_command_attr(&meta, &mut command, &mut state))?;
        }
    }

    validate_command(&command, &state)?;
    command.fields = parse_fields(fields)?;
    validate_console_result(&command)?;

    Ok(command)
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

/// Validates required scope-specific metadata on a parsed command.
fn validate_command(command: &Command, state: &AttributeState) -> syn::Result<()> {
    if !state.name || command.command_name.trim().is_empty() {
        return Err(syn::Error::new(
            command.name.span(),
            "command needs #[command(name = \"...\")]",
        ));
    }

    match command.scope {
        CommandScope::Script if !state.index || state.opcode => Err(syn::Error::new(
            command.name.span(),
            "script command needs #[command(index = ...)] and no opcode",
        )),
        CommandScope::Console if !state.opcode || state.index => Err(syn::Error::new(
            command.name.span(),
            "console command needs #[command(console, opcode = ...)] and no index",
        )),
        CommandScope::Script | CommandScope::Console => validate_console_label(command),
    }
}

/// Rejects a static console label on a console-only command.
fn validate_console_label(command: &Command) -> syn::Result<()> {
    if command.console_label.is_some() && command.scope == CommandScope::Console {
        return Err(syn::Error::new(
            command.name.span(),
            "console_label applies only to script command results",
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

    Err(syn::Error::new(command.name.span(), message))
}

/// Parses fields in wire order and rejects a required field after an optional one.
fn parse_fields(fields: impl IntoIterator<Item = syn::Field>) -> syn::Result<Vec<Field>> {
    let mut parsed = Vec::new();
    let mut optional_seen = false;

    for field in fields {
        let span = field.span();
        let ident = field
            .ident
            .ok_or_else(|| syn::Error::new(span, "field needs a name"))?;
        let field = parse_field(&field.attrs, ident)?;

        if field.optional {
            optional_seen = true;
        } else if optional_seen {
            return Err(syn::Error::new(
                span,
                "required fields cannot follow optional fields",
            ));
        }

        parsed.push(field);
    }

    Ok(parsed)
}

/// Parses one command attribute entry.
fn parse_command_attr(
    meta: &ParseNestedMeta<'_>,
    command: &mut Command,
    state: &mut AttributeState,
) -> syn::Result<()> {
    if meta.path.is_ident("index") {
        parse_index(meta, command, state)?;
    } else if meta.path.is_ident("opcode") {
        command.opcode = parse_u16(meta)?;
        state.opcode = true;
    } else if meta.path.is_ident("console") {
        parse_console_scope(meta, command, state)?;
    } else if meta.path.is_ident("name") {
        command.command_name = meta.value()?.parse::<LitStr>()?.value();
        state.name = true;
    } else if meta.path.is_ident("owner") {
        command.owner = true;
    } else if meta.path.is_ident("unimplemented") {
        command.unimplemented = true;
    } else if meta.path.is_ident("console_result") {
        let value = meta.value()?.parse::<Ident>()?;
        command.console_result = parse_console_result(&value)?;
    } else if meta.path.is_ident("console_label") {
        command.console_label = Some(meta.value()?.parse::<LitStr>()?.value());
    } else {
        return Err(meta.error(
            "expected index, opcode, console, name, owner, unimplemented, console_result or console_label",
        ));
    }

    Ok(())
}

/// Parses one script command index after checking console scope.
fn parse_index(
    meta: &ParseNestedMeta<'_>,
    command: &mut Command,
    state: &mut AttributeState,
) -> syn::Result<()> {
    if state.scope && command.scope == CommandScope::Console {
        return Err(meta.error("console command uses opcode instead of index"));
    }

    command.index = parse_u16(meta)?;
    state.index = true;

    Ok(())
}

/// Switches one command definition to console scope.
fn parse_console_scope(
    meta: &ParseNestedMeta<'_>,
    command: &mut Command,
    state: &mut AttributeState,
) -> syn::Result<()> {
    if state.index {
        return Err(meta.error("console command uses opcode instead of index"));
    }

    command.scope = CommandScope::Console;
    state.scope = true;

    Ok(())
}

/// Parses one console result formatting kind.
fn parse_console_result(ident: &Ident) -> syn::Result<ConsoleResultKind> {
    match ident.to_string().as_str() {
        "silent" => Ok(ConsoleResultKind::Silent),
        "flag" => Ok(ConsoleResultKind::Flag),
        "integer" => Ok(ConsoleResultKind::Integer),
        "float" => Ok(ConsoleResultKind::Float),
        "actor_value" => Ok(ConsoleResultKind::ActorValue),
        "axis" => Ok(ConsoleResultKind::Axis),
        "mode" => Ok(ConsoleResultKind::Mode),
        "reference" => Ok(ConsoleResultKind::Reference),
        _ => Err(syn::Error::new(
            ident.span(),
            "expected silent, flag, integer, float, actor_value, axis, mode or reference",
        )),
    }
}

/// Parses a command u16 code, accepting decimal or hexadecimal literals.
fn parse_u16(meta: &ParseNestedMeta<'_>) -> syn::Result<u16> {
    let literal = meta.value()?.parse::<LitInt>()?;
    let text = literal.to_token_stream().to_string();
    let (radix, digits) = text
        .strip_prefix("0x")
        .or_else(|| text.strip_prefix("0X"))
        .map_or((10, text.as_str()), |digits| (16, digits));
    let digits = digits.replace('_', "");

    u16::from_str_radix(&digits, radix)
        .map_err(|_| syn::Error::new(literal.span(), "command code must fit in u16"))
}

/// Parses one field's `#[arg(...)]` attribute.
fn parse_field(attrs: &[Attribute], ident: Ident) -> syn::Result<Field> {
    let mut kind = None;
    let mut optional = false;
    let mut default = None;

    for attr in attrs {
        if attr.path().is_ident("arg") {
            attr.parse_nested_meta(|meta| {
                parse_arg_attr(&meta, &mut kind, &mut optional, &mut default)
            })?;
        }
    }

    let kind = kind.ok_or_else(|| {
        syn::Error::new(
            ident.span(),
            "field needs #[arg(axis|reference|weather|string|number|integer|actor_value)]",
        )
    })?;

    if optional && default.is_none() {
        return Err(syn::Error::new(
            ident.span(),
            "optional field needs default = ...",
        ));
    }

    if !optional && default.is_some() {
        return Err(syn::Error::new(ident.span(), "default requires optional"));
    }

    Ok(Field {
        ident,
        kind,
        optional,
        default,
    })
}

/// Applies one `#[arg(...)]` entry, rejecting unknown or duplicate kinds.
fn parse_arg_attr(
    meta: &ParseNestedMeta<'_>,
    kind: &mut Option<ArgKind>,
    optional: &mut bool,
    default: &mut Option<Expr>,
) -> syn::Result<()> {
    let next = match meta.path.get_ident().map(ToString::to_string).as_deref() {
        Some("axis") => Some(ArgKind::Axis),
        Some("reference") => Some(ArgKind::Reference),
        Some("weather") => Some(ArgKind::Weather),
        Some("string") => Some(ArgKind::String),
        Some("number") => Some(ArgKind::Number),
        Some("integer") => Some(ArgKind::Integer),
        Some("actor_value") => Some(ArgKind::ActorValue),
        _ => None,
    };

    if let Some(next) = next {
        if kind.replace(next).is_some() {
            return Err(meta.error("duplicate argument kind"));
        }

        return Ok(());
    }

    if meta.path.is_ident("optional") {
        *optional = true;

        return Ok(());
    }

    if meta.path.is_ident("default") {
        *default = Some(meta.value()?.parse()?);

        return Ok(());
    }

    Err(meta.error(
        "expected axis, reference, weather, string, number, integer, actor_value, optional or default",
    ))
}
