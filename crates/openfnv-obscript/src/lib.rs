#![deny(unsafe_code)]

//! Compiled ObScript runtime, command host and quest script scheduler.
//!
//! The crate owns bytecode decoding, postfix expression evaluation, local
//! variable storage, quest delays and script-written reference state. The
//! game session supplies player pose, weather and interior state through
//! [`ScriptView`] and executes the runtime through [`ScriptRuntime`].

mod error;
mod host;
mod runtime;
mod vm;

pub use error::ScriptError;
pub use host::{ActiveActivator, ScriptHost, ScriptView};
pub use runtime::ScriptRuntime;

#[cfg(test)]
mod tests;
