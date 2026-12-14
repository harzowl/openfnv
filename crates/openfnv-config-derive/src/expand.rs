//! Generate arguments, TOML structs and resolution code.

use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::{Expr, Ident, LitChar, LitStr};

mod root;

use crate::model::{DefaultValue, Field, FieldKind, Schema};

/// One field's generated pieces.
struct FieldPart {
    /// Field name as a string.
    key: String,

    /// TOML field declaration.
    file: TokenStream,

    /// Clap argument statement or section recursion.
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
    let file_fields = parts.iter().map(|part| &part.file);
    let cli = add_args(&parts);
    let resolve = resolve(&parts, &file_name);
    let collect = collect_targets(&parts);
    let collect_fields = collect_const_fields(&parts);
    let meta = field_meta(&parts);

    let root = if schema.prefix.is_some() {
        Some(root::expand_root(name, &schema, &file_name)?)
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
    let ident = field.ident.clone();
    let key = ident.to_string();

    match &field.kind {
        FieldKind::Section { section } => Ok(section_part(ident, key, section)),
        FieldKind::Leaf {
            optional,
            inner,
            required,
            default,
            ..
        } => Ok(leaf_part(
            field, ident, key, *optional, inner, *required, default,
        )),
    }
}

/// Builds the pieces for a nested section.
fn section_part(ident: Ident, key: String, section: &Ident) -> FieldPart {
    let section_file = file_name(section);
    let section_path = format!("{key}.");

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
        bootstrap: false,
        key,
    }
}

/// Builds the pieces for a leaf.
fn leaf_part(
    field: &Field,
    ident: Ident,
    key: String,
    optional: bool,
    inner: &syn::Type,
    required: bool,
    default: &DefaultValue,
) -> FieldPart {
    let long = long_name(&ident);
    let short_value = short_value(field);
    let value = resolved_value(optional, required, default);
    let arg = leaf_arg(field, &key, inner);
    let resolve = leaf_resolve(&ident, &key, inner, &value);

    FieldPart {
        file: quote!(#ident: Option<#inner>),
        arg,
        resolve,
        value: quote!(#ident),
        target: quote! {
            out.push((format!("{path}{}", #key), #long, #short_value));
        },
        collect: TokenStream::new(),
        meta: Some(quote!(::openfnv_config::FieldMeta {
            key: #key,
            long: #long,
            short: #short_value,
        })),
        bootstrap: field.bootstrap,
        key,
    }
}

/// Builds one leaf's clap argument.
fn leaf_arg(field: &Field, key: &str, inner: &syn::Type) -> TokenStream {
    let long = long_name(&field.ident);
    let value_name = value_name(&field.ident);
    let help = help(field);
    let env = env_name(&field.ident);
    let parser = parser(inner, field.value_enum());
    let short = short(field);
    let implicit = field.implicit().map(implicit_arg).unwrap_or_default();
    let env_assign = quote! {
        arg = arg
            .env(format!("{env_prefix}{}", #env))
            .hide_env_values(true);
    };
    quote! {
        let id = format!("{path}{}", #key);
        let mut arg = ::openfnv_config::clap::Arg::new(
            ::openfnv_config::clap::builder::Str::from(id),
        )
            .long(#long)
            .value_name(#value_name)
            .help(#help)
            .value_parser(#parser);
        #short
        #env_assign
        #implicit
        command = command.arg(arg);
    }
}

/// Builds one leaf's resolution binding.
fn leaf_resolve(ident: &Ident, key: &str, inner: &syn::Type, value: &TokenStream) -> TokenStream {
    quote! {
        let id = format!("{path}{}", #key);
        let value = matches
            .get_one::<#inner>(&id)
            .cloned()
            .or_else(|| file.as_ref().and_then(|file| file.#ident.clone()));
        let #ident = #value;
    }
}

/// Builds the expression stored in the resolved settings.
fn resolved_value(optional: bool, required: bool, default: &DefaultValue) -> TokenStream {
    if optional {
        return quote!(value);
    }

    if required {
        return quote!(
            value.ok_or_else(|| ::openfnv_config::ConfigError::Missing { key: id.clone() })?
        );
    }

    match default {
        DefaultValue::Default => quote!(value.unwrap_or_default()),
        DefaultValue::Expr { value: expr } => quote!(value.unwrap_or(#expr)),
        DefaultValue::None => quote!(value.expect("macro validated the field")),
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
        pub(crate) fn collect_set_targets(
            path: &str,
            out: &mut Vec<(String, &'static str, Option<char>)>,
        ) {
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

/// Builds a parser expression.
fn parser(inner: &syn::Type, value_enum: bool) -> TokenStream {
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

/// Builds the implicit-value assignment.
fn implicit_arg(value: &Expr) -> TokenStream {
    let missing = missing_value(value);

    quote! {
        arg = arg.num_args(0..=1).default_missing_value(#missing);
    }
}

/// Derives the missing value string from `Enum::Variant`.
fn missing_value(value: &Expr) -> String {
    if let Expr::Path(path) = value
        && let Some(segment) = path.path.segments.last()
    {
        return segment.ident.to_string().to_lowercase();
    }

    if let Expr::Lit(lit) = value
        && let syn::Lit::Str(text) = &lit.lit
    {
        return text.value();
    }

    "all".to_string()
}

/// Returns the short option as a literal.
fn short_char(field: &Field) -> Option<LitChar> {
    field
        .short
        .map(|short| LitChar::new(short, proc_macro2::Span::call_site()))
}

/// Builds the short assignment.
fn short(field: &Field) -> TokenStream {
    match short_char(field) {
        Some(short) => quote!(arg = arg.short(#short);),
        None => TokenStream::new(),
    }
}

/// Returns the short option value for metadata.
fn short_value(field: &Field) -> TokenStream {
    match short_char(field) {
        Some(short) => quote!(Some(#short)),
        None => quote!(None),
    }
}

/// Joins docs into help text.
fn help(field: &Field) -> LitStr {
    LitStr::new(&field.docs.join("\n"), proc_macro2::Span::call_site())
}

/// Returns the long option.
fn long_name(ident: &Ident) -> String {
    ident.to_string().replace('_', "-")
}

/// Returns the env suffix.
fn env_name(ident: &Ident) -> String {
    ident.to_string().to_uppercase()
}

/// Returns the value name.
fn value_name(ident: &Ident) -> String {
    long_name(ident).to_uppercase().replace('-', "_")
}

/// Returns the file struct name.
fn file_name(section: &Ident) -> Ident {
    format_ident!("__OpenFnv{}File", section)
}
