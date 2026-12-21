#![deny(unsafe_code)]

//! Derive macro for NIF block-type taxonomies.
//!
//! A unit enum owns its serialized block type names once. The derive generates
//! the complete variant list, the name list, name lookup and display so
//! parsers and repository checks read metadata from the enum instead of
//! restating type names.

use std::collections::BTreeSet;

use proc_macro::TokenStream;
use quote::quote;
use syn::meta::ParseNestedMeta;
use syn::spanned::Spanned;
use syn::{Data, DeriveInput, Fields, Ident, LitStr};

/// Derives block-type metadata from unit enum variants.
///
/// Variants use their identifier as the default block name. An explicit
/// `#[block(name = "...")]` attribute overrides the spelling when the wire
/// name is not a Rust identifier. The derive rejects non-unit variants,
/// duplicate block names and unknown attributes, and generates `ALL`, `NAMES`,
/// `as_str`, `from_name` and `Display` for the enum.
#[proc_macro_derive(BlockType, attributes(block))]
pub fn derive_block_type(input: TokenStream) -> TokenStream {
    let parsed = syn::parse_macro_input!(input as DeriveInput);
    let expanded = expand(parsed);

    match expanded {
        Ok(tokens) => tokens.into(),
        Err(error) => error.to_compile_error().into(),
    }
}

/// One unit variant and its serialized block name.
struct BlockVariant {
    /// Enum variant identifier.
    ident: Ident,

    /// NIF block-type spelling.
    name: String,
}

/// Parses the enum and emits the metadata implementation.
fn expand(input: DeriveInput) -> syn::Result<proc_macro2::TokenStream> {
    let name = input.ident;
    let Data::Enum(data) = input.data else {
        return Err(syn::Error::new(
            name.span(),
            "BlockType can only be derived for enums",
        ));
    };

    if !input.generics.params.is_empty() {
        return Err(syn::Error::new(
            input.generics.span(),
            "BlockType does not support generic enums",
        ));
    }

    let variants = data
        .variants
        .into_iter()
        .map(parse_variant)
        .collect::<syn::Result<Vec<_>>>()?;

    if variants.is_empty() {
        return Err(syn::Error::new(
            name.span(),
            "BlockType needs at least one variant",
        ));
    }

    check_unique_names(&variants)?;

    Ok(emit(&name, &variants))
}

/// Validates one enum variant and resolves its serialized name.
fn parse_variant(variant: syn::Variant) -> syn::Result<BlockVariant> {
    if !matches!(variant.fields, Fields::Unit) {
        return Err(syn::Error::new_spanned(
            &variant.fields,
            "BlockType variants must be unit variants",
        ));
    }

    let mut explicit = None;

    for attr in variant
        .attrs
        .iter()
        .filter(|attr| attr.path().is_ident("block"))
    {
        attr.parse_nested_meta(|meta| parse_block_attribute(&meta, &mut explicit))?;
    }

    let name = explicit.unwrap_or_else(|| variant.ident.to_string());

    if name.is_empty() {
        return Err(syn::Error::new_spanned(
            variant.ident,
            "block name cannot be empty",
        ));
    }

    Ok(BlockVariant {
        ident: variant.ident,
        name,
    })
}

/// Parses one `#[block(...)]` entry, rejecting unknown keys and duplicates.
fn parse_block_attribute(
    meta: &ParseNestedMeta<'_>,
    explicit: &mut Option<String>,
) -> syn::Result<()> {
    if !meta.path.is_ident("name") {
        return Err(meta.error("expected name = \"...\""));
    }

    if explicit.is_some() {
        return Err(meta.error("block name is already set"));
    }

    let value = meta.value()?.parse::<LitStr>()?;

    *explicit = Some(value.value());

    Ok(())
}

/// Rejects two variants claiming the same serialized block name.
fn check_unique_names(variants: &[BlockVariant]) -> syn::Result<()> {
    let mut seen = BTreeSet::new();

    for variant in variants {
        if !seen.insert(variant.name.as_str()) {
            return Err(syn::Error::new_spanned(
                &variant.ident,
                format!("duplicate block name {:?}", variant.name),
            ));
        }
    }

    Ok(())
}

/// Generates the enum metadata constants, lookup and display.
fn emit(name: &Ident, variants: &[BlockVariant]) -> proc_macro2::TokenStream {
    let identifiers: Vec<&Ident> = variants.iter().map(|variant| &variant.ident).collect();
    let names: Vec<&str> = variants
        .iter()
        .map(|variant| variant.name.as_str())
        .collect();
    let methods = method_tokens(&identifiers, &names);
    let display = display_tokens(name);

    quote! {
        impl #name {
            #methods
        }

        #display
    }
}

/// Generates the metadata constants and name conversions for one enum.
fn method_tokens(identifiers: &[&Ident], names: &[&str]) -> proc_macro2::TokenStream {
    quote! {
        /// Every known variant in declaration order.
        pub const ALL: &'static [Self] = &[#(Self::#identifiers),*];

        /// Serialized block names matching [`Self::ALL`] by index.
        pub const NAMES: &'static [&'static str] = &[#(#names),*];

        /// Returns the serialized NIF block-type name.
        pub const fn as_str(self) -> &'static str {
            match self {
                #(Self::#identifiers => #names,)*
            }
        }

        /// Resolves a serialized NIF block-type name, returning `None` for
        /// a type the owner does not know.
        pub fn from_name(name: &str) -> Option<Self> {
            match name {
                #(#names => Some(Self::#identifiers),)*
                _ => None,
            }
        }
    }
}

/// Generates the display implementation backed by `as_str`.
fn display_tokens(name: &Ident) -> proc_macro2::TokenStream {
    quote! {
        impl ::core::fmt::Display for #name {
            fn fmt(&self, formatter: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
                formatter.write_str(self.as_str())
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn variant_identifier_is_the_default_block_name() {
        let input: DeriveInput =
            syn::parse_str("enum Kind { Alpha, #[block(name = \"Wire\")] WireBlock }")
                .expect("parse");
        let tokens = expand(input).expect("expand").to_string();

        assert!(tokens.contains("\"Alpha\""));
        assert!(tokens.contains("\"Wire\""));
    }

    #[test]
    fn duplicate_block_names_are_rejected() {
        let input: DeriveInput = syn::parse_str(
            "enum Kind { #[block(name = \"Same\")] First, #[block(name = \"Same\")] Second }",
        )
        .expect("parse");
        let error = expand(input).expect_err("duplicate name");

        assert!(error.to_string().contains("duplicate block name"));
    }

    #[test]
    fn non_unit_variants_are_rejected() {
        let input: DeriveInput =
            syn::parse_str("enum Kind { Named { value: u8 } }").expect("parse");
        let error = expand(input).expect_err("non-unit variant");

        assert!(error.to_string().contains("unit variants"));
    }
}
