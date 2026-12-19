//! Generates command impls and automatic inventory registrations.

use proc_macro2::TokenStream;
use quote::quote;
use syn::Ident;

use crate::model::{ArgKind, Command, Field};

/// Expands one parsed command into an implementation and registration.
pub(crate) fn expand(command: Command) -> syn::Result<TokenStream> {
    let name = &command.name;
    let generated = command_impl(&command)?;

    Ok(quote! {
        #generated

        inventory::submit! {
            crate::vm::command::CommandRegistration::new::<#name>()
        }
    })
}

/// Generates the command implementation with its decoded field bindings.
fn command_impl(command: &Command) -> syn::Result<TokenStream> {
    let name = &command.name;
    let index = command.index;
    let command_name = &command.command_name;
    let owner = command.owner;
    let arguments = argument_schema(command);
    let decode = decode_body(command)?;

    Ok(quote! {
        impl crate::vm::command::ObscriptCommand for #name {
            const INDEX: u16 = #index;
            const NAME: &'static str = #command_name;
            const OWNER: bool = #owner;
            const ARGS: &'static [crate::CommandArgument] = &[#(#arguments),*];

            fn decode(
                params: &[u8],
                script: &openfnv_data::Script,
                locals: &crate::vm::locals::Locals,
                host: &mut dyn crate::ScriptHost,
            ) -> Result<Self, crate::error::ScriptError> #decode
        }
    })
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
                crate::CommandArgument {
                    name: #name,
                    kind: #kind,
                    optional: #optional,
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
        ArgKind::Axis => quote!(crate::CommandParameterKind::Axis),
        ArgKind::Reference => quote!(crate::CommandParameterKind::Reference),
        ArgKind::String => quote!(crate::CommandParameterKind::String),
        ArgKind::Number => quote!(crate::CommandParameterKind::Float),
        ArgKind::Integer => quote!(crate::CommandParameterKind::Integer),
        ArgKind::ActorValue => quote!(crate::CommandParameterKind::ActorValue),
    }
}

/// Generates the decoder body, including bindings and struct construction.
fn decode_body(command: &Command) -> syn::Result<TokenStream> {
    let name = &command.name;
    let required = u16::try_from(
        command
            .fields
            .iter()
            .take_while(|field| !field.optional)
            .count(),
    )
    .map_err(|_| syn::Error::new(name.span(), "too many required arguments"))?;
    let total = u16::try_from(command.fields.len())
        .map_err(|_| syn::Error::new(name.span(), "too many arguments"))?;
    let mut bindings = Vec::with_capacity(command.fields.len());
    let mut field_names = Vec::with_capacity(command.fields.len());

    for field in &command.fields {
        let ident = &field.ident;
        let expression = decode_expression(field);
        bindings.push(quote! { let #ident = #expression; });
        field_names.push(ident);
    }

    Ok(quote! {
        {
            let mut args = crate::vm::command::args::ArgumentReader::new(params, #required, #total)?;
            #(#bindings)*
            args.finish()?;

            Ok(Self { #(#field_names),* })
        }
    })
}

/// Emits the reader call for one field, including optional default handling.
fn decode_expression(field: &Field) -> TokenStream {
    let value = match field.kind {
        ArgKind::Axis => quote!(args.next_axis()?),
        ArgKind::Reference => quote!(args.next_reference(script, locals)?),
        ArgKind::String => quote!(args.next_string()?),
        ArgKind::Number => quote!(args.next_number(script, locals, host)?),
        ArgKind::Integer => quote!(args.next_integer(script, locals, host)?),
        ArgKind::ActorValue => quote!(args.next_actor_value()?),
    };

    if !field.optional {
        return value;
    }

    let default = field
        .default
        .as_ref()
        .expect("optional fields were validated to have a default");

    quote!(if args.has_next() { #value } else { #default })
}
