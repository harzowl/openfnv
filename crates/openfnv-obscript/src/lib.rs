#![deny(unsafe_code)]

//! Compiled ObScript runtime, command host and quest script scheduler.
//!
//! The crate owns bytecode decoding, postfix expression evaluation, local
//! variable storage, quest delays and script-written reference state. The
//! game session supplies player pose, weather and interior state through
//! [`ScriptView`] and executes the runtime through [`ScriptRuntime`].

extern crate self as openfnv_obscript;

mod actor_state;
mod command_definition;
mod command_parameter;
mod command_status;
mod command_table;
mod console_command;
mod error;
mod host;
mod inventory;
mod parser_command;
mod random;
mod runtime;
mod state;
mod variables;
mod vm;

pub use openfnv_obscript_derive::ObscriptCommand;

pub use openfnv_data::ActorValue;
pub use openfnv_data::Script;

pub use command_definition::CommandDefinition;
pub use command_parameter::{
    CommandArgument, CommandParameter, CommandParameterDescriptor, CommandParameterKind,
};
pub use command_status::{CommandBlocker, CommandStatus};
pub use command_table::{CommandInfo, CommandScope, CommandTable, command_table};
pub use console_command::{
    ConsoleArgument, ConsoleCommand, ConsoleCommandContext, ConsoleCommandOutput,
    ConsoleCommandRegistration, ConsoleDisplay, ConsoleHost, ConsoleOutcome, ExecuteConsoleCommand,
};

/// Returns the canonical names of all registered ObScript runtime commands.
#[must_use]
pub fn registered_script_commands() -> Vec<&'static str> {
    vm::command::registered_script_commands()
}

/// Returns the canonical names of all implemented console-only commands.
#[must_use]
pub fn registered_console_commands() -> Vec<&'static str> {
    console_command::registered_console_commands()
}

/// Returns the canonical names of all declared script commands.
#[must_use]
pub fn declared_script_commands() -> Vec<&'static str> {
    vm::command::declared_script_commands()
}

/// Returns the canonical names of all declared console-only commands.
#[must_use]
pub fn declared_console_commands() -> Vec<&'static str> {
    console_command::declared_console_commands()
}

/// Returns the derived argument schema for one registered script command.
#[must_use]
pub fn script_command_arguments(name: &str) -> Option<&'static [CommandArgument]> {
    vm::command::script_command_arguments(name)
}

/// Returns the derived argument schema for any runnable declared command.
#[must_use]
pub fn command_arguments(name: &str) -> Option<&'static [CommandArgument]> {
    let table = command_table();
    let definition = table
        .script_definition(name)
        .or_else(|| table.console_definition(name))?;

    if definition.unimplemented || definition.scope == CommandScope::Parser {
        return None;
    }

    Some(definition.arguments)
}

/// Returns one declared command definition by canonical name.
#[must_use]
pub fn command_definition(name: &str) -> Option<CommandDefinition> {
    let table = command_table();

    table
        .script_definition(name)
        .or_else(|| table.console_definition(name))
        .or_else(|| table.parser_definition(name))
        .copied()
}

/// Returns every declared script, console and parser command definition.
#[must_use]
pub fn command_definitions() -> Vec<CommandDefinition> {
    command_table().definitions().to_vec()
}

/// Executes one implemented console-scope command definition.
#[must_use]
pub fn execute_console_command(
    name: &str,
    args: &[ConsoleArgument],
    owner: Option<openfnv_core::FormId>,
    host: &mut dyn ConsoleHost,
) -> Option<Result<ConsoleOutcome, ScriptError>> {
    console_command::execute(name, args, owner, host)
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

/// Derive macro support types, not part of the public API.
#[doc(hidden)]
pub mod __command_support {
    pub use openfnv_data::Script;

    pub use crate::command_parameter::{
        CommandArgument, CommandParameterDescriptor, CommandParameterKind,
    };
    pub use crate::command_status::{CommandBlocker, CommandStatus};
    pub use crate::console_command::{
        ConsoleArgument, ConsoleCommand, ConsoleCommandContext, ConsoleCommandRegistration,
        ConsoleDisplay, ConsoleHost, ConsoleOutcome, ExecuteConsoleCommand,
    };
    pub use crate::error::ScriptError;
    pub use crate::parser_command::{ParserCommand, ParserCommandRegistration};
    pub use crate::vm::command::args::ArgumentReader;
    pub use crate::vm::command::{
        CommandContext, CommandMetadata, CommandRegistration, ExecuteCommand, ObscriptCommand,
    };
    pub use crate::vm::locals::Locals;
}
