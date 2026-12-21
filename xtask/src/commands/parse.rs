//! Parsing helpers for command definition attributes.

use syn::meta::ParseNestedMeta;
use syn::punctuated::Punctuated;
use syn::spanned::Spanned;
use syn::{Attribute, Expr, Ident, Item, Lit, Token};

use super::{
    CommandClassification, CommandLifecycle, CommandMetadata, CommandSpecification, CommandStatus,
    Definition, FIRST_FUNCTION, ParameterDescriptor, SourceLocation,
};

/// Parsed metadata fields from one declaration's `#[command(...)]` attributes.
pub(super) struct CommandAttribute {
    /// Shared command metadata parsed from the declaration.
    metadata: CommandMetadata,
}

/// Returns whether any derive attribute names `ObscriptCommand`.
pub(super) fn has_obscript_derive(attrs: &[Attribute]) -> bool {
    attrs.iter().any(|attr| {
        if !attr.path().is_ident("derive") {
            return false;
        }

        attr.parse_args_with(Punctuated::<syn::Path, Token![,]>::parse_terminated)
            .is_ok_and(|paths| {
                paths.iter().any(|path| {
                    path.segments
                        .last()
                        .is_some_and(|segment| segment.ident == "ObscriptCommand")
                })
            })
    })
}

/// Returns whether one item or module has a `cfg(test)` attribute.
pub(super) fn has_test_attribute(attrs: &[Attribute]) -> bool {
    attrs.iter().any(|attr| {
        attr.path().is_ident("cfg")
            && attr
                .meta
                .require_list()
                .is_ok_and(|list| list.tokens.to_string().contains("test"))
    })
}

/// Returns all attributes for one item.
pub(super) fn item_attrs(item: &Item) -> &[Attribute] {
    match item {
        Item::Const(item) => &item.attrs,
        Item::Enum(item) => &item.attrs,
        Item::ExternCrate(item) => &item.attrs,
        Item::Fn(item) => &item.attrs,
        Item::ForeignMod(item) => &item.attrs,
        Item::Impl(item) => &item.attrs,
        Item::Macro(item) => &item.attrs,
        Item::Mod(item) => &item.attrs,
        Item::Static(item) => &item.attrs,
        Item::Struct(item) => &item.attrs,
        Item::Trait(item) => &item.attrs,
        Item::TraitAlias(item) => &item.attrs,
        Item::Type(item) => &item.attrs,
        Item::Union(item) => &item.attrs,
        Item::Use(item) => &item.attrs,
        _ => &[],
    }
}

impl CommandAttribute {
    /// Parses all `#[command(...)]` attributes on one declaration.
    pub(super) fn parse(attrs: &[Attribute]) -> Result<Self, String> {
        let mut fields = RawCommandAttribute::default();

        for attr in attrs.iter().filter(|attr| attr.path().is_ident("command")) {
            attr.parse_nested_meta(|meta| apply_meta(&meta, &mut fields))
                .map_err(|error| error.to_string())?;
        }

        fields.finish()
    }
}

/// Mutable identity fields collected before validation.
#[derive(Default)]
struct RawCommandSpecification {
    /// Canonical command name.
    name: Option<String>,

    /// Explicit scope keyword.
    scope: Option<&'static str>,

    /// Relative script command index.
    index: Option<u16>,

    /// Retail absolute opcode.
    opcode: Option<u16>,

    /// Retail short alias.
    alias: String,

    /// Retail help description.
    description: String,

    /// Public documentation link.
    documentation: String,
}

impl RawCommandSpecification {
    /// Validates and resolves the canonical specification fields.
    fn resolve(self, scope: &'static str, opcode: u16) -> Result<CommandSpecification, String> {
        let name = self
            .name
            .ok_or_else(|| "command attribute needs name".to_string())?;

        Ok(CommandSpecification {
            name,
            scope,
            opcode,
            alias: self.alias,
            description: self.description,
            documentation: self.documentation,
        })
    }

    /// Resolves the absolute opcode from scope-specific code fields.
    fn resolve_opcode(&self, scope: &'static str) -> Result<u16, String> {
        if scope == "script" {
            let index = self
                .index
                .ok_or_else(|| "script command needs index".to_string())?;

            if self.opcode.is_some() {
                return Err("script command uses index instead of opcode".to_string());
            }

            return Ok(FIRST_FUNCTION + index);
        }

        let opcode = self
            .opcode
            .ok_or_else(|| format!("{scope} command needs opcode"))?;

        if self.index.is_some() {
            return Err(format!("{scope} command uses opcode instead of index"));
        }

        Ok(opcode)
    }

    /// Sets one non-script scope keyword, rejecting duplicate declarations.
    fn set_scope(&mut self, meta: &ParseNestedMeta<'_>, scope: &'static str) -> syn::Result<()> {
        if self.scope.is_some() {
            return Err(meta.error("command scope is already set"));
        }

        self.scope = Some(scope);

        Ok(())
    }
}

impl CommandLifecycle {
    /// Resolves the lifecycle classification label for one declaration scope.
    fn resolve_status(&self, scope: &'static str) -> Result<&'static str, String> {
        if scope == "parser" {
            if !self.unimplemented {
                return Err("parser keyword must be unimplemented".to_string());
            }

            if self.blocker.is_some() || self.unused {
                return Err("parser keyword cannot be blocked or unused".to_string());
            }

            return Ok("parser");
        }

        if !self.unimplemented {
            if self.blocker.is_some() || self.unused {
                return Err("blocked and unused commands must be unimplemented".to_string());
            }

            return Ok("implemented");
        }

        match (&self.blocker, self.unused) {
            (Some(_), false) => Ok("blocked"),
            (None, true) => Ok("unused"),
            (Some(_), true) => Err("command cannot be both blocked and unused".to_string()),
            (None, false) => Err("unimplemented command needs blocked = ... or unused".to_string()),
        }
    }
}

/// Mutable command attribute fields before validation.
#[derive(Default)]
struct RawCommandAttribute {
    /// Identity and registration fields.
    specification: RawCommandSpecification,

    /// Lifecycle and fallback metadata fields.
    lifecycle: CommandLifecycle,
}

impl RawCommandAttribute {
    /// Validates scope-specific fields and builds the parsed attribute.
    fn finish(self) -> Result<CommandAttribute, String> {
        let scope = self.specification.scope.unwrap_or("script");
        let opcode = self.specification.resolve_opcode(scope)?;
        let status = self.lifecycle.resolve_status(scope)?;
        let specification = self.specification.resolve(scope, opcode)?;
        let classification = CommandClassification {
            status: CommandStatus { label: status },
            lifecycle: self.lifecycle,
        };

        Ok(CommandAttribute {
            metadata: CommandMetadata {
                specification,
                classification,
            },
        })
    }
}

/// Applies one meta entry from a command attribute.
fn apply_meta(meta: &ParseNestedMeta<'_>, fields: &mut RawCommandAttribute) -> syn::Result<()> {
    if meta.path.is_ident("name") {
        fields.specification.name = Some(meta.value()?.parse::<syn::LitStr>()?.value());
    } else if meta.path.is_ident("console") {
        fields.specification.set_scope(meta, "console")?;
    } else if meta.path.is_ident("parser") {
        fields.specification.set_scope(meta, "parser")?;
    } else if meta.path.is_ident("index") {
        fields.specification.index = Some(parse_u16(meta)?);
    } else if meta.path.is_ident("opcode") {
        fields.specification.opcode = Some(parse_u16(meta)?);
    } else if meta.path.is_ident("alias") {
        fields.specification.alias = meta.value()?.parse::<syn::LitStr>()?.value();
    } else if meta.path.is_ident("description") {
        fields.specification.description = meta.value()?.parse::<syn::LitStr>()?.value();
    } else if meta.path.is_ident("docs") {
        fields.specification.documentation = meta.value()?.parse::<syn::LitStr>()?.value();
    } else if meta.path.is_ident("audit") {
        fields.lifecycle.audit = meta.value()?.parse::<syn::LitStr>()?.value();
    } else if meta.path.is_ident("owner") {
        fields.lifecycle.owner = true;
    } else if meta.path.is_ident("unimplemented") {
        fields.lifecycle.unimplemented = true;
    } else if meta.path.is_ident("blocked") {
        let blocker = meta.value()?.parse::<Ident>()?;

        fields.lifecycle.blocker = Some(blocker.to_string());
    } else if meta.path.is_ident("unused") {
        fields.lifecycle.unused = true;
    } else if meta.path.is_ident("parameters") {
        fields.lifecycle.parameters = parse_parameters(meta)?;
        fields.lifecycle.has_parameters = true;
    } else if meta.path.is_ident("console_result") || meta.path.is_ident("console_label") {
        let _: Expr = meta.value()?.parse()?;
    }

    Ok(())
}

/// Parses an array of `(type_id, optional, "label")` parameter descriptors.
fn parse_parameters(meta: &ParseNestedMeta<'_>) -> syn::Result<Vec<ParameterDescriptor>> {
    let value = meta.value()?.parse::<Expr>()?;
    let Expr::Array(items) = value else {
        return Err(syn::Error::new(
            value.span(),
            "parameters attribute requires an array of tuples",
        ));
    };
    let mut result = Vec::with_capacity(items.elems.len());

    for item in items.elems {
        result.push(parse_parameter(item)?);
    }

    Ok(result)
}

/// Parses one `(type_id, optional, "label")` tuple.
fn parse_parameter(item: Expr) -> syn::Result<ParameterDescriptor> {
    let span = item.span();
    let Expr::Tuple(tuple) = item else {
        return Err(syn::Error::new(span, "each parameter must be a tuple"));
    };

    if tuple.elems.len() != 3 {
        return Err(syn::Error::new(
            span,
            "each parameter needs a code, flag and caption",
        ));
    }

    let mut parts = tuple.elems.into_iter();
    let Some(code) = parts.next() else {
        return Err(syn::Error::new(span, "missing parameter code"));
    };
    let Some(flag) = parts.next() else {
        return Err(syn::Error::new(span, "missing parameter flag"));
    };
    let Some(caption) = parts.next() else {
        return Err(syn::Error::new(span, "missing parameter caption"));
    };

    Ok(ParameterDescriptor {
        code: parse_u16_literal(code, "parameter code")?,
        may_omit: parse_flag_literal(flag)?,
        caption: parse_text_literal(caption)?,
    })
}

/// Extracts one literal from an expression.
fn parse_literal(expr: Expr) -> syn::Result<Lit> {
    let Expr::Lit(value) = expr else {
        return Err(syn::Error::new(expr.span(), "expected literal value"));
    };

    Ok(value.lit)
}

/// Parses an integer literal that must fit in a `u16`.
fn parse_u16_literal(expr: Expr, subject: &str) -> syn::Result<u16> {
    let literal = match parse_literal(expr)? {
        Lit::Int(literal) => literal,
        other => return Err(syn::Error::new(other.span(), "expected integer literal")),
    };
    let text = literal.to_string();
    let suffix = literal.suffix();
    let unsigned = text.strip_suffix(suffix).unwrap_or(&text);
    let (radix, digits) = unsigned
        .strip_prefix("0x")
        .or_else(|| unsigned.strip_prefix("0X"))
        .map_or((10, unsigned), |digits| (16, digits));

    u16::from_str_radix(digits, radix)
        .map_err(|_| syn::Error::new(literal.span(), format!("{subject} must fit in u16")))
}

/// Parses a boolean or numeric flag literal.
fn parse_flag_literal(expr: Expr) -> syn::Result<bool> {
    match parse_literal(expr)? {
        Lit::Bool(flag) => Ok(flag.value),
        Lit::Int(number) => match number.base10_digits() {
            "0" => Ok(false),
            "1" => Ok(true),
            _ => Err(syn::Error::new(number.span(), "expected flag literal")),
        },
        other => Err(syn::Error::new(other.span(), "expected flag literal")),
    }
}

/// Returns the UTF-8 contents of one literal string expression.
fn parse_text_literal(expr: Expr) -> syn::Result<String> {
    match parse_literal(expr)? {
        Lit::Str(value) => Ok(value.value()),
        other => Err(syn::Error::new(other.span(), "expected string literal")),
    }
}

/// Parses one integer literal command code.
fn parse_u16(meta: &ParseNestedMeta<'_>) -> syn::Result<u16> {
    let expr: Expr = meta.value()?.parse()?;

    parse_u16_literal(expr, "command code")
}

impl CommandAttribute {
    /// Converts this parsed declaration into one scan record.
    pub(super) fn into_definition(self, path: String, line: usize) -> Definition {
        Definition {
            metadata: self.metadata,
            location: SourceLocation::new(path, line),
        }
    }
}
