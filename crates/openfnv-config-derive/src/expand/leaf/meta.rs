//! Help and metadata helpers for one leaf.

use proc_macro2::TokenStream;
use quote::quote;
use syn::{LitStr, Type};

use super::Leaf;

/// Returns the short help text: the first paragraph plus required/default facts.
pub(super) fn help_text(leaf: &Leaf) -> String {
    let mut text = leaf
        .docs
        .split("\n\n")
        .next()
        .unwrap_or_default()
        .trim()
        .to_string();

    if leaf.required {
        text.push_str("\n\nRequired.");
    }

    if let Some(default) = &leaf.default_text {
        text.push_str(&format!("\n\nDefault: {default}."));
    }

    text
}

/// Returns a literal option for generated metadata.
pub(super) fn option_lit(value: Option<&str>, span: proc_macro2::Span) -> TokenStream {
    match value {
        Some(value) => {
            let value = LitStr::new(value, span);
            quote!(Some(#value))
        }
        None => quote!(None),
    }
}

/// Enum types need the explicit `EnumValueParser`; other types use `value_parser!`.
pub(super) fn parser(inner: &Type, value_enum: bool) -> TokenStream {
    if value_enum {
        quote! {
            ::openfnv_config::clap::builder::ValueParser::new(
                ::openfnv_config::clap::builder::EnumValueParser::<#inner>::new()
            )
        }
    } else {
        quote!(::openfnv_config::clap::value_parser!(#inner))
    }
}
