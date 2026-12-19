//! Generation of declarative command metadata constants.

use proc_macro2::TokenStream;
use quote::quote;
use syn::Ident;

use crate::model::{ArgKind, Command, CommandStatus};

/// Builds the shared `CommandMetadata` implementation for one command.
pub(crate) fn metadata_impl(command: &Command) -> TokenStream {
    let name = &command.name;
    let command_name = &command.command_name;
    let alias = &command.alias;
    let description = &command.description;
    let documentation = &command.documentation;
    let audit = &command.audit;
    let owner = command.owner;
    let status = status_tokens(&command.status);
    let blocker = blocker_tokens(command, &command.status);
    let arguments = argument_schema(command);
    let parameters = parameter_schema(command);

    quote! {
        impl ::openfnv_obscript::__command_support::CommandMetadata for #name {
            const NAME: &'static str = #command_name;
            const ALIAS: &'static str = #alias;
            const DESCRIPTION: &'static str = #description;
            const DOCUMENTATION: &'static str = #documentation;
            const STATUS: ::openfnv_obscript::__command_support::CommandStatus = #status;
            const BLOCKER: Option<::openfnv_obscript::__command_support::CommandBlocker> = #blocker;
            const AUDIT: &'static str = #audit;
            const OWNER: bool = #owner;
            const ARGS: &'static [::openfnv_obscript::__command_support::CommandArgument] = &[#(#arguments),*];
            const PARAMETERS: &'static [::openfnv_obscript::__command_support::CommandParameterDescriptor] = &[#(#parameters),*];
        }
    }
}

/// Emits one audit status expression.
fn status_tokens(status: &CommandStatus) -> TokenStream {
    match status {
        CommandStatus::Implemented => {
            quote!(::openfnv_obscript::__command_support::CommandStatus::Implemented)
        }
        CommandStatus::Blocked => {
            quote!(::openfnv_obscript::__command_support::CommandStatus::Blocked)
        }
        CommandStatus::Unused => {
            quote!(::openfnv_obscript::__command_support::CommandStatus::Unused)
        }
        CommandStatus::Parser => {
            quote!(::openfnv_obscript::__command_support::CommandStatus::Parser)
        }
    }
}

/// Emits one optional blocker expression.
fn blocker_tokens(command: &Command, status: &CommandStatus) -> TokenStream {
    if *status != CommandStatus::Blocked {
        return quote!(None);
    }

    let Some(blocker) = command.blocker.as_deref() else {
        return quote!(None);
    };
    let variant = blocker_variant(blocker);
    let variant = Ident::new(variant, proc_macro2::Span::call_site());

    quote!(Some(::openfnv_obscript::__command_support::CommandBlocker::#variant))
}

/// Maps one blocker token to its runtime enum variant name.
fn blocker_variant(blocker: &str) -> &'static str {
    match blocker {
        "inventory" => "Inventory",
        "quests" => "Quests",
        "combat" => "Combat",
        "ai" => "Ai",
        "ui" => "Ui",
        "renderer" => "Renderer",
        "audio" => "Audio",
        "physics" => "Physics",
        "world" => "World",
        "settings" => "Settings",
        "script" => "Script",
        "attachments" => "Attachments",
        "ownership" => "Ownership",
        "crime" => "Crime",
        "progression" => "Progression",
        "leveled_actors" => "LeveledActors",
        _ => "Inventory",
    }
}

/// Generates one public argument descriptor per derived command field.
fn argument_schema(command: &Command) -> Vec<TokenStream> {
    command
        .fields
        .iter()
        .map(|field| {
            let name = argument_name(&field.ident);
            let kind = argument_kind(field.kind);
            let optional = field.optional;

            quote! {
                ::openfnv_obscript::__command_support::CommandArgument {
                    name: #name,
                    kind: #kind,
                    optional: #optional,
                }
            }
        })
        .collect()
}

/// Generates fallback parameter descriptors declared on non-runnable commands.
fn parameter_schema(command: &Command) -> Vec<TokenStream> {
    command
        .parameters
        .iter()
        .map(|parameter| {
            let type_id = parameter.type_id;
            let optional = parameter.optional;
            let label = &parameter.label;

            quote! {
                ::openfnv_obscript::__command_support::CommandParameterDescriptor {
                    kind: ::openfnv_obscript::__command_support::CommandParameterKind::from_type_id(#type_id),
                    optional: #optional,
                    label: #label,
                }
            }
        })
        .collect()
}

/// Converts a snake_case field identifier to its PascalCase hint name.
fn argument_name(ident: &Ident) -> String {
    let text = ident.to_string();
    let mut name = String::with_capacity(text.len());

    for part in text.split('_').filter(|part| !part.is_empty()) {
        let mut chars = part.chars();

        if let Some(first) = chars.next() {
            name.extend(first.to_uppercase());
            name.extend(chars.flat_map(char::to_lowercase));
        }
    }

    name
}

/// Maps one derive argument kind to its public parameter category.
fn argument_kind(kind: ArgKind) -> TokenStream {
    match kind {
        ArgKind::Axis => quote!(::openfnv_obscript::__command_support::CommandParameterKind::Axis),
        ArgKind::Reference => {
            quote!(::openfnv_obscript::__command_support::CommandParameterKind::Reference)
        }
        ArgKind::Weather => {
            quote!(::openfnv_obscript::__command_support::CommandParameterKind::Weather)
        }
        ArgKind::String => {
            quote!(::openfnv_obscript::__command_support::CommandParameterKind::String)
        }
        ArgKind::Number => {
            quote!(::openfnv_obscript::__command_support::CommandParameterKind::Float)
        }
        ArgKind::Integer => {
            quote!(::openfnv_obscript::__command_support::CommandParameterKind::Integer)
        }
        ArgKind::ActorValue => {
            quote!(::openfnv_obscript::__command_support::CommandParameterKind::ActorValue)
        }
        ArgKind::Short => {
            quote!(::openfnv_obscript::__command_support::CommandParameterKind::Integer)
        }
    }
}
