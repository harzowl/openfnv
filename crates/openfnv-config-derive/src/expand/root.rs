//! Generate the root command, loader, documentation and schema validation.

use proc_macro2::TokenStream;
use quote::quote;
use syn::{Ident, LitStr};

use crate::model::Schema;

/// Builds the unique check, `SECTIONS`, `markdown`, `command` and the loaders.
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
    let command = command_fn(&env_prefix);
    let load = load_fn(file_name, &file);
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

/// Builds `command`, adding `--config` and `--set` on top of the field flags.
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
                        .help("TOML config file. Defaults to the platform config directory."),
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

/// Builds `try_load_from` (rewrite `--set`, parse, read TOML, merge) and `load`.
fn load_fn(file_name: &Ident, file: &LitStr) -> TokenStream {
    quote! {
        /// Parses settings from explicit arguments instead of the process arguments.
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
            let config = matches.get_one::<std::path::PathBuf>("config").cloned();
            let explicit = config.is_some();
            let config_path = config.unwrap_or_else(|| {
                ::openfnv_config::default_config_path(#file)
            });
            let text = ::openfnv_config::read_config(&config_path, explicit)?;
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
