//! Parsing helpers for command definition attributes.

use syn::meta::ParseNestedMeta;
use syn::punctuated::Punctuated;
use syn::spanned::Spanned;
use syn::{Attribute, Expr, Ident, Item, Lit, Token};

use super::{Definition, FIRST_FUNCTION, ParameterDescriptor};

/// Parsed metadata fields from one declaration's `#[command(...)]` attributes.
pub(super) struct CommandAttribute {
    /// Canonical command name.
    pub(super) name: String,

    /// Command scope: `console`, `script` or `parser`.
    pub(super) scope: &'static str,

    /// Expected retail opcode.
    pub(super) opcode: u16,

    /// Retail short alias, or an empty string when absent.
    pub(super) alias: String,

    /// Retail help description, possibly empty.
    pub(super) description: String,

    /// Public documentation link.
    pub(super) documentation: String,

    /// Audit status string.
    pub(super) status: &'static str,

    /// Prerequisite subsystem for blocked rows.
    pub(super) blocker: Option<String>,

    /// Owning and test audit paths separated by `;`.
    pub(super) audit: String,

    /// Whether the definition explicitly requires an owning reference.
    pub(super) owner: bool,

    /// Whether the definition is declared as not implemented yet.
    pub(super) unimplemented: bool,

    /// Fallback parameter descriptors for non-runnable declarations.
    pub(super) parameters: Vec<ParameterDescriptor>,

    /// Whether the declaration carried a `parameters` attribute.
    pub(super) has_parameters: bool,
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

/// Mutable command attribute fields before validation.
#[derive(Default)]
struct RawCommandAttribute {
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

    /// Owning and test audit paths.
    audit: String,

    /// Whether the definition requires an owning reference.
    owner: bool,

    /// Whether the definition is non-runnable.
    unimplemented: bool,

    /// Blocked prerequisite identifier.
    blocker: Option<String>,

    /// Whether the declaration is unused.
    unused: bool,

    /// Fallback parameter descriptors.
    parameters: Vec<ParameterDescriptor>,

    /// Whether `parameters` was explicitly supplied.
    has_parameters: bool,
}

/// Lifecycle classification and non-runnable markers for one declaration.
struct ResolvedStatus {
    /// Classification string: `implemented`, `blocked`, `unused` or `parser`.
    status: &'static str,

    /// Prerequisite subsystem identifier for a blocked declaration.
    blocker: Option<String>,

    /// Whether the declaration is non-runnable and has no handler.
    unimplemented: bool,
}

impl RawCommandAttribute {
    /// Validates scope-specific fields and builds the parsed attribute.
    fn finish(self) -> Result<CommandAttribute, String> {
        let name = self
            .name
            .as_deref()
            .ok_or_else(|| "command attribute needs name".to_string())?
            .to_string();
        let scope = self.scope.unwrap_or("script");
        let opcode = resolve_opcode(&self, scope)?;
        let resolved = self.resolve_status(scope)?;

        Ok(CommandAttribute {
            name,
            scope,
            opcode,
            alias: self.alias,
            description: self.description,
            documentation: self.documentation,
            status: resolved.status,
            blocker: resolved.blocker,
            audit: self.audit,
            owner: self.owner,
            unimplemented: resolved.unimplemented,
            parameters: self.parameters,
            has_parameters: self.has_parameters,
        })
    }

    /// Resolves the non-runnable status and blocker marker.
    fn resolve_status(&self, scope: &'static str) -> Result<ResolvedStatus, String> {
        if scope == "parser" {
            if !self.unimplemented {
                return Err("parser keyword must be unimplemented".to_string());
            }

            if self.blocker.is_some() || self.unused {
                return Err("parser keyword cannot be blocked or unused".to_string());
            }

            return Ok(ResolvedStatus {
                status: "parser",
                blocker: None,
                unimplemented: true,
            });
        }

        if !self.unimplemented {
            if self.blocker.is_some() || self.unused {
                return Err("blocked and unused commands must be unimplemented".to_string());
            }

            return Ok(ResolvedStatus {
                status: "implemented",
                blocker: None,
                unimplemented: false,
            });
        }

        match (&self.blocker, self.unused) {
            (Some(blocker), false) => Ok(ResolvedStatus {
                status: "blocked",
                blocker: Some(blocker.clone()),
                unimplemented: true,
            }),
            (None, true) => Ok(ResolvedStatus {
                status: "unused",
                blocker: None,
                unimplemented: true,
            }),
            (Some(_), true) => Err("command cannot be both blocked and unused".to_string()),
            (None, false) => Err("unimplemented command needs blocked = ... or unused".to_string()),
        }
    }
}

/// Resolves the absolute opcode from scope-specific code fields.
fn resolve_opcode(fields: &RawCommandAttribute, scope: &'static str) -> Result<u16, String> {
    if scope == "script" {
        let index = fields
            .index
            .ok_or_else(|| "script command needs index".to_string())?;

        if fields.opcode.is_some() {
            return Err("script command uses index instead of opcode".to_string());
        }

        return Ok(FIRST_FUNCTION + index);
    }

    let opcode = fields
        .opcode
        .ok_or_else(|| format!("{scope} command needs opcode"))?;

    if fields.index.is_some() {
        return Err(format!("{scope} command uses opcode instead of index"));
    }

    Ok(opcode)
}

/// Applies one meta entry from a command attribute.
fn apply_meta(meta: &ParseNestedMeta<'_>, fields: &mut RawCommandAttribute) -> syn::Result<()> {
    if meta.path.is_ident("name") {
        fields.name = Some(meta.value()?.parse::<syn::LitStr>()?.value());
    } else if meta.path.is_ident("console") {
        set_scope(meta, fields, "console")?;
    } else if meta.path.is_ident("parser") {
        set_scope(meta, fields, "parser")?;
    } else if meta.path.is_ident("index") {
        fields.index = Some(parse_u16(meta)?);
    } else if meta.path.is_ident("opcode") {
        fields.opcode = Some(parse_u16(meta)?);
    } else if meta.path.is_ident("alias") {
        fields.alias = meta.value()?.parse::<syn::LitStr>()?.value();
    } else if meta.path.is_ident("description") {
        fields.description = meta.value()?.parse::<syn::LitStr>()?.value();
    } else if meta.path.is_ident("docs") {
        fields.documentation = meta.value()?.parse::<syn::LitStr>()?.value();
    } else if meta.path.is_ident("audit") {
        fields.audit = meta.value()?.parse::<syn::LitStr>()?.value();
    } else if meta.path.is_ident("owner") {
        fields.owner = true;
    } else if meta.path.is_ident("unimplemented") {
        fields.unimplemented = true;
    } else if meta.path.is_ident("blocked") {
        let blocker = meta.value()?.parse::<Ident>()?;

        fields.blocker = Some(blocker.to_string());
    } else if meta.path.is_ident("unused") {
        fields.unused = true;
    } else if meta.path.is_ident("parameters") {
        fields.parameters = parse_parameters(meta)?;
        fields.has_parameters = true;
    } else if meta.path.is_ident("console_result") || meta.path.is_ident("console_label") {
        let _: Expr = meta.value()?.parse()?;
    }

    Ok(())
}

/// Sets one non-script scope keyword.
fn set_scope(
    meta: &ParseNestedMeta<'_>,
    fields: &mut RawCommandAttribute,
    scope: &'static str,
) -> syn::Result<()> {
    if fields.scope.is_some() {
        return Err(meta.error("command scope is already set"));
    }

    fields.scope = Some(scope);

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
            name: self.name,
            scope: self.scope,
            opcode: self.opcode,
            alias: self.alias,
            description: self.description,
            documentation: self.documentation,
            status: self.status,
            blocker: self.blocker,
            audit: self.audit,
            owner: self.owner,
            unimplemented: self.unimplemented,
            parameters: self.parameters,
            has_parameters: self.has_parameters,
            path,
            line,
        }
    }
}
