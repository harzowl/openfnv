//! Console command dispatch through canonical command definitions.

use openfnv_core::{FormId, GameTime};
use openfnv_obscript::{
    CommandArgument, CommandParameterKind, CommandScope, ConsoleArgument, ScriptError,
};
use openfnv_render::RenderSettings;

use super::CommandResult;
use super::parser::{Invocation, PLAYER_REFERENCE};
use super::types::GlobalName;
use crate::{DataDirectory, SessionHost};

/// Player base form used by ownership arguments when `player` is named.
const PLAYER_BASE: FormId = FormId::from_raw(0x0000_0007);

/// Host resources handed to one console command.
pub(crate) struct ConsoleContext<'a> {
    /// Session receiving command side effects.
    pub(crate) host: &'a mut SessionHost,

    /// Data directory for save commands.
    pub(crate) data: Option<&'a DataDirectory>,

    /// Live settings view for original INI-name commands.
    pub(crate) settings: Option<&'a mut RenderSettings>,
}

impl Invocation {
    /// Dispatches this parsed invocation through its canonical command definition.
    pub(super) fn execute(
        self,
        host: &mut SessionHost,
        data: Option<&DataDirectory>,
        settings: Option<&mut RenderSettings>,
    ) -> CommandResult {
        let name = self.command.name.as_str();
        let Some(definition) = openfnv_obscript::CommandDefinition::find(name) else {
            return not_implemented(name);
        };

        if definition.ownership.unimplemented {
            return not_implemented(name);
        }

        let context = ConsoleContext {
            host,
            data,
            settings,
        };
        let arguments = match prepare_arguments(&self, definition.schema.arguments, &context) {
            Ok(arguments) => arguments,
            Err(result) => return result,
        };

        dispatch(name, self.owner, definition.scope, &arguments, context)
    }
}

/// Dispatches one resolved command invocation by definition scope.
fn dispatch(
    name: &str,
    owner: Option<FormId>,
    scope: CommandScope,
    arguments: &[ConsoleArgument],
    context: ConsoleContext<'_>,
) -> CommandResult {
    match scope {
        CommandScope::Console => run_console_scope(name, owner, arguments, context),
        CommandScope::Script => run_script_scope(name, owner, arguments, context),
        CommandScope::Parser => not_implemented(name),
    }
}

/// Executes one console-scope command definition through the host adapter.
fn run_console_scope(
    name: &str,
    owner: Option<FormId>,
    arguments: &[ConsoleArgument],
    context: ConsoleContext<'_>,
) -> CommandResult {
    let ConsoleContext {
        host,
        data,
        settings,
    } = context;
    let mut runtime = super::host::HostConsole::new(host, data, settings);

    match openfnv_obscript::ConsoleOutcome::builder()
        .name(name)
        .args(arguments)
        .owner(owner)
        .host(&mut runtime)
        .build()
    {
        Some(Ok(outcome)) => outcome,
        Some(Err(error)) => error_result(name, error),
        None => not_implemented(name),
    }
}

/// Executes one script-scope command definition through the session runtime.
fn run_script_scope(
    name: &str,
    owner: Option<FormId>,
    arguments: &[ConsoleArgument],
    context: ConsoleContext<'_>,
) -> CommandResult {
    let ConsoleContext { host, .. } = context;
    let Some(session) = host.session.as_mut() else {
        return CommandResult::done();
    };

    match session.execute_console_command(name, arguments, owner) {
        Some(Ok(output)) => {
            let value = output.value;

            CommandResult::ok(output.display.format(value).into_iter().collect())
        }
        Some(Err(error)) => error_result(name, error),
        None => not_implemented(name),
    }
}

/// Sets the session clock from a `set gamehour to <value>` statement.
pub(crate) fn run_set(global: GlobalName, value: f64, host: &mut SessionHost) -> CommandResult {
    let hours = value as f32;

    if !hours.is_finite() {
        return CommandResult::error("Invalid numeric value.");
    }

    match global {
        GlobalName::GameHour => {
            if let Some(session) = host.session.as_mut() {
                session.set_game_hour(GameTime::from_hours(hours));
            }

            CommandResult::done()
        }
    }
}

/// Builds the standard not-implemented failure for one retail command name.
fn not_implemented(name: &str) -> CommandResult {
    CommandResult::error(format!("Command \"{name}\" is not implemented."))
}

/// Maps one script failure to the console response text.
fn error_result(name: &str, error: ScriptError) -> CommandResult {
    match error {
        ScriptError::MissingReference | ScriptError::MissingOwner => {
            CommandResult::error("Unknown reference.")
        }
        ScriptError::BadArguments => CommandResult::error("Invalid arguments."),
        ScriptError::UnsupportedCommand { .. } => not_implemented(name),
        _ => CommandResult::error("Command failed."),
    }
}

/// Converts parsed invocation values into resolved command arguments.
fn prepare_arguments(
    invocation: &Invocation,
    schema: &[CommandArgument],
    context: &ConsoleContext<'_>,
) -> Result<Vec<ConsoleArgument>, CommandResult> {
    let mut arguments = Vec::with_capacity(invocation.arguments.len());

    for (index, value) in invocation.arguments.iter().enumerate() {
        let Some(argument) = schema.get(index) else {
            return Err(invalid_arguments());
        };

        arguments.push(prepare_argument(value, argument, context)?);
    }

    Ok(arguments)
}

/// Resolves one parsed console value according to its command argument kind.
fn prepare_argument(
    value: &super::types::ArgumentValue,
    argument: &CommandArgument,
    context: &ConsoleContext<'_>,
) -> Result<ConsoleArgument, CommandResult> {
    match argument.kind {
        CommandParameterKind::Reference => prepare_reference(value, argument, context),
        CommandParameterKind::Weather => prepare_weather(value, context),
        CommandParameterKind::String | CommandParameterKind::Other { .. } => {
            Ok(ConsoleArgument::Text {
                value: value.text().ok_or_else(invalid_arguments)?.to_string(),
            })
        }
        CommandParameterKind::Integer | CommandParameterKind::Float => {
            Ok(ConsoleArgument::Number {
                value: value.number().ok_or_else(invalid_arguments)?,
            })
        }
        CommandParameterKind::Axis => prepare_axis(value),
        CommandParameterKind::ActorValue => Ok(ConsoleArgument::ActorValue {
            value: value.actor_value().ok_or_else(invalid_arguments)?,
        }),
    }
}

/// Resolves one form or owner argument to a loaded form ID.
fn prepare_reference(
    value: &super::types::ArgumentValue,
    argument: &CommandArgument,
    context: &ConsoleContext<'_>,
) -> Result<ConsoleArgument, CommandResult> {
    let query = value.text().ok_or_else(invalid_arguments)?;
    let form = resolve_form(context, query, argument.name == "Owner")
        .ok_or_else(|| CommandResult::error(format!("Unknown reference: {query}")))?;

    Ok(ConsoleArgument::Reference { reference: form })
}

/// Resolves one weather argument to a loaded weather form ID.
fn prepare_weather(
    value: &super::types::ArgumentValue,
    context: &ConsoleContext<'_>,
) -> Result<ConsoleArgument, CommandResult> {
    let query = value.text().ok_or_else(invalid_arguments)?;
    let form = resolve_weather(context, query)
        .ok_or_else(|| CommandResult::error(format!("Weather not found: {query}")))?;

    Ok(ConsoleArgument::Reference { reference: form })
}

/// Converts one parsed axis token to its script selector byte.
fn prepare_axis(value: &super::types::ArgumentValue) -> Result<ConsoleArgument, CommandResult> {
    let axis = value.axis().ok_or_else(invalid_arguments)?;
    let byte = match axis.label() {
        "x" => b'X',
        "y" => b'Y',
        "z" => b'Z',
        _ => return Err(invalid_arguments()),
    };

    Ok(ConsoleArgument::Axis { axis: byte })
}

/// Builds the standard invalid-arguments failure.
fn invalid_arguments() -> CommandResult {
    CommandResult::error("Invalid arguments.")
}

/// Resolves one console form query against the loaded world.
fn resolve_form(context: &ConsoleContext<'_>, query: &str, owner_field: bool) -> Option<FormId> {
    if query.eq_ignore_ascii_case("player") {
        return Some(if owner_field {
            PLAYER_BASE
        } else {
            PLAYER_REFERENCE
        });
    }

    let session = context.host.session.as_ref()?;

    session.with_world(|world| world.form_by_query(query))
}

/// Resolves one console weather query against the loaded world.
fn resolve_weather(context: &ConsoleContext<'_>, query: &str) -> Option<FormId> {
    let session = context.host.session.as_ref()?;

    session.with_world(|world| world.weather_form_by_query(query))
}
