//! Generate one leaf setting.

use proc_macro2::TokenStream;
use quote::quote;
use syn::{Expr, Ident, LitChar, LitStr, Type};

mod meta;

use meta::{help_text, option_lit, parser};

use super::FieldPart;
use crate::model::{DefaultValue, Field, FieldKind};

/// Resolved leaf facts shared by every code generator for the field.
pub(super) struct Leaf {
    /// Rust field name; the source of `key`, `long` and `env`.
    ident: Ident,

    /// Last segment of the clap id and `--set` path, for example `data_dir`.
    key: String,

    /// Type clap and serde see; the inner type when the field is `Option<T>`.
    inner: Type,

    /// Documentation joined into one string.
    docs: String,

    /// Generated long option, when `cli` is set.
    long: Option<String>,

    /// Generated short option, when `cli` and `short` are set.
    short: Option<char>,

    /// Environment suffix, when `env` is set.
    env: Option<String>,

    /// Whether the field belongs in TOML and `--set`.
    config: bool,

    /// Whether a dedicated flag is generated.
    cli: bool,

    /// Whether the field is `Option<T>`.
    optional: bool,

    /// Whether the value is required after merging.
    required: bool,

    /// Fallback applied when no source supplies a value.
    default: DefaultValue,

    /// Default shown in help and the generated reference.
    default_text: Option<String>,

    /// Whether the type implements `ValueEnum`.
    value_enum: bool,

    /// Value a bare flag resolves to, for example `--trace` meaning all.
    implicit: Option<Expr>,
}

impl Leaf {
    /// Reads the leaf facts from a parsed field.
    fn new(field: &Field) -> syn::Result<Self> {
        let FieldKind::Leaf {
            optional,
            inner,
            value_enum,
            implicit,
            required,
            default,
            cli,
            env,
            config,
            default_text,
        } = &field.kind
        else {
            return Err(syn::Error::new_spanned(
                &field.ident,
                "expected a leaf setting",
            ));
        };

        Ok(Self {
            ident: field.ident.clone(),
            key: field.ident.to_string(),
            inner: (**inner).clone(),
            docs: field.docs.join("\n"),
            long: cli.then(|| long_name(&field.ident)),
            short: field.short,
            env: env.then(|| env_name(&field.ident)),
            config: *config,
            cli: *cli,
            optional: *optional,
            required: *required,
            default: (**default).clone(),
            default_text: default_text.clone(),
            value_enum: *value_enum,
            implicit: implicit.as_deref().cloned(),
        })
    }
}

/// Builds the pieces for a leaf.
pub(super) fn leaf_part(field: &Field) -> syn::Result<FieldPart> {
    let leaf = Leaf::new(field)?;
    let ident = &leaf.ident;
    let key = leaf.key.clone();
    let arg = leaf_arg(&leaf);
    let resolve = leaf_resolve(&leaf);
    let target = if leaf.config {
        quote! { out.push(format!("{path}{}", #key)); }
    } else {
        TokenStream::new()
    };
    let file = if leaf.config {
        let inner = &leaf.inner;
        quote!(#ident: Option<#inner>)
    } else {
        TokenStream::new()
    };

    Ok(FieldPart {
        file,
        arg,
        resolve,
        value: quote!(#ident),
        target,
        collect: TokenStream::new(),
        meta: Some(leaf_meta(&leaf)),
        section_meta: None,
    })
}

/// Adds up to three arguments: the visible flag, a hidden env alias and `--set`.
fn leaf_arg(leaf: &Leaf) -> TokenStream {
    let mut args = Vec::new();

    if leaf.cli {
        args.push(visible_arg(leaf));
    }

    if leaf.env.is_some() && !leaf.cli {
        args.push(env_arg(leaf));
    }

    if leaf.config {
        args.push(set_arg(leaf));
    }

    quote!(#(#args)*)
}

/// Builds the visible dedicated option.
fn visible_arg(leaf: &Leaf) -> TokenStream {
    let key = &leaf.key;
    let long = leaf.long.as_ref().expect("cli implies a long option");
    let value_name = value_name(&leaf.key);
    let help = LitStr::new(&help_text(leaf), leaf.ident.span());
    let parser = parser(&leaf.inner, leaf.value_enum);
    let short = short_assign(leaf.short);
    let env = leaf.env.as_ref().map(|env| {
        quote! {
            arg = arg
                .env(format!("{env_prefix}{}", #env))
                .hide_env_values(true);
        }
    });
    let implicit = leaf.implicit.as_ref().map(implicit_arg);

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
        #env
        #implicit
        command = command.arg(arg);
    }
}

/// Builds a hidden environment-only argument.
fn env_arg(leaf: &Leaf) -> TokenStream {
    let key = &leaf.key;
    let env = leaf.env.as_ref().expect("checked by the caller");
    let parser = parser(&leaf.inner, leaf.value_enum);

    quote! {
        let env_id = format!("env.{path}{}", #key);
        let env_arg = ::openfnv_config::clap::Arg::new(
            ::openfnv_config::clap::builder::Str::from(env_id),
        )
            .long(format!("env.{path}{}", #key))
            .env(format!("{env_prefix}{}", #env))
            .hide_env_values(true)
            .hide(true)
            .value_parser(#parser);
        command = command.arg(env_arg);
    }
}

/// Builds a hidden argument used by `--set`.
fn set_arg(leaf: &Leaf) -> TokenStream {
    let key = &leaf.key;
    let value_name = value_name(&leaf.key);
    let parser = parser(&leaf.inner, leaf.value_enum);

    quote! {
        let set_id = format!("set.{path}{}", #key);
        let set_arg = ::openfnv_config::clap::Arg::new(
            ::openfnv_config::clap::builder::Str::from(set_id),
        )
            .long(format!("set.{path}{}", #key))
            .hide(true)
            .value_name(#value_name)
            .value_parser(#parser);
        command = command.arg(set_arg);
    }
}

/// OR-chains the sources in precedence order, then applies optional, required
/// and default rules.
fn leaf_resolve(leaf: &Leaf) -> TokenStream {
    let ident = &leaf.ident;
    let key = &leaf.key;
    let mut tokens = vec![quote! {
        let id = format!("{path}{}", #key);
    }];
    let mut sources = Vec::new();

    if leaf.config {
        let (binding, source) = set_source(leaf);
        tokens.push(binding);
        sources.push(source);
    }

    if leaf.cli {
        let (binding, conflict, source) = cli_source(leaf);
        tokens.push(binding);

        if let Some(conflict) = conflict {
            tokens.push(conflict);
        }

        sources.push(source);
    }

    if leaf.env.is_some() && !leaf.cli {
        let (binding, source) = env_source(leaf);
        tokens.push(binding);
        sources.push(source);
    }

    if leaf.config {
        let (binding, source) = file_source(leaf);
        tokens.push(binding);
        sources.push(source);
    }

    let value = sources
        .into_iter()
        .reduce(|left, right| quote!(#left.or(#right)))
        .expect("every leaf has at least one source");
    let value = resolved_value(leaf, &value);
    tokens.push(quote! {
        let #ident = #value;
    });

    quote!(#(#tokens)*)
}

/// Builds the `--set` binding.
fn set_source(leaf: &Leaf) -> (TokenStream, TokenStream) {
    let key = &leaf.key;
    let inner = &leaf.inner;

    (
        quote! {
            let set_id = format!("set.{path}{}", #key);
            let set = matches.get_one::<#inner>(&set_id).cloned();
        },
        quote!(set),
    )
}

/// Builds the dedicated-option binding and its conflict check.
fn cli_source(leaf: &Leaf) -> (TokenStream, Option<TokenStream>, TokenStream) {
    let inner = &leaf.inner;
    let binding = quote! {
        let cli = matches.get_one::<#inner>(&id).cloned();
    };

    if !leaf.config {
        return (binding, None, quote!(cli));
    }

    let long = leaf
        .long
        .as_ref()
        .map(|long| LitStr::new(long, leaf.ident.span()));
    let conflict = quote! {
        if set.is_some()
            && matches.value_source(&id)
                == Some(::openfnv_config::clap::parser::ValueSource::CommandLine)
        {
            return Err(::openfnv_config::ConfigError::SetConflicts {
                path: id.clone(),
                option: #long,
            });
        }
    };

    (binding, Some(conflict), quote!(cli))
}

/// Builds the environment-only binding.
fn env_source(leaf: &Leaf) -> (TokenStream, TokenStream) {
    let key = &leaf.key;
    let inner = &leaf.inner;

    (
        quote! {
            let env_id = format!("env.{path}{}", #key);
            let env_value = matches.get_one::<#inner>(&env_id).cloned();
        },
        quote!(env_value),
    )
}

/// Builds the TOML fallback.
fn file_source(leaf: &Leaf) -> (TokenStream, TokenStream) {
    let ident = &leaf.ident;

    (
        quote! {
            let file_value = file
                .as_ref()
                .and_then(|file| file.#ident.clone());
        },
        quote!(file_value),
    )
}

/// Applies the optional/required/default rules to a source expression.
fn resolved_value(leaf: &Leaf, value: &TokenStream) -> TokenStream {
    if leaf.optional {
        return quote!(#value);
    }

    if leaf.required {
        return quote!(
            #value.ok_or_else(|| ::openfnv_config::ConfigError::Missing { key: id.clone() })?
        );
    }

    match &leaf.default {
        DefaultValue::Default => quote!(#value.unwrap_or_default()),
        DefaultValue::Expr { value: expr } => quote!(#value.unwrap_or(#expr)),
        DefaultValue::None => quote!(#value.expect("macro validated the field")),
    }
}

/// Builds the `FieldMeta` entry that the reference and uniqueness check read.
fn leaf_meta(leaf: &Leaf) -> TokenStream {
    let key = &leaf.key;
    let docs = LitStr::new(&leaf.docs, leaf.ident.span());
    let long = option_lit(leaf.long.as_deref(), leaf.ident.span());
    let env = option_lit(leaf.env.as_deref(), leaf.ident.span());
    let default = option_lit(leaf.default_text.as_deref(), leaf.ident.span());
    let short = short_value(leaf.short);
    let required = leaf.required;
    let config = leaf.config;
    let implicit = leaf.implicit.is_some();
    let values = if leaf.value_enum {
        let inner = &leaf.inner;
        quote!(#inner::VALUES)
    } else {
        quote!(&[])
    };

    quote!(::openfnv_config::FieldMeta {
        key: #key,
        long: #long,
        short: #short,
        env: #env,
        docs: #docs,
        required: #required,
        default: #default,
        values: #values,
        config: #config,
        implicit: #implicit,
    })
}

/// Makes the flag take zero or one value and default to `missing_value`'s text.
fn implicit_arg(value: &Expr) -> TokenStream {
    let missing = missing_value(value);

    quote! {
        arg = arg.num_args(0..=1).default_missing_value(#missing);
    }
}

/// Lowercases the variant, keeps a string literal and otherwise falls back to `all`.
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

/// Adds `.short(c)` to the clap argument when a short exists.
fn short_assign(short: Option<char>) -> TokenStream {
    match short_char(short) {
        Some(short) => quote!(arg = arg.short(#short);),
        None => TokenStream::new(),
    }
}

/// Wraps the short in `Some` for `FieldMeta.short`.
fn short_value(short: Option<char>) -> TokenStream {
    match short_char(short) {
        Some(short) => quote!(Some(#short)),
        None => quote!(None),
    }
}

/// Converts the char into a literal for quoting into generated code.
fn short_char(short: Option<char>) -> Option<LitChar> {
    short.map(|short| LitChar::new(short, proc_macro2::Span::call_site()))
}

/// Replaces underscores with dashes for the long flag.
fn long_name(ident: &Ident) -> String {
    ident.to_string().replace('_', "-")
}

/// Uppercases the field name; the root prefix is prepended later.
fn env_name(ident: &Ident) -> String {
    ident.to_string().to_uppercase()
}

/// Upper-snake placeholder used in help and generated headings.
fn value_name(key: &str) -> String {
    key.to_uppercase().replace('-', "_")
}
