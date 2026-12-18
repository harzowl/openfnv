#![deny(unsafe_code)]

//! Derive macros for typed ObScript command definitions.
//!
//! A command struct owns its opcode metadata, argument schema, automatic
//! registration and parser generation. The runtime discovers registered
//! commands without a hand-maintained list.

mod expand;
mod model;

use proc_macro::TokenStream;

/// Derives an ObScript command from a named-field struct.
///
/// `#[command(index = 0x006, name = "GetPos", owner)]` supplies the metadata.
/// Each field uses `#[arg(axis)]`, `#[arg(reference)]`, `#[arg(string)]`,
/// `#[arg(actor_value)]`,
/// `#[arg(number)]` or `#[arg(integer)]`, optionally with `optional, default = ...`.
/// The derive generates decoding and registers the command automatically.
#[proc_macro_derive(ObscriptCommand, attributes(command, arg))]
pub fn derive_obscript_command(input: TokenStream) -> TokenStream {
    let parsed = syn::parse_macro_input!(input as syn::DeriveInput);
    let expanded = model::parse(parsed).and_then(expand::expand);

    match expanded {
        Ok(tokens) => tokens.into(),
        Err(error) => error.to_compile_error().into(),
    }
}
