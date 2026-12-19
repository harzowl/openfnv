#![deny(unsafe_code)]

//! Compiled ObScript runtime, command host and quest script scheduler.
//!
//! The crate owns bytecode decoding, postfix expression evaluation, local
//! variable storage, quest delays and script-written reference state. The
//! game session supplies player pose, weather and interior state through
//! [`ScriptView`] and executes the runtime through [`ScriptRuntime`].

mod actor_state;
mod command_parameter;
mod command_status;
mod command_table;
mod error;
mod host;
mod inventory;
mod random;
mod runtime;
mod state;
mod variables;
mod vm;

pub use openfnv_obscript_derive::ObscriptCommand;

pub use openfnv_data::ActorValue;

pub use command_parameter::{CommandArgument, CommandParameter, CommandParameterKind};
pub use command_status::{CommandBlocker, CommandStatus};
pub use command_table::{CommandInfo, CommandScope, CommandTable, command_table};

/// Returns the canonical names of all registered ObScript runtime commands.
#[must_use]
pub fn registered_script_commands() -> Vec<&'static str> {
    vm::command::registered_script_commands()
}

/// Returns the derived argument schema for one registered script command.
#[must_use]
pub fn script_command_arguments(name: &str) -> Option<&'static [CommandArgument]> {
    vm::command::script_command_arguments(name)
}

pub use error::ScriptError;
pub use host::{
    ActiveActivator, ActorFactionEditHost, ActorFactionQueryHost, ActorHost, ActorQueryHost,
    ActorStateEditHost, ActorValueEditHost, InventoryHost, ScriptAngles, ScriptHost, ScriptView,
    TypedItemFilter, WorldEditHost, WorldHost, WorldQueryHost,
};
pub use inventory::{InventorySnapshot, InventoryStack, ReferenceInventorySnapshot};
pub use runtime::ScriptRuntime;
pub use state::{TimeMultiplierAction, WeatherAction};
pub use variables::{ScriptLocalsView, ScriptVariableKind, ScriptVariableValue, ShowVarsSnapshot};

#[cfg(test)]
mod tests;
