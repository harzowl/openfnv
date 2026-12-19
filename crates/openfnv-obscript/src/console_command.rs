//! Declarative console command definitions and execution.

use std::collections::HashSet;
use std::sync::OnceLock;

use openfnv_core::FormId;
use openfnv_data::ActorValue;

use crate::command_parameter::CommandArgument;
use crate::error::ScriptError;
use crate::vm::command::CommandMetadata;

/// One parsed console argument passed to a command definition.
#[derive(Debug, Clone, PartialEq)]
pub enum ConsoleArgument {
    /// Free-form text token.
    Text {
        /// Original token text after tokenization.
        value: String,
    },

    /// Finite numeric literal.
    Number {
        /// Parsed numeric value.
        value: f64,
    },

    /// Raw axis selector byte.
    Axis {
        /// Axis selector byte accepted by scripts.
        axis: u8,
    },

    /// Actor value selected by its label.
    ActorValue {
        /// Actor value resolved from its console label.
        value: ActorValue,
    },

    /// Form resolved from a FormID or loaded form name.
    Reference {
        /// Loaded form ID resolved from the console token.
        reference: FormId,
    },
}

/// How one console invocation formats a script command's numeric result.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConsoleDisplay {
    /// Mutating command with no numeric output.
    Silent,

    /// Boolean result printed as zero or one.
    Flag {
        /// Label printed before the zero or one value.
        label: String,
    },

    /// Integral result printed with a label.
    Integer {
        /// Label printed before the integral value.
        label: String,
    },

    /// Floating-point result printed with two decimals.
    Float {
        /// Label printed before the numeric value.
        label: String,
    },

    /// Mode toggle result printed as an enabled or disabled sentence.
    Mode {
        /// Mode name used in the outcome sentence.
        label: String,
    },

    /// Encoded form result printed as `Reference = FORMID`.
    Reference,
}

impl ConsoleDisplay {
    /// Formats one command result line, or `None` when the command is silent.
    #[must_use]
    pub fn format(self, value: f64) -> Option<String> {
        match self {
            Self::Silent => None,
            Self::Flag { label } => Some(format!("{label} = {}", i64::from(value != 0.0))),
            Self::Integer { label } => Some(format!("{label} = {}", value as i64)),
            Self::Float { label } => Some(format!("{label} = {value:.2}")),
            Self::Mode { label } => {
                let state = if value != 0.0 { "enabled" } else { "disabled" };

                Some(format!("{label} mode {state}."))
            }
            Self::Reference => Some(format!("Reference = {:08X}", value.to_bits() as u32)),
        }
    }
}

/// Numeric result and console formatting metadata from a script command.
#[derive(Debug, Clone, PartialEq)]
pub struct ConsoleCommandOutput {
    /// Numeric value returned by the script command.
    pub value: f64,

    /// Console result formatting metadata.
    pub display: ConsoleDisplay,
}

/// Result produced by executing one console command definition.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConsoleOutcome {
    /// Lines printed to the console output buffer.
    pub lines: Vec<String>,

    /// Whether the command completed without a failure message.
    pub success: bool,

    /// Optional toast queued by a host-facing command.
    pub toast: Option<String>,

    /// Whether the command mutated the live settings view.
    pub settings_changed: bool,

    /// Whether the command requested closing the console overlay.
    pub close_console: bool,
}

impl ConsoleOutcome {
    /// Builds a successful outcome carrying optional output lines.
    #[must_use]
    pub fn ok(lines: Vec<String>) -> Self {
        Self {
            lines,
            success: true,
            toast: None,
            settings_changed: false,
            close_console: false,
        }
    }

    /// Builds a silent successful outcome.
    #[must_use]
    pub fn done() -> Self {
        Self::ok(Vec::new())
    }

    /// Builds a failed outcome carrying failure output lines.
    #[must_use]
    pub fn failed(lines: Vec<String>) -> Self {
        Self {
            lines,
            success: false,
            toast: None,
            settings_changed: false,
            close_console: false,
        }
    }

    /// Builds a failed outcome with one error line.
    #[must_use]
    pub fn error(message: impl Into<String>) -> Self {
        Self::failed(vec![message.into()])
    }

    /// Marks that the command mutated the live settings view.
    #[must_use]
    pub fn with_settings_change(mut self) -> Self {
        self.settings_changed = true;

        self
    }

    /// Marks that the command requested closing the console overlay.
    #[must_use]
    pub fn with_close_console(mut self) -> Self {
        self.close_console = true;

        self
    }

    /// Attaches one top-right toast message to this outcome.
    #[must_use]
    pub fn with_toast(mut self, message: impl Into<String>) -> Self {
        self.toast = Some(message.into());

        self
    }
}

/// Host operations available to console-only command definitions.
pub trait ConsoleHost {
    /// Centers the player on a named cell or worldspace.
    fn center_on_cell(&mut self, name: &str) -> bool;

    /// Centers the player on exterior grid coordinates.
    fn center_on_exterior(&mut self, x: i32, y: i32) -> bool;

    /// Centers the player on exterior grid coordinates in a named worldspace.
    fn center_on_world(&mut self, worldspace: &str, x: i32, y: i32) -> bool;

    /// Selects the console reference target.
    fn set_selected_reference(&mut self, reference: Option<FormId>);

    /// Returns the console-selected reference.
    fn selected_reference(&self) -> Option<FormId>;

    /// Deletes one reference and clears selection when it matched.
    fn delete_reference(&mut self, reference: FormId) -> bool;

    /// Toggles free-flight collision.
    fn toggle_flying(&mut self);

    /// Formats the retail help listing for an optional query.
    fn help_lines(&mut self, query: &str) -> Vec<String>;

    /// Formats reference and item script variables or global listings.
    fn show_vars(&mut self, owner: FormId) -> Vec<String>;

    /// Toggles quest script processing and returns the new state.
    fn toggle_scripts(&mut self) -> Option<bool>;

    /// Formats one reference inventory listing.
    fn inventory_lines(&mut self, owner: FormId) -> Vec<String>;

    /// Saves the session under an optional name.
    fn save_game(&mut self, name: Option<&str>) -> ConsoleOutcome;

    /// Loads the session from an optional save name.
    fn load_game(&mut self, name: Option<&str>) -> ConsoleOutcome;

    /// Assigns one loaded game setting.
    fn set_game_setting(&mut self, name: &str, value: &str) -> ConsoleOutcome;

    /// Assigns one original INI setting name.
    fn set_ini_setting(&mut self, name: &str, value: &str) -> ConsoleOutcome;

    /// Reads one original INI setting name.
    fn get_ini_setting(&mut self, name: &str) -> ConsoleOutcome;

    /// Refreshes the live settings view from its saved baseline.
    fn refresh_ini(&mut self) -> ConsoleOutcome;

    /// Snapshots the live settings view.
    fn save_ini(&mut self) -> ConsoleOutcome;

    /// Toggles player invulnerability and returns the new state.
    fn toggle_invulnerable(&mut self) -> Option<bool>;

    /// Formats detailed actor-value layers.
    fn actor_value_info(&mut self, target: FormId, value: ActorValue) -> ConsoleOutcome;
}

/// Runtime host and owner passed to one console command implementation.
pub struct ConsoleCommandContext<'a> {
    /// Console host receiving state changes and queries.
    host: &'a mut dyn ConsoleHost,

    /// Owning reference selected by the console invocation.
    owner: Option<FormId>,
}

impl<'a> ConsoleCommandContext<'a> {
    /// Builds a context over one console host and owner.
    pub(crate) fn new(host: &'a mut dyn ConsoleHost, owner: Option<FormId>) -> Self {
        Self { host, owner }
    }

    /// Returns the console host.
    #[must_use]
    pub fn host_mut(&mut self) -> &mut dyn ConsoleHost {
        self.host
    }

    /// Returns the owning reference when one was selected.
    #[must_use]
    pub const fn owner(&self) -> Option<FormId> {
        self.owner
    }
}

/// Metadata decoded by one console-only command definition.
pub trait ConsoleCommand: CommandMetadata + Sized {
    /// Retail console opcode.
    const OPCODE: u16;

    /// Builds the typed command from pre-resolved console arguments.
    fn decode_console(args: &[ConsoleArgument]) -> Result<Self, ScriptError>;
}

/// Executes one typed console-only command against a console host.
pub trait ExecuteConsoleCommand {
    /// Runs the command and returns the console outcome.
    fn execute(
        self,
        context: &mut ConsoleCommandContext<'_>,
    ) -> Result<ConsoleOutcome, ScriptError>;
}

/// Rejects a missing owner when one command requires an owning reference.
pub(crate) fn check_command_owner<T: CommandMetadata>(
    owner: Option<FormId>,
) -> Result<(), ScriptError> {
    if T::OWNER && owner.is_none() {
        return Err(ScriptError::MissingOwner);
    }

    Ok(())
}

/// Runner function stored by one console command registration.
type ConsoleRunner = fn(
    &[ConsoleArgument],
    Option<FormId>,
    &mut dyn ConsoleHost,
) -> Result<ConsoleOutcome, ScriptError>;

/// One console-only command registration collected from its definition.
pub struct ConsoleCommandRegistration {
    /// Declarative command metadata.
    pub(crate) definition: CommandDefinition,

    /// Decodes and executes the command when implemented.
    run: Option<ConsoleRunner>,
}

impl ConsoleCommandRegistration {
    /// Builds a registration or declaration for one derived console command.
    const fn from_parts<T: ConsoleCommand>(
        unimplemented: bool,
        run: Option<ConsoleRunner>,
    ) -> Self {
        Self {
            definition: CommandDefinition {
                scope: crate::CommandScope::Console,
                opcode: T::OPCODE,
                name: T::NAME,
                owner: T::OWNER,
                arguments: T::ARGS,
                unimplemented,
            },
            run,
        }
    }

    /// Builds a runnable registration for one derived console command.
    pub const fn new<T: ConsoleCommand + ExecuteConsoleCommand>() -> Self {
        Self::from_parts::<T>(false, Some(run_console::<T>))
    }

    /// Builds a non-runnable declaration for one console command.
    pub const fn unimplemented<T: ConsoleCommand>() -> Self {
        Self::from_parts::<T>(true, None)
    }
}

inventory::collect!(ConsoleCommandRegistration);

/// One declarative command definition exposed to parsers and checks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CommandDefinition {
    /// Retail table that owns the definition.
    pub scope: crate::CommandScope,

    /// Retail opcode in the table's code space.
    pub opcode: u16,

    /// Canonical command name.
    pub name: &'static str,

    /// Whether execution requires an owning reference.
    pub owner: bool,

    /// Derived positional argument schema.
    pub arguments: &'static [CommandArgument],

    /// Whether the definition is explicit non-runnable state.
    pub unimplemented: bool,
}

/// Runs one typed console command after enforcing its owner requirement.
fn run_console<T: ConsoleCommand + ExecuteConsoleCommand>(
    args: &[ConsoleArgument],
    owner: Option<FormId>,
    host: &mut dyn ConsoleHost,
) -> Result<ConsoleOutcome, ScriptError> {
    check_command_owner::<T>(owner)?;

    let command = T::decode_console(args)?;
    let mut context = ConsoleCommandContext::new(host, owner);

    command.execute(&mut context)
}

/// Registry state for console command definitions.
struct ConsoleRegistry {
    /// Implemented commands indexed by lowercase canonical name.
    implemented: std::collections::HashMap<String, &'static ConsoleCommandRegistration>,

    /// All declared definitions indexed by lowercase canonical name.
    declared: std::collections::HashMap<String, &'static ConsoleCommandRegistration>,
}

/// Lazily collected console command registry.
static REGISTRY: OnceLock<Result<ConsoleRegistry, &'static str>> = OnceLock::new();

/// Collects console definitions and rejects duplicate opcodes or names.
fn registry() -> Result<&'static ConsoleRegistry, &'static str> {
    REGISTRY
        .get_or_init(|| {
            let mut implemented = std::collections::HashMap::new();
            let mut declared = std::collections::HashMap::new();
            let mut opcodes = HashSet::new();
            let mut names = HashSet::new();

            for registration in inventory::iter::<ConsoleCommandRegistration> {
                let definition = &registration.definition;

                if !opcodes.insert(definition.opcode) {
                    return Err(definition.name);
                }

                if !names.insert(definition.name.to_ascii_lowercase()) {
                    return Err(definition.name);
                }

                declared.insert(
                    definition.name.to_ascii_lowercase(),
                    registration as &'static ConsoleCommandRegistration,
                );

                if !definition.unimplemented {
                    implemented.insert(definition.name.to_ascii_lowercase(), registration);
                }
            }

            Ok(ConsoleRegistry {
                implemented,
                declared,
            })
        })
        .as_ref()
        .map_err(|name| *name)
}

/// Finds one declared console command definition by canonical name.
pub(crate) fn registration(name: &str) -> Option<&'static ConsoleCommandRegistration> {
    registry()
        .ok()?
        .declared
        .get(&name.to_ascii_lowercase())
        .copied()
}

/// Returns every declared console-scope command definition.
pub(crate) fn declared_definitions() -> Vec<CommandDefinition> {
    inventory::iter::<ConsoleCommandRegistration>
        .into_iter()
        .map(|registration| registration.definition)
        .collect()
}

/// Returns every declared console-scope command name.
pub(crate) fn declared_console_commands() -> Vec<&'static str> {
    inventory::iter::<ConsoleCommandRegistration>
        .into_iter()
        .map(|registration| registration.definition.name)
        .collect()
}

/// Returns every implemented console-scope command name.
pub(crate) fn registered_console_commands() -> Vec<&'static str> {
    inventory::iter::<ConsoleCommandRegistration>
        .into_iter()
        .filter(|registration| !registration.definition.unimplemented)
        .map(|registration| registration.definition.name)
        .collect()
}

/// Executes one implemented console-scope definition by name.
pub(crate) fn execute(
    name: &str,
    args: &[ConsoleArgument],
    owner: Option<FormId>,
    host: &mut dyn ConsoleHost,
) -> Option<Result<ConsoleOutcome, ScriptError>> {
    let registry = registry().ok()?;
    let registration = registry.implemented.get(&name.to_ascii_lowercase())?;
    let run = registration.run?;

    Some(run(args, owner, host))
}
