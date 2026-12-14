//! Field attributes and documentation parsing.

use syn::meta::ParseNestedMeta;
use syn::{Attribute, Expr, ExprLit, Ident, Lit, LitStr, Meta, Token};

use super::DefaultValue;

/// Temporary field attributes.
#[derive(Default)]
pub(crate) struct FieldConfig {
    /// Nested settings.
    pub(crate) section: bool,

    /// Short option.
    pub(crate) short: Option<Option<char>>,

    /// Bootstrap before the file.
    pub(crate) bootstrap: bool,

    /// Enum values.
    pub(crate) value_enum: bool,

    /// Bare-switch value.
    pub(crate) implicit: Option<Expr>,

    /// Required after merge.
    pub(crate) required: bool,

    /// Default expression.
    pub(crate) default: DefaultValue,

    /// Dedicated command-line option.
    pub(crate) cli: bool,

    /// Environment alias.
    pub(crate) env: bool,

    /// TOML file and `--set` support.
    pub(crate) config: bool,

    /// Human-readable default for documentation.
    pub(crate) default_text: Option<String>,
}

/// Parses one field attribute.
pub(crate) fn parse_field_attr(
    meta: &ParseNestedMeta<'_>,
    config: &mut FieldConfig,
    ident: &Ident,
) -> syn::Result<()> {
    if parse_flag(meta, config)? || parse_value(meta, config)? {
        return Ok(());
    }

    Err(meta.error(format!("unknown attribute for field '{ident}'")))
}

/// Parses boolean attributes; returns whether one matched.
fn parse_flag(meta: &ParseNestedMeta<'_>, config: &mut FieldConfig) -> syn::Result<bool> {
    if meta.path.is_ident("section") {
        config.section = true;
    } else if meta.path.is_ident("bootstrap") {
        config.bootstrap = true;
    } else if meta.path.is_ident("required") {
        config.required = true;
    } else if meta.path.is_ident("cli") {
        config.cli = true;
    } else if meta.path.is_ident("env") {
        config.env = true;
    } else if meta.path.is_ident("no_config") {
        config.config = false;
    } else if meta.path.is_ident("value_enum") {
        config.value_enum = true;
    } else {
        return Ok(false);
    }

    Ok(true)
}

/// Parses value attributes; returns whether one matched.
fn parse_value(meta: &ParseNestedMeta<'_>, config: &mut FieldConfig) -> syn::Result<bool> {
    if meta.path.is_ident("short") {
        config.short = Some(if meta.input.is_empty() || meta.input.peek(Token![,]) {
            None
        } else {
            Some(meta.value()?.parse::<syn::LitChar>()?.value())
        });
    } else if meta.path.is_ident("implicit") {
        config.implicit = Some(meta.value()?.parse()?);
    } else if meta.path.is_ident("default") {
        config.default = if meta.input.is_empty() || meta.input.peek(Token![,]) {
            DefaultValue::Default
        } else {
            DefaultValue::Expr {
                value: Box::new(meta.value()?.parse()?),
            }
        };
    } else if meta.path.is_ident("default_text") {
        config.default_text = Some(meta.value()?.parse::<LitStr>()?.value());
    } else {
        return Ok(false);
    }

    Ok(true)
}

/// Extracts and validates doc comments.
pub(crate) fn docs_for(attrs: &[Attribute], ident: &Ident, what: &str) -> syn::Result<Vec<String>> {
    let mut lines = Vec::new();

    for attr in attrs {
        if attr.path().is_ident("doc")
            && let Meta::NameValue(value) = &attr.meta
            && let Expr::Lit(ExprLit {
                lit: Lit::Str(text),
                ..
            }) = &value.value
        {
            lines.push(text.value().trim().to_string());
        }
    }

    let joined = lines.join(" ");
    let normalized = joined.trim_end_matches('.').trim().to_lowercase();
    let field_name = ident.to_string().replace('_', " ").to_lowercase();

    if normalized.is_empty() || normalized == field_name {
        return Err(syn::Error::new_spanned(
            ident,
            format!("{what} needs a description that explains what it controls"),
        ));
    }

    if joined.chars().count() < 12 {
        return Err(syn::Error::new_spanned(
            ident,
            format!("{what} description is too short"),
        ));
    }

    Ok(lines)
}
