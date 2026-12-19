//! Declarative ObScript command registry and dispatch.

pub(crate) mod args;
mod commands;

use std::collections::{HashMap, HashSet};
use std::sync::OnceLock;

use openfnv_core::FormId;
use openfnv_data::Script;

use super::bytecode::FIRST_FUNCTION;
use super::locals::Locals;
use crate::ScriptHost;
use crate::error::ScriptError;

/// Decodes one command struct from its packed parameter bytes.
pub(crate) trait ObscriptCommand: Sized {
    /// Relative gameplay function index.
    const INDEX: u16;

    /// Canonical command name used by registry validation.
    const NAME: &'static str;

    /// Whether execution requires an owning reference.
    const OWNER: bool;

    /// Derived positional argument schema.
    const ARGS: &'static [crate::CommandArgument];

    /// Reads the command's fields from packed script arguments.
    fn decode(
        params: &[u8],
        script: &Script,
        locals: &Locals,
        host: &mut dyn ScriptHost,
    ) -> Result<Self, ScriptError>;
}

/// Executes one typed command against a script host.
pub(crate) trait ExecuteCommand {
    /// Runs the command and returns its numeric script result.
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError>;
}

/// Runtime host and owner passed to a command implementation.
pub(crate) struct CommandContext<'a> {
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

/// One command's runtime registration entry.
pub(crate) struct CommandRegistration {
    /// Relative gameplay function index.
    pub(crate) index: u16,

    /// Canonical command name.
    pub(crate) name: &'static str,

    /// Derived positional argument schema.
    pub(crate) arguments: &'static [crate::CommandArgument],

    /// Decodes and executes the command.
    pub(crate) run: CommandRunner,
}

impl CommandRegistration {
    /// Builds a registration for one derived command type.
    pub(crate) const fn new<T: ObscriptCommand + ExecuteCommand>() -> Self {
        Self {
            index: T::INDEX,
            name: T::NAME,
            arguments: T::ARGS,
            run: run::<T>,
        }
    }
}

inventory::collect!(CommandRegistration);

/// Commands indexed by relative gameplay function number.
struct CommandRegistry {
    /// Registered commands by function index.
    commands: HashMap<u16, &'static CommandRegistration>,
}

impl CommandRegistry {
    /// Collects inventory registrations and rejects duplicate indices or names.
    fn collect() -> Result<Self, ScriptError> {
        let mut commands = HashMap::new();
        let mut names = HashSet::new();

        for registration in inventory::iter::<CommandRegistration> {
            if commands.insert(registration.index, registration).is_some() {
                return Err(ScriptError::DuplicateCommand {
                    index: registration.index,
                });
            }

            if !names.insert(registration.name) {
                return Err(ScriptError::DuplicateCommandName {
                    name: registration.name,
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

    (registration.run)(params, script, locals, host, owner)
}

/// Returns the canonical names of all registered runtime commands.
pub(crate) fn registered_script_commands() -> Vec<&'static str> {
    inventory::iter::<CommandRegistration>
        .into_iter()
        .map(|registration| registration.name)
        .collect()
}

/// Returns the derived argument schema for one registered runtime command.
pub(crate) fn script_command_arguments(name: &str) -> Option<&'static [crate::CommandArgument]> {
    inventory::iter::<CommandRegistration>
        .into_iter()
        .find(|registration| registration.name.eq_ignore_ascii_case(name))
        .map(|registration| registration.arguments)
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
