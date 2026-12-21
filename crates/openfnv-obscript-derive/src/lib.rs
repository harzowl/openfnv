#![deny(unsafe_code)]

//! Derive macros for typed ObScript command definitions.
//!
//! A command struct owns its opcode metadata, argument schema, automatic
//! registration and parser generation. The runtime discovers registered
//! commands without a hand-maintained list.

mod attribute;
mod blockers;
mod expand;
mod field;
mod metadata;
mod model;

use proc_macro::TokenStream;

/// Derives an ObScript command declaration from a named-field struct.
///
/// Script commands use `#[command(index = ..., name = "...", alias = "...",
/// description = "...", docs = "https://...", audit = "owner;test")]`; console
/// commands add `console, opcode = ...`; parser keywords use `parser, opcode =
/// ..., unimplemented`. Each field uses `#[arg(axis)]`, `#[arg(reference)]`,
/// `#[arg(string)]`, `#[arg(weather)]`, `#[arg(actor_value)]`, `#[arg(number)]`
/// or `#[arg(integer)]`, optionally with `optional, default = ...`. Non-runnable
/// declarations use `unimplemented` plus `blocked = ...`, `unused` or parser
/// scope, and carry fallback `parameters = [(type_id, optional, "Label")]`.
/// The derive generates metadata, decoding and automatic registration.
#[proc_macro_derive(ObscriptCommand, attributes(command, arg))]
pub fn derive_obscript_command(input: TokenStream) -> TokenStream {
    let parsed = syn::parse_macro_input!(input as syn::DeriveInput);
    let expanded = model::Command::parse(parsed).and_then(model::Command::expand);

    match expanded {
        Ok(tokens) => tokens.into(),
        Err(error) => error.to_compile_error().into(),
    }
}
