//! Parsing of command metadata and argument fields.

use quote::ToTokens;
use syn::meta::ParseNestedMeta;
use syn::spanned::Spanned;
use syn::{Attribute, DeriveInput, Expr, Fields, Ident, LitInt, LitStr};

/// One command definition parsed from a derive input.
pub(crate) struct Command {
    /// Struct name receiving the generated implementation.
    pub(crate) name: Ident,

    /// Relative gameplay function index.
    pub(crate) index: u16,

    /// Canonical command name used by registry diagnostics.
    pub(crate) command_name: String,

    /// Whether execution requires an owning reference.
    pub(crate) owner: bool,

    /// Argument fields in wire order.
    pub(crate) fields: Vec<Field>,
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

    /// One length-prefixed UTF-8 string operand.
    String,

    /// One numeric operand evaluated as `f64`.
    Number,

    /// One numeric operand truncated to `i32`.
    Integer,

    /// One raw two-byte actor-value index operand.
    ActorValue,
}

/// Parses and validates one command struct.
pub(crate) fn parse(input: DeriveInput) -> syn::Result<Command> {
    let DeriveInput {
        ident, attrs, data, ..
    } = input;
    let syn::Data::Struct(data) = data else {
        return Err(syn::Error::new(
            ident.span(),
            "command must be a named-field struct",
        ));
    };
    let Fields::Named(fields) = data.fields else {
        return Err(syn::Error::new(
            ident.span(),
            "command must be a named-field struct",
        ));
    };
    let mut command = Command {
        name: ident,
        index: 0,
        command_name: String::new(),
        owner: false,
        fields: Vec::new(),
    };
    let mut seen_index = false;
    let mut seen_name = false;

    for attr in &attrs {
        if attr.path().is_ident("command") {
            attr.parse_nested_meta(|meta| {
                parse_command_attr(&meta, &mut command, &mut seen_index, &mut seen_name)
            })?;
        }
    }

    if !seen_index || !seen_name || command.command_name.trim().is_empty() {
        return Err(syn::Error::new(
            command.name.span(),
            "command needs #[command(index = ..., name = \"...\")]",
        ));
    }

    command.fields = parse_fields(fields.named)?;

    Ok(command)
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
    seen_index: &mut bool,
    seen_name: &mut bool,
) -> syn::Result<()> {
    if meta.path.is_ident("index") {
        command.index = parse_index(meta)?;
        *seen_index = true;

        return Ok(());
    }

    if meta.path.is_ident("name") {
        command.command_name = meta.value()?.parse::<LitStr>()?.value();
        *seen_name = true;

        return Ok(());
    }

    if meta.path.is_ident("owner") {
        command.owner = true;

        return Ok(());
    }

    Err(meta.error("expected index, name or owner"))
}

/// Parses the command's u16 index, accepting decimal or hexadecimal literals.
fn parse_index(meta: &ParseNestedMeta<'_>) -> syn::Result<u16> {
    let literal = meta.value()?.parse::<LitInt>()?;
    let text = literal.to_token_stream().to_string();
    let (radix, digits) = text
        .strip_prefix("0x")
        .or_else(|| text.strip_prefix("0X"))
        .map_or((10, text.as_str()), |digits| (16, digits));
    let digits = digits.replace('_', "");

    u16::from_str_radix(&digits, radix)
        .map_err(|_| syn::Error::new(literal.span(), "command index must fit in u16"))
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
            "field needs #[arg(axis|reference|string|number|integer|actor_value)]",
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
    let next = if meta.path.is_ident("axis") {
        Some(ArgKind::Axis)
    } else if meta.path.is_ident("reference") {
        Some(ArgKind::Reference)
    } else if meta.path.is_ident("string") {
        Some(ArgKind::String)
    } else if meta.path.is_ident("number") {
        Some(ArgKind::Number)
    } else if meta.path.is_ident("integer") {
        Some(ArgKind::Integer)
    } else if meta.path.is_ident("actor_value") {
        Some(ArgKind::ActorValue)
    } else {
        None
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
        "expected axis, reference, string, number, integer, actor_value, optional or default",
    ))
}
