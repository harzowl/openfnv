//! Generate the root command, loader, documentation and schema validation.

use proc_macro2::TokenStream;
use quote::quote;
use syn::{Ident, LitStr};

use crate::model::{FieldKind, Schema};

/// Builds the root-only items.
pub(crate) fn expand_root(
    name: &Ident,
    schema: &Schema,
    file_name: &Ident,
    sections: &[&TokenStream],
) -> syn::Result<TokenStream> {
    let prefix = schema
        .prefix
        .as_ref()
        .ok_or_else(|| syn::Error::new_spanned(name, "root needs a prefix"))?;
    let file = schema
        .file
        .as_ref()
        .ok_or_else(|| syn::Error::new_spanned(name, "root needs a file name"))?;
    let title = schema.title.as_deref().unwrap_or(prefix);
    let env_prefix = format!("{prefix}_");
    let file = LitStr::new(file, proc_macro2::Span::call_site());
    let title = LitStr::new(title, proc_macro2::Span::call_site());
    let env_prefix = LitStr::new(&env_prefix, proc_macro2::Span::call_site());
    let data_dir = bootstrap_data_dir(schema);
    let command = command_fn(&env_prefix);
    let load = load_fn(file_name, &file, &data_dir);
    let documentation = documentation(&title, &env_prefix, &file, sections);

    Ok(quote! {
        const _: () = {
            let mut fields = [None; 256];
            let mut len = 0;
            #name::collect_fields(&mut fields, &mut len);
            ::openfnv_config::validate_unique(&fields, len);
        };

        impl #name {
            #documentation
            #command
            #load
        }
    })
}

/// Builds the generated reference metadata and renderer.
fn documentation(
    title: &LitStr,
    prefix: &LitStr,
    file: &LitStr,
    sections: &[&TokenStream],
) -> TokenStream {
    quote! {
        /// Sections in declaration order, used by the generated reference.
        pub const SECTIONS: &'static [::openfnv_config::SectionMeta] = &[
            #(#sections),*
        ];

        /// Renders the end-user reference from this schema.
        #[must_use]
        pub fn markdown() -> String {
            ::openfnv_config::render_markdown(#title, #prefix, #file, Self::SECTIONS)
        }
    }
}

/// Builds the `command` constructor.
fn command_fn(env_prefix: &LitStr) -> TokenStream {
    quote! {
        /// Builds the clap command for these settings.
        #[must_use]
        pub fn command() -> ::openfnv_config::clap::Command {
            let mut command = ::openfnv_config::clap::Command::new("openfnv")
                .color(::openfnv_config::clap::ColorChoice::Auto);
            command = Self::add_args(command, "", #env_prefix);
            command
                .arg(
                    ::openfnv_config::clap::Arg::new("config")
                        .long("config")
                        .short('c')
                        .env(format!("{}CONFIG", #env_prefix))
                        .hide_env_values(true)
                        .value_name("FILE")
                        .value_parser(::openfnv_config::clap::value_parser!(
                            ::std::path::PathBuf
                        ))
                        .help("TOML config file. Defaults to <data-dir>/openfnv.toml."),
                )
                .arg(
                    ::openfnv_config::clap::Arg::new("set")
                        .long("set")
                        .value_name("KEY=VALUE")
                        .action(::openfnv_config::clap::ArgAction::Append)
                        .value_parser(::openfnv_config::clap::value_parser!(String))
                        .help("Set one setting as section.field=value. Conflicts with a dedicated option."),
                )
        }
    }
}

/// Builds the loaders.
fn load_fn(file_name: &Ident, file: &LitStr, data_dir: &TokenStream) -> TokenStream {
    quote! {
        /// Parses settings from the given arguments.
        pub fn try_load_from(
            args: impl IntoIterator<Item = std::ffi::OsString>,
        ) -> Result<Self, ::openfnv_config::ConfigError> {
            let mut targets = Vec::new();
            Self::collect_set_targets("", &mut targets);
            let args = ::openfnv_config::apply_set_args(
                args.into_iter().collect(),
                &targets,
            )?;
            let matches = Self::command()
                .try_get_matches_from(args)
                .map_err(|source| ::openfnv_config::ConfigError::Cli { source })?;
            let data_dir = #data_dir;
            let config = matches.get_one::<std::path::PathBuf>("config").cloned();
            let config_path = config
                .clone()
                .unwrap_or_else(|| data_dir.join(#file));
            let text = ::openfnv_config::read_config(&config_path, config.is_some())?;
            let file = match text {
                Some(text) => Some(::openfnv_config::parse_config::<#file_name>(
                    &text,
                    &config_path,
                    &targets,
                )?),
                None => None,
            };

            Self::resolve(&matches, file, "")
        }

        /// Loads settings from the process arguments.
        pub fn load() -> Result<Self, ::openfnv_config::ConfigError> {
            Self::try_load_from(std::env::args_os())
        }
    }
}

/// Builds the bootstrap data-directory expression.
fn bootstrap_data_dir(schema: &Schema) -> TokenStream {
    let mut checks = Vec::new();

    for field in &schema.fields {
        checks.push(bootstrap_check(field));
    }

    quote! {
        {
            let mut id: Option<String> = None;
            #(#checks)*
            id.and_then(|id| matches.get_one::<std::path::PathBuf>(&id).cloned())
                .unwrap_or_else(::openfnv_config::default_data_dir)
        }
    }
}

/// Builds one field's bootstrap check.
fn bootstrap_check(field: &crate::model::Field) -> TokenStream {
    let key = field.ident.to_string();

    match &field.kind {
        FieldKind::Section { section } => quote! {
            if id.is_none()
                && let Some(key) = #section::BOOTSTRAP.first()
            {
                id = Some(format!("{}.{}", #key, key));
            }
        },
        FieldKind::Leaf { .. } if field.bootstrap => quote! {
            if id.is_none() {
                id = Some(#key.to_string());
            }
        },
        FieldKind::Leaf { .. } => TokenStream::new(),
    }
}
