//! Parsing helpers for command definition attributes.

use syn::meta::ParseNestedMeta;
use syn::punctuated::Punctuated;
use syn::spanned::Spanned;
use syn::{Attribute, Expr, ExprLit, Item, Lit, Token};

use super::FIRST_FUNCTION;

/// Parsed metadata fields from one `#[command(...)]` attribute.
pub(super) struct CommandAttribute {
    /// Canonical command name.
    pub(super) name: String,

    /// Retail table scope: `console` or `script`.
    pub(super) scope: &'static str,

    /// Expected retail opcode.
    pub(super) opcode: u16,

    /// Whether the definition explicitly requires an owning reference.
    pub(super) owner: bool,

    /// Whether the definition is declared as not implemented yet.
    pub(super) unimplemented: bool,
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

/// Parses name, scope, opcode, owner and unimplemented state from `#[command(...)]`.
pub(super) fn parse_command_attribute(attr: &Attribute) -> Result<CommandAttribute, String> {
    let mut fields = RawCommandAttribute::default();

    attr.parse_nested_meta(|meta| apply_meta(&meta, &mut fields))
        .map_err(|error| error.to_string())?;

    fields.finish()
}

/// Mutable command attribute fields before validation.
#[derive(Default)]
struct RawCommandAttribute {
    /// Canonical command name.
    name: Option<String>,

    /// Whether `console` appeared.
    console: bool,

    /// Relative script command index.
    index: Option<u16>,

    /// Retail console opcode.
    opcode: Option<u16>,

    /// Whether the definition requires an owning reference.
    owner: bool,

    /// Whether the definition is non-runnable.
    unimplemented: bool,
}

impl RawCommandAttribute {
    /// Validates scope-specific fields and builds the parsed attribute.
    fn finish(self) -> Result<CommandAttribute, String> {
        let name = self
            .name
            .ok_or_else(|| "command attribute needs name".to_string())?;

        if self.console {
            let opcode = self
                .opcode
                .ok_or_else(|| "console command needs opcode".to_string())?;

            return Ok(CommandAttribute {
                name,
                scope: "console",
                opcode,
                owner: self.owner,
                unimplemented: self.unimplemented,
            });
        }

        let index = self
            .index
            .ok_or_else(|| "script command needs index".to_string())?;

        Ok(CommandAttribute {
            name,
            scope: "script",
            opcode: FIRST_FUNCTION + index,
            owner: self.owner,
            unimplemented: self.unimplemented,
        })
    }
}

/// Applies one meta entry from a command attribute.
fn apply_meta(meta: &ParseNestedMeta<'_>, fields: &mut RawCommandAttribute) -> syn::Result<()> {
    if meta.path.is_ident("name") {
        fields.name = Some(meta.value()?.parse::<syn::LitStr>()?.value());
    } else if meta.path.is_ident("console") {
        fields.console = true;
    } else if meta.path.is_ident("index") {
        fields.index = Some(parse_u16(meta)?);
    } else if meta.path.is_ident("opcode") {
        fields.opcode = Some(parse_u16(meta)?);
    } else if meta.path.is_ident("owner") {
        fields.owner = true;
    } else if meta.path.is_ident("unimplemented") {
        fields.unimplemented = true;
    } else if meta.path.is_ident("console_result") || meta.path.is_ident("console_label") {
        let _: Expr = meta.value()?.parse()?;
    }

    Ok(())
}

/// Parses one integer literal command code.
fn parse_u16(meta: &ParseNestedMeta<'_>) -> syn::Result<u16> {
    let expr: Expr = meta.value()?.parse()?;
    let Expr::Lit(ExprLit {
        lit: Lit::Int(literal),
        ..
    }) = expr
    else {
        return Err(syn::Error::new(expr.span(), "expected integer literal"));
    };
    let text = literal.to_string();
    let suffix = literal.suffix();
    let unsigned = text.strip_suffix(suffix).unwrap_or(&text);
    let (radix, digits) = unsigned
        .strip_prefix("0x")
        .or_else(|| unsigned.strip_prefix("0X"))
        .map_or((10, unsigned), |digits| (16, digits));

    u16::from_str_radix(digits, radix)
        .map_err(|_| syn::Error::new(literal.span(), "command code must fit in u16"))
}
