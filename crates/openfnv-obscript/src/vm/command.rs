//! Declarative ObScript command registry and dispatch.

pub(crate) mod args;
pub(crate) mod arguments;
mod commands;
mod declarations;

use std::collections::{HashMap, HashSet};
use std::sync::OnceLock;

use openfnv_core::FormId;
use openfnv_data::Script;

use super::bytecode::FIRST_FUNCTION;
use super::locals::Locals;
use crate::ScriptHost;
use crate::command::console::{
    ConsoleArgument, ConsoleCommandOutput, ConsoleDisplay, check_command_owner,
};
use crate::command::definition::CommandDefinition;
use crate::command::parameter::{CommandArgument, CommandParameterDescriptor};
use crate::command::status::{CommandBlocker, CommandStatus};
use crate::error::ScriptError;

/// Metadata shared by every declarative console, script and parser command.
pub trait CommandMetadata {
    /// Canonical command name used by registry validation.
    const NAME: &'static str;

    /// Retail short alias, or an empty string when absent.
    const ALIAS: &'static str;

    /// Retail help description, possibly empty for non-runnable entries.
    const DESCRIPTION: &'static str;

    /// Public documentation link for the command.
    const DOCUMENTATION: &'static str;

    /// Audit status of the declaration.
    const STATUS: CommandStatus;

    /// Prerequisite subsystem for blocked declarations.
    const BLOCKER: Option<CommandBlocker>;

    /// Owning and test source paths separated by `;` for runnable commands.
    const AUDIT: &'static str;

    /// Whether execution requires an owning reference.
    const OWNER: bool;

    /// Derived positional argument schema.
    const ARGS: &'static [CommandArgument];

    /// Fallback parameter descriptors for non-runnable declarations.
    const PARAMETERS: &'static [CommandParameterDescriptor];
}

/// Decodes one command struct from its packed parameter bytes.
pub trait ObscriptCommand: CommandMetadata + Sized {
    /// Relative gameplay function index.
    const INDEX: u16;

    /// Reads the command's fields from packed script arguments.
    fn decode(
        params: &[u8],
        script: &Script,
        locals: &Locals,
        host: &mut dyn ScriptHost,
    ) -> Result<Self, ScriptError>;

    /// Reads the command's fields from pre-resolved console arguments.
    fn decode_console(args: &[ConsoleArgument]) -> Result<Self, ScriptError>;

    /// Returns how a console invocation formats this command's result.
    fn console_display(&self) -> ConsoleDisplay;
}

/// Decoded argument record shared by commands with identical parameter shapes.
pub trait CompositeCommandArgs: Sized {
    /// Declared required argument count.
    const REQUIRED: u16;

    /// Declared total argument count.
    const TOTAL: u16;

    /// Derived positional argument schema.
    const ARGS: &'static [CommandArgument];

    /// Decodes fields from an already counted argument reader.
    fn decode_fields(
        args: &mut args::ArgumentReader<'_>,
        script: &Script,
        locals: &Locals,
        host: &mut dyn ScriptHost,
    ) -> Result<Self, ScriptError>;

    /// Decodes fields from pre-resolved console arguments.
    fn decode_console_fields(args: &[ConsoleArgument]) -> Result<Self, ScriptError>;

    /// Decodes the record from packed script parameter bytes.
    fn decode(
        params: &[u8],
        script: &Script,
        locals: &Locals,
        host: &mut dyn ScriptHost,
    ) -> Result<Self, ScriptError> {
        let mut args = args::ArgumentReader::for_command(params, Self::REQUIRED, Self::TOTAL)?;
        let value = Self::decode_fields(&mut args, script, locals, host)?;
        args.finish()?;

        Ok(value)
    }

    /// Decodes the record from pre-resolved console arguments.
    fn decode_console(args: &[ConsoleArgument]) -> Result<Self, ScriptError> {
        Self::decode_console_fields(args)
    }
}

/// Executes one typed command against a script host.
pub trait ExecuteCommand {
    /// Runs the command and returns its numeric script result.
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError>;
}

/// Runtime host and owner passed to one command implementation.
pub struct CommandContext<'a> {
    /// Script host receiving state changes and queries.
    pub(crate) host: &'a mut dyn ScriptHost,

    /// Owning reference when the script line had a reference prefix.
    pub(crate) owner: Option<FormId>,
}

impl CommandContext<'_> {
    /// Returns the owning reference or reports a missing owner error.
    pub(crate) fn owner(&self) -> Result<FormId, ScriptError> {
        self.owner.ok_or(ScriptError::MissingOwner)
    }
}

/// Decodes and executes one registered command.
type CommandRunner =
    fn(&[u8], &Script, &Locals, &mut dyn ScriptHost, Option<FormId>) -> Result<f64, ScriptError>;

/// Decodes and executes one script command from console arguments.
type ConsoleRunner = fn(
    &[ConsoleArgument],
    Option<FormId>,
    &mut dyn ScriptHost,
) -> Result<ConsoleCommandOutput, ScriptError>;

/// Function pointers and index dispatched for one registered command.
struct CommandRunnerState {
    /// Relative gameplay function index.
    index: u16,

    /// Decodes and executes the script bytecode command.
    run: CommandRunner,

    /// Decodes and executes the command from console arguments.
    run_console: Option<ConsoleRunner>,
}

/// One command's runtime registration entry.
pub struct CommandRegistration {
    /// Declarative command metadata.
    definition: CommandDefinition,

    /// Index and runner function pointers.
    runner: CommandRunnerState,
}

impl CommandRegistration {
    /// Builds a registration or non-runnable declaration for one command type.
    const fn from_parts<T: ObscriptCommand>(
        unimplemented: bool,
        run: CommandRunner,
        run_console: Option<ConsoleRunner>,
    ) -> Self {
        Self {
            definition: CommandDefinition::from_metadata::<T>(
                crate::CommandScope::Script,
                FIRST_FUNCTION + T::INDEX,
                unimplemented,
            ),
            runner: CommandRunnerState {
                index: T::INDEX,
                run,
                run_console,
            },
        }
    }

    /// Builds a registration for one derived command type.
    pub const fn new<T: ObscriptCommand + ExecuteCommand>() -> Self {
        Self::from_parts::<T>(false, run::<T>, Some(run_console::<T>))
    }

    /// Builds a non-runnable declaration for one derived command type.
    pub const fn unimplemented<T: ObscriptCommand>() -> Self {
        Self::from_parts::<T>(true, not_implemented::<T>, None)
    }
}

inventory::collect!(CommandRegistration);

/// Commands indexed by relative gameplay function number.
struct CommandRegistry {
    /// Registered implemented commands by function index.
    commands: HashMap<u16, &'static CommandRegistration>,
}

impl CommandRegistry {
    /// Collects inventory registrations and rejects duplicate indices or names.
    fn collect() -> Result<Self, ScriptError> {
        let mut commands = HashMap::new();
        let mut names = HashSet::new();

        for registration in inventory::iter::<CommandRegistration> {
            if !names.insert(registration.definition.name) {
                return Err(ScriptError::DuplicateCommandName {
                    name: registration.definition.name,
                });
            }

            if !registration.definition.ownership.unimplemented
                && commands
                    .insert(registration.runner.index, registration)
                    .is_some()
            {
                return Err(ScriptError::DuplicateCommand {
                    index: registration.runner.index,
                });
            }
        }

        Ok(Self { commands })
    }
}

/// Lazily collected command registry shared by all script runs.
static REGISTRY: OnceLock<Result<CommandRegistry, ScriptError>> = OnceLock::new();

/// Returns the collected registry or its duplicate-registration failure.
fn registry() -> Result<&'static CommandRegistry, ScriptError> {
    let result = REGISTRY.get_or_init(CommandRegistry::collect);

    result.as_ref().map_err(|error| *error)
}

/// Executes one command call and returns its numeric result.
pub(crate) fn call_function(
    code: u16,
    owner: Option<FormId>,
    params: &[u8],
    script: &Script,
    locals: &Locals,
    host: &mut dyn ScriptHost,
) -> Result<f64, ScriptError> {
    let index = code
        .checked_sub(FIRST_FUNCTION)
        .ok_or(ScriptError::UnsupportedCommand { code })?;
    let registration = registry()?
        .commands
        .get(&index)
        .ok_or(ScriptError::UnsupportedCommand { code })?;

    (registration.runner.run)(params, script, locals, host, owner)
}

/// Returns the canonical names of all implemented script commands.
pub(crate) fn registered_script_commands() -> Vec<&'static str> {
    inventory::iter::<CommandRegistration>
        .into_iter()
        .filter(|registration| !registration.definition.ownership.unimplemented)
        .map(|registration| registration.definition.name)
        .collect()
}

/// Returns the canonical names of all declared script commands.
pub(crate) fn declared_script_commands() -> Vec<&'static str> {
    inventory::iter::<CommandRegistration>
        .into_iter()
        .map(|registration| registration.definition.name)
        .collect()
}

/// Returns the derived argument schema for one runnable script command.
pub(crate) fn script_command_arguments(name: &str) -> Option<&'static [CommandArgument]> {
    command_registration(name)
        .filter(|registration| !registration.definition.ownership.unimplemented)
        .map(|registration| registration.definition.schema.arguments)
}

/// Finds one declared script command by canonical name.
fn command_registration(name: &str) -> Option<&'static CommandRegistration> {
    inventory::iter::<CommandRegistration>
        .into_iter()
        .find(|registration| registration.definition.name.eq_ignore_ascii_case(name))
}

impl ConsoleCommandOutput {
    /// Executes one script command from pre-resolved console arguments.
    pub(crate) fn execute_console_command(
        name: &str,
        args: &[ConsoleArgument],
        owner: Option<FormId>,
        host: &mut dyn ScriptHost,
    ) -> Option<Result<Self, ScriptError>> {
        let registration = command_registration(name)?;

        if registration.definition.ownership.unimplemented {
            return Some(Err(ScriptError::UnsupportedCommand {
                code: registration.definition.opcode,
            }));
        }

        let run = registration.runner.run_console?;

        Some(run(args, owner, host))
    }
}

impl CommandDefinition {
    /// Returns every declared script command definition.
    pub(crate) fn script_declarations() -> Vec<Self> {
        inventory::iter::<CommandRegistration>
            .into_iter()
            .map(|registration| registration.definition)
            .collect()
    }
}

/// Returns whether a gameplay function index has a registered command.
pub(crate) fn function_supported(index: u16) -> bool {
    registry().is_ok_and(|registry| registry.commands.contains_key(&index))
}

/// Validates the collected registry; used by command registry tests.
#[cfg(test)]
pub(crate) fn validate_registry() -> Result<(), ScriptError> {
    registry().map(|_| ())
}

/// Runs one decoded command after enforcing its owner requirement.
fn run<T: ObscriptCommand + ExecuteCommand>(
    params: &[u8],
    script: &Script,
    locals: &Locals,
    host: &mut dyn ScriptHost,
    owner: Option<FormId>,
) -> Result<f64, ScriptError> {
    if T::OWNER && owner.is_none() {
        return Err(ScriptError::MissingOwner);
    }

    let command = T::decode(params, script, locals, host)?;
    let mut context = CommandContext { host, owner };

    command.execute(&mut context)
}

/// Runs one unimplemented script command through the normal unsupported path.
fn not_implemented<T: ObscriptCommand>(
    _params: &[u8],
    _script: &Script,
    _locals: &Locals,
    _host: &mut dyn ScriptHost,
    _owner: Option<FormId>,
) -> Result<f64, ScriptError> {
    Err(ScriptError::UnsupportedCommand {
        code: FIRST_FUNCTION + T::INDEX,
    })
}

/// Runs one decoded script command from console arguments.
fn run_console<T: ObscriptCommand + ExecuteCommand>(
    args: &[ConsoleArgument],
    owner: Option<FormId>,
    host: &mut dyn ScriptHost,
) -> Result<ConsoleCommandOutput, ScriptError> {
    check_command_owner::<T>(owner)?;

    let command = T::decode_console(args)?;
    let display = command.console_display();
    let mut context = CommandContext { host, owner };
    let value = command.execute(&mut context)?;

    Ok(ConsoleCommandOutput { value, display })
}
