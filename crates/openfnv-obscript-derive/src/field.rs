//! Parsing of command argument fields.

use std::ops::{Deref, DerefMut};

use syn::meta::ParseNestedMeta;
use syn::spanned::Spanned;
use syn::{Attribute, Expr, Ident, Type};

use crate::model::Command;

/// Name, declared type and optionality of one positional command argument.
pub(crate) struct FieldShape {
    /// Struct field name.
    pub(crate) ident: Ident,

    /// Declared Rust field type.
    pub(crate) ty: Type,

    /// Whether the field may be omitted from the trailing argument count.
    pub(crate) optional: bool,
}

/// One positional command argument.
pub(crate) struct Field {
    /// Field name, type and optionality.
    pub(crate) shape: FieldShape,

    /// Wire encoding kind.
    pub(crate) kind: ArgKind,

    /// Value used when an optional field is omitted.
    pub(crate) default: Option<Expr>,
}

impl Deref for Field {
    type Target = FieldShape;

    fn deref(&self) -> &Self::Target {
        &self.shape
    }
}

impl DerefMut for Field {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.shape
    }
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

    /// One raw unsigned 16-bit operand.
    Short,

    /// Nested argument record decoded through the composite-arguments trait.
    Composite,
}

impl Command {
    /// Parses fields in wire order and rejects a required field after an optional one.
    pub(crate) fn parse_fields(
        &mut self,
        fields: impl IntoIterator<Item = syn::Field>,
    ) -> syn::Result<()> {
        let mut parsed = Vec::new();
        let mut optional_seen = false;

        for field in fields {
            let span = field.span();
            let ident = field
                .ident
                .ok_or_else(|| syn::Error::new(span, "field needs a name"))?;
            let ty = field.ty.clone();
            let field = parse_field(&field.attrs, ident, ty)?;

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

        self.fields = parsed;

        Ok(())
    }
}

/// Parses one field's `#[arg(...)]` attribute.
fn parse_field(attrs: &[Attribute], ident: Ident, ty: Type) -> syn::Result<Field> {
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
            "field needs #[arg(axis|reference|weather|string|number|integer|actor_value|short|composite)]",
        )
    })?;

    if kind == ArgKind::Composite && (optional || default.is_some()) {
        return Err(syn::Error::new(
            ident.span(),
            "composite field cannot be optional or have a default",
        ));
    }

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
        shape: FieldShape {
            ident,
            ty,
            optional,
        },
        kind,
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
        Some("short") => Some(ArgKind::Short),
        Some("composite") => Some(ArgKind::Composite),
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
        "expected axis, reference, weather, string, number, integer, actor_value, short, composite, optional or default",
    ))
}
