//! Generate arguments, TOML structs and resolution code.

use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::{Ident, LitStr};

mod leaf;
mod root;

use crate::model::{Field, FieldKind, Schema};

/// One field's generated pieces.
struct FieldPart {
    /// Field name as a string.
    key: String,

    /// TOML field declaration; empty when the field opted out of the file.
    file: TokenStream,

    /// Clap argument statements or section recursion.
    arg: TokenStream,

    /// Resolution binding for this field.
    resolve: TokenStream,

    /// Expression used in `Self { ... }`.
    value: TokenStream,

    /// `--set` target or nested target recursion.
    target: TokenStream,

    /// Const collection or nested collection recursion.
    collect: TokenStream,

    /// Optional leaf metadata.
    meta: Option<TokenStream>,

    /// Optional section metadata.
    section_meta: Option<TokenStream>,

    /// Whether the data directory bootstrap reads this field.
    bootstrap: bool,
}

/// Expands one schema.
pub(crate) fn expand(schema: Schema) -> syn::Result<TokenStream> {
    let name = &schema.name;
    let file_name = format_ident!("__OpenFnv{}File", name);
    let parts = schema
        .fields
        .iter()
        .map(field_part)
        .collect::<syn::Result<Vec<_>>>()?;
    let file_fields = parts
        .iter()
        .filter(|part| !part.file.is_empty())
        .map(|part| &part.file);
    let cli = add_args(&parts);
    let resolve = resolve(&parts, &file_name);
    let collect = collect_targets(&parts);
    let collect_fields = collect_const_fields(&parts);
    let meta = field_meta(&parts);
    let sections = parts.iter().filter_map(|part| part.section_meta.as_ref());

    let root = if schema.prefix.is_some() {
        Some(root::expand_root(
            name,
            &schema,
            &file_name,
            &sections.collect::<Vec<_>>(),
        )?)
    } else {
        None
    };

    Ok(quote! {
        #[derive(Clone, ::openfnv_config::serde::Deserialize, Default)]
        #[serde(default, deny_unknown_fields)]
        struct #file_name {
            #(#file_fields,)*
        }

        impl #name {
            #meta

            #cli

            #resolve

            #collect

            #collect_fields
        }

        #root
    })
}

/// Splits a field into its generated pieces.
fn field_part(field: &Field) -> syn::Result<FieldPart> {
    match &field.kind {
        FieldKind::Section { section } => Ok(section_part(field, field.ident.clone(), section)),
        FieldKind::Leaf { .. } => leaf::leaf_part(field),
    }
}

/// Builds the pieces for a nested section.
fn section_part(field: &Field, ident: Ident, section: &Ident) -> FieldPart {
    let section_file = file_name(section);
    let key = ident.to_string();
    let section_path = format!("{key}.");
    let docs = LitStr::new(&field.docs.join("\n"), field.ident.span());

    FieldPart {
        file: quote!(#ident: Option<#section_file>),
        arg: quote! {
            command = #section::add_args(
                command,
                &format!("{path}{}", #section_path),
                env_prefix,
            );
        },
        resolve: quote! {
            let #ident = #section::resolve(
                matches,
                file.as_ref().and_then(|file| file.#ident.clone()),
                &format!("{path}{}", #section_path),
            )?;
        },
        value: quote!(#ident),
        target: quote! {
            #section::collect_set_targets(&format!("{path}{}", #section_path), out);
        },
        collect: quote! {
            #section::collect_fields(buf, len);
        },
        meta: None,
        section_meta: Some(quote!(::openfnv_config::SectionMeta {
            key: #key,
            docs: #docs,
            fields: #section::FIELDS,
        })),
        bootstrap: false,
        key,
    }
}

/// Builds `add_args`.
fn add_args(parts: &[FieldPart]) -> TokenStream {
    let body = parts.iter().map(|part| &part.arg);

    quote! {
        pub(crate) fn add_args(
            mut command: ::openfnv_config::clap::Command,
            path: &str,
            env_prefix: &str,
        ) -> ::openfnv_config::clap::Command {
            #(#body)*
            command
        }
    }
}

/// Builds `resolve`.
fn resolve(parts: &[FieldPart], file_name: &Ident) -> TokenStream {
    let body = parts.iter().map(|part| &part.resolve);
    let values = parts.iter().map(|part| &part.value);

    quote! {
        pub(crate) fn resolve(
            matches: &::openfnv_config::clap::ArgMatches,
            file: Option<#file_name>,
            path: &str,
        ) -> Result<Self, ::openfnv_config::ConfigError> {
            #(#body)*
            Ok(Self { #(#values),* })
        }
    }
}

/// Builds the `FIELDS` and `BOOTSTRAP` constants.
fn field_meta(parts: &[FieldPart]) -> TokenStream {
    let entries = parts.iter().filter_map(|part| part.meta.as_ref());
    let bootstrap = parts
        .iter()
        .filter(|part| part.bootstrap)
        .map(|part| &part.key);

    quote! {
        pub(crate) const FIELDS: &'static [::openfnv_config::FieldMeta] = &[
            #(#entries),*
        ];

        pub(crate) const BOOTSTRAP: &'static [&'static str] = &[
            #(#bootstrap),*
        ];
    }
}

/// Builds `collect_set_targets`.
fn collect_targets(parts: &[FieldPart]) -> TokenStream {
    let body = parts.iter().map(|part| &part.target);

    quote! {
        pub(crate) fn collect_set_targets(path: &str, out: &mut Vec<String>) {
            #(#body)*
        }
    }
}

/// Builds a const function that gathers every leaf, including nested sections.
fn collect_const_fields(parts: &[FieldPart]) -> TokenStream {
    let sections = parts.iter().map(|part| &part.collect);

    quote! {
        #[doc(hidden)]
        pub const fn collect_fields(
            buf: &mut [Option<::openfnv_config::FieldMeta>],
            len: &mut usize,
        ) {
            let mut index = 0;
            while index < Self::FIELDS.len() {
                ::openfnv_config::push_field(buf, len, Self::FIELDS[index]);
                index += 1;
            }
            #(#sections)*
        }
    }
}

/// Returns the file struct name.
fn file_name(section: &Ident) -> Ident {
    format_ident!("__OpenFnv{}File", section)
}
