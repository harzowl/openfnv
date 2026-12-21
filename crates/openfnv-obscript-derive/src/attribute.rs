//! Parsing of `#[command(...)]` metadata attributes.

use quote::ToTokens;
use syn::meta::ParseNestedMeta;
use syn::spanned::Spanned;
use syn::{Expr, Ident, LitInt, LitStr};

use crate::model::{Command, CommandScope, CommandStatus, ConsoleResultKind, ParameterDescriptor};

/// Parsed presence and non-runnable state tracked across command attributes.
#[derive(Default)]
pub(crate) struct AttributeState {
    /// Whether `index = ...` appeared.
    pub(crate) index: bool,

    /// Whether `opcode = ...` appeared.
    pub(crate) opcode: bool,

    /// Whether `name = ...` appeared.
    pub(crate) name: bool,

    /// Whether a scope keyword appeared.
    pub(crate) scope: bool,

    /// Whether `parameters = [...]` appeared.
    pub(crate) parameters: bool,

    /// Whether `console_result = ...` appeared.
    pub(crate) console_result: bool,

    /// Whether `blocked = ...` appeared.
    pub(crate) blocked: bool,

    /// Whether `unused` appeared.
    pub(crate) unused: bool,
}

impl Command {
    /// Resolves and validates the audit status for this parsed command.
    pub(crate) fn resolve_status(&self, state: &AttributeState) -> syn::Result<CommandStatus> {
        if self.scope == CommandScope::Parser {
            return self.resolve_parser_status(state);
        }

        if self.flags.unimplemented {
            return self.resolve_non_runnable_status(state);
        }

        if state.blocked || state.unused {
            return Err(syn::Error::new(
                self.identity.name.span(),
                "blocked and unused commands must be unimplemented",
            ));
        }

        Ok(CommandStatus::Implemented)
    }

    /// Validates one parser keyword declaration.
    fn resolve_parser_status(&self, state: &AttributeState) -> syn::Result<CommandStatus> {
        if !self.flags.unimplemented {
            return Err(syn::Error::new(
                self.identity.name.span(),
                "parser keyword must be unimplemented",
            ));
        }

        if state.blocked || state.unused {
            return Err(syn::Error::new(
                self.identity.name.span(),
                "parser keyword cannot be blocked or unused",
            ));
        }

        Ok(CommandStatus::Parser)
    }

    /// Validates one blocked or unused declaration.
    fn resolve_non_runnable_status(&self, state: &AttributeState) -> syn::Result<CommandStatus> {
        match (state.blocked, state.unused) {
            (true, false) => Ok(CommandStatus::Blocked),
            (false, true) => Ok(CommandStatus::Unused),
            (true, true) => Err(syn::Error::new(
                self.identity.name.span(),
                "command cannot be both blocked and unused",
            )),
            (false, false) => Err(syn::Error::new(
                self.identity.name.span(),
                "unimplemented command needs blocked = ... or unused",
            )),
        }
    }
}

/// Parses one string-valued header or text metadata attribute.
fn parse_text_attr(
    meta: &ParseNestedMeta<'_>,
    command: &mut Command,
    state: &mut AttributeState,
) -> syn::Result<bool> {
    if meta.path.is_ident("name") {
        command.identity.command_name = meta.value()?.parse::<LitStr>()?.value();
        state.name = true;
    } else if meta.path.is_ident("alias") {
        command.text.alias = meta.value()?.parse::<LitStr>()?.value();
    } else if meta.path.is_ident("description") {
        command.text.description = meta.value()?.parse::<LitStr>()?.value();
    } else if meta.path.is_ident("docs") {
        command.text.documentation = meta.value()?.parse::<LitStr>()?.value();
    } else if meta.path.is_ident("audit") {
        command.text.audit = meta.value()?.parse::<LitStr>()?.value();
    } else {
        return Ok(false);
    }

    Ok(true)
}

/// Parses one command attribute entry.
pub(crate) fn parse_command_attr(
    meta: &ParseNestedMeta<'_>,
    command: &mut Command,
    state: &mut AttributeState,
) -> syn::Result<()> {
    if meta.path.is_ident("index") {
        parse_index(meta, command, state)?;
    } else if meta.path.is_ident("opcode") {
        command.identity.opcode = parse_u16(meta)?;
        state.opcode = true;
    } else if meta.path.is_ident("console") {
        set_scope(meta, command, state, CommandScope::Console)?;
    } else if meta.path.is_ident("parser") {
        set_scope(meta, command, state, CommandScope::Parser)?;
    } else if parse_text_attr(meta, command, state)? {
        return Ok(());
    } else if meta.path.is_ident("owner") {
        command.flags.owner = true;
    } else if meta.path.is_ident("unimplemented") {
        command.flags.unimplemented = true;
    } else if meta.path.is_ident("blocked") {
        let ident = meta.value()?.parse::<Ident>()?;

        command.blocker = Some(parse_blocker(&ident)?);
        state.blocked = true;
    } else if meta.path.is_ident("unused") {
        state.unused = true;
    } else if meta.path.is_ident("parameters") {
        command.parameters = parse_parameters(meta)?;
        state.parameters = true;
    } else if meta.path.is_ident("console_result") {
        let value = meta.value()?.parse::<Ident>()?;
        command.console_result = parse_console_result(&value)?;
        state.console_result = true;
    } else if meta.path.is_ident("console_label") {
        command.console_label = Some(meta.value()?.parse::<LitStr>()?.value());
    } else {
        return Err(meta.error(
            "expected index, opcode, console, parser, name, alias, description, docs, audit, owner, unimplemented, blocked, unused, parameters, console_result or console_label",
        ));
    }

    Ok(())
}

/// Parses one script command index after checking scope compatibility.
fn parse_index(
    meta: &ParseNestedMeta<'_>,
    command: &mut Command,
    state: &mut AttributeState,
) -> syn::Result<()> {
    if state.scope && command.scope != CommandScope::Script {
        return Err(meta.error("console and parser commands use opcode instead of index"));
    }

    command.identity.index = parse_u16(meta)?;
    state.index = true;

    Ok(())
}

/// Switches one command definition to a non-script scope.
fn set_scope(
    meta: &ParseNestedMeta<'_>,
    command: &mut Command,
    state: &mut AttributeState,
    scope: CommandScope,
) -> syn::Result<()> {
    if state.index {
        return Err(meta.error("console and parser commands use opcode instead of index"));
    }

    if state.scope {
        return Err(meta.error("command scope is already set"));
    }

    command.scope = scope;
    state.scope = true;

    Ok(())
}

/// Parses one blocker identifier, rejecting non-snake_case and unknown subsystem names.
fn parse_blocker(ident: &Ident) -> syn::Result<String> {
    let value = ident.to_string();

    if value.is_empty()
        || !value
            .chars()
            .all(|character| character.is_ascii_lowercase() || character == '_')
    {
        return Err(syn::Error::new(
            ident.span(),
            "blocker must be a snake_case subsystem identifier",
        ));
    }

    if !crate::blockers::is_known_blocker(&value) {
        return Err(syn::Error::new(
            ident.span(),
            format!("expected {}", expected_blockers()),
        ));
    }

    Ok(value)
}

/// Formats the accepted blocker identifiers for a diagnostic message.
fn expected_blockers() -> String {
    let names = crate::blockers::BLOCKER_NAMES;
    let Some((last, leading)) = names.split_last() else {
        return String::new();
    };

    if leading.is_empty() {
        return (*last).to_string();
    }

    format!("{} or {last}", leading.join(", "))
}

/// Parses fallback parameter descriptors from an array of `(type_id, optional, label)` tuples.
fn parse_parameters(meta: &ParseNestedMeta<'_>) -> syn::Result<Vec<ParameterDescriptor>> {
    let expr: Expr = meta.value()?.parse()?;
    let Expr::Array(array) = expr else {
        return Err(syn::Error::new(
            expr.span(),
            "parameters must be an array of (type_id, optional, \"label\") tuples",
        ));
    };
    let mut parameters = Vec::with_capacity(array.elems.len());

    for element in array.elems {
        parameters.push(parse_parameter(element)?);
    }

    Ok(parameters)
}

/// Parses one `(type_id, optional, "label")` fallback parameter tuple.
fn parse_parameter(expr: Expr) -> syn::Result<ParameterDescriptor> {
    let span = expr.span();
    let Expr::Tuple(tuple) = expr else {
        return Err(syn::Error::new(
            span,
            "parameter descriptor must be a (type_id, optional, \"label\") tuple",
        ));
    };

    if tuple.elems.len() != 3 {
        return Err(syn::Error::new(
            span,
            "parameter descriptor needs three fields",
        ));
    }

    let mut elements = tuple.elems.into_iter();
    let Some(type_expr) = elements.next() else {
        return Err(syn::Error::new(span, "parameter descriptor needs type_id"));
    };
    let Some(optional_expr) = elements.next() else {
        return Err(syn::Error::new(span, "parameter descriptor needs optional"));
    };
    let Some(label_expr) = elements.next() else {
        return Err(syn::Error::new(span, "parameter descriptor needs label"));
    };

    Ok(ParameterDescriptor {
        type_id: parse_u16_expr(type_expr)?,
        optional: parse_bool(optional_expr)?,
        label: parse_string(label_expr)?,
    })
}

/// Parses one integer expression fitting in `u16`.
fn parse_u16_expr(expr: Expr) -> syn::Result<u16> {
    let Expr::Lit(literal) = expr else {
        return Err(syn::Error::new(expr.span(), "expected integer literal"));
    };
    let syn::Lit::Int(literal) = literal.lit else {
        return Err(syn::Error::new(literal.span(), "expected integer literal"));
    };

    parse_lit_u16(&literal)
}

/// Parses one optional flag literal: `true`, `false`, `1` or `0`.
fn parse_bool(expr: Expr) -> syn::Result<bool> {
    let Expr::Lit(literal) = expr else {
        return Err(syn::Error::new(expr.span(), "expected true, false, 1 or 0"));
    };

    match literal.lit {
        syn::Lit::Bool(value) => Ok(value.value),
        syn::Lit::Int(value) => match value.base10_parse::<u8>() {
            Ok(1) => Ok(true),
            Ok(0) => Ok(false),
            _ => Err(syn::Error::new(
                value.span(),
                "expected true, false, 1 or 0",
            )),
        },
        other => Err(syn::Error::new(
            other.span(),
            "expected true, false, 1 or 0",
        )),
    }
}

/// Parses one string literal.
fn parse_string(expr: Expr) -> syn::Result<String> {
    let Expr::Lit(literal) = expr else {
        return Err(syn::Error::new(expr.span(), "expected string literal"));
    };
    let syn::Lit::Str(literal) = literal.lit else {
        return Err(syn::Error::new(literal.span(), "expected string literal"));
    };

    Ok(literal.value())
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

    parse_lit_u16_text(&literal, text)
}

/// Parses one integer token into `u16`.
fn parse_lit_u16(literal: &LitInt) -> syn::Result<u16> {
    parse_lit_u16_text(literal, literal.to_token_stream().to_string())
}

/// Parses integer token text into `u16`.
fn parse_lit_u16_text(literal: &LitInt, text: String) -> syn::Result<u16> {
    let (radix, digits) = text
        .strip_prefix("0x")
        .or_else(|| text.strip_prefix("0X"))
        .map_or((10, text.as_str()), |digits| (16, digits));
    let digits = digits.replace('_', "");

    u16::from_str_radix(&digits, radix)
        .map_err(|_| syn::Error::new(literal.span(), "command code must fit in u16"))
}
