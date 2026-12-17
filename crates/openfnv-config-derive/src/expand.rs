//! Generate arguments, TOML structs and resolution code.

use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::{Ident, LitStr};

mod leaf;
mod root;
mod runtime;

use crate::model::{Field, FieldKind, InGameAttr, Schema, UiKind, UiRange};

/// One field's generated pieces, assembled into a single impl by `expand`.
struct FieldPart {
    /// TOML field declaration; empty when the field opted out of the file.
    file: TokenStream,

    /// Clap argument statements or section recursion.
    arg: TokenStream,

    /// Resolution binding for this field.
    resolve: TokenStream,

    /// Expression used to build a value in generated `Self { ... }`.
    ///
    /// The expression is evaluated during resolution before struct construction.
    value: TokenStream,

    /// `--set` target or nested target recursion.
    target: TokenStream,

    /// Const collection or nested collection recursion.
    collect: TokenStream,

    /// Optional leaf metadata.
    meta: Option<TokenStream>,

    /// Optional section metadata.
    section_meta: Option<TokenStream>,
}

/// Emits the hidden TOML struct, the inherent helpers and, for a root, the
/// command and loaders.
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
    let resolve = resolve(&schema, &parts, &file_name);
    let collect = collect_targets(&parts);
    let collect_fields = collect_const_fields(&parts);
    let meta = field_meta(&parts);
    let accessors = runtime::accessors(&schema);
    let default = runtime::default_impl(&schema);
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
        #[doc(hidden)]
        #[derive(Clone, ::openfnv_config::serde::Deserialize, Default)]
        #[serde(default, deny_unknown_fields)]
        pub(crate) struct #file_name {
            #(#file_fields,)*
        }

        impl #name {
            #meta
            #cli
            #resolve
            #collect
            #collect_fields
        }

        #accessors
        #default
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
    let in_game = match &field.in_game {
        Some(InGameAttr::Page { label }) => {
            let label = LitStr::new(label, field.ident.span());

            quote!(Some(#label))
        }
        Some(InGameAttr::Hide) | None => quote!(None),
    };
    let ui = ui_tokens(field.ui);
    let range = range_tokens(field.range, field.ident.span());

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
            in_game: #in_game,
            ui: #ui,
            range: #range,
        })),
    }
}

/// Builds `add_args`, which collects the flags of this struct and its sections.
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

/// Builds `resolve`, which merges the sources into `Self`.
fn resolve(schema: &Schema, parts: &[FieldPart], file_name: &Ident) -> TokenStream {
    let body = parts.iter().map(|part| &part.resolve);
    let values = parts.iter().map(|part| &part.value);
    let checks = conflict_checks(schema);

    quote! {
        pub(crate) fn resolve(
            matches: &::openfnv_config::clap::ArgMatches,
            file: Option<#file_name>,
            path: &str,
        ) -> Result<Self, ::openfnv_config::ConfigError> {
            #(#body)*
            #(#checks)*
            Ok(Self { #(#values),* })
        }
    }
}

/// Builds one runtime check for each conflicting sibling pair.
fn conflict_checks(schema: &Schema) -> Vec<TokenStream> {
    let mut checks = Vec::new();

    for (index, field) in schema.fields.iter().enumerate() {
        for target in &field.conflicts {
            if let Some(check) = conflict_check(schema, index, target) {
                checks.push(check);
            }
        }
    }

    checks
}

/// Builds the runtime check for one conflicting pair when it is first seen.
fn conflict_check(schema: &Schema, index: usize, target: &str) -> Option<TokenStream> {
    let other = schema
        .fields
        .iter()
        .position(|candidate| candidate.ident == target)?;

    if other <= index {
        return None;
    }

    let field = &schema.fields[index];
    let peer = &schema.fields[other];
    let left = &field.ident;
    let right = &peer.ident;
    let left_key = LitStr::new(&field.ident.to_string(), field.ident.span());
    let right_key = LitStr::new(&peer.ident.to_string(), field.ident.span());

    Some(quote! {
        if #left && #right {
            return Err(::openfnv_config::ConfigError::Conflict {
                left: format!("{path}{}", #left_key),
                right: format!("{path}{}", #right_key),
            });
        }
    })
}

/// Builds `FIELDS` from leaf metadata; sections publish their own.
fn field_meta(parts: &[FieldPart]) -> TokenStream {
    let entries = parts.iter().filter_map(|part| part.meta.as_ref());
    quote! {
        pub(crate) const FIELDS: &'static [::openfnv_config::FieldMeta] = &[
            #(#entries),*
        ];

    }
}

/// Builds `collect_set_targets`, which pushes every leaf's dotted path.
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

/// Builds an `Option<UiControl>` metadata expression.
pub(super) fn ui_tokens(ui: Option<UiKind>) -> TokenStream {
    match ui {
        Some(UiKind::Toggle) => quote!(Some(::openfnv_config::UiControl::Toggle)),
        Some(UiKind::Slider) => quote!(Some(::openfnv_config::UiControl::Slider)),
        Some(UiKind::Options) => quote!(Some(::openfnv_config::UiControl::Options)),
        None => quote!(None),
    }
}

/// Builds an `Option<UiRange>` metadata expression.
pub(super) fn range_tokens(range: Option<UiRange>, span: proc_macro2::Span) -> TokenStream {
    match range {
        Some(range) => {
            let min = syn::LitFloat::new(&format!("{:?}", range.min), span);
            let max = syn::LitFloat::new(&format!("{:?}", range.max), span);
            let step = syn::LitFloat::new(&format!("{:?}", range.step), span);

            quote!(Some(::openfnv_config::UiRange {
                min: #min,
                max: #max,
                step: #step,
            }))
        }
        None => quote!(None),
    }
}

/// Builds an `Option<InGameOverride>` metadata expression.
pub(super) fn field_in_game_tokens(
    in_game: Option<&InGameAttr>,
    span: proc_macro2::Span,
) -> TokenStream {
    match in_game {
        Some(InGameAttr::Hide) => quote!(Some(::openfnv_config::InGameOverride::Hide)),
        Some(InGameAttr::Page { label }) => {
            let page = LitStr::new(label, span);

            quote!(Some(::openfnv_config::InGameOverride::Page { page: #page }))
        }
        None => quote!(None),
    }
}

/// Names the hidden `__OpenFnv...File` struct that mirrors one settings struct.
fn file_name(section: &Ident) -> Ident {
    format_ident!("__OpenFnv{}File", section)
}
