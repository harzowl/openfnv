#![deny(unsafe_code)]

//! Compiled ObScript runtime, command host and quest script scheduler.
//!
//! The crate owns bytecode decoding, postfix expression evaluation, local
//! variable storage, quest delays and script-written reference state. The
//! game session supplies player pose, weather and interior state through
//! [`ScriptView`] and executes the runtime through [`ScriptRuntime`].

mod command_table;
mod error;
mod host;
mod runtime;
mod state;
mod vm;

pub use openfnv_obscript_derive::ObscriptCommand;

pub use command_table::{
    CommandInfo, CommandParameter, CommandParameterKind, CommandScope, CommandTable, command_table,
};
pub use error::ScriptError;
pub use host::{ActiveActivator, ScriptAngles, ScriptHost, ScriptView};
pub use runtime::ScriptRuntime;
pub use state::WeatherAction;

#[cfg(test)]
mod tests;
