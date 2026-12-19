//! Reference and world query commands.

use openfnv_core::FormId;

use super::{axis_value, flag};
use crate::ObscriptCommand;
use crate::ScriptAngles;
use crate::error::ScriptError;
use crate::vm::command::{CommandContext, ExecuteCommand};

/// Returns the distance between the owner and another reference.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x001,
    name = "GetDistance",
    owner,
    description = "Get the distance between two references.",
    docs = "https://geckwiki.com/index.php/GetDistance",
    audit = "openfnv-obscript/src/vm/command/commands/query.rs;openfnv-obscript/src/tests/mod.rs"
)]
struct GetDistance {
    /// Target reference whose position is compared with the owner.
    #[arg(reference)]
    target: FormId,
}

impl ExecuteCommand for GetDistance {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        let owner = context.owner()?;
        let left = context.host.reference_position(owner)?;
        let right = context.host.reference_position(self.target)?;
        let dx = f64::from(left.x - right.x);
        let dy = f64::from(left.y - right.y);
        let dz = f64::from(left.z - right.z);

        Ok((dx * dx + dy * dy + dz * dz).sqrt())
    }
}

/// Returns one position axis of the owning reference.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x006, name = "GetPos", owner, console_result = axis, description = "Get a reference's position on an axis.", docs = "https://geckwiki.com/index.php/GetPos", audit = "openfnv-obscript/src/vm/command/commands/query.rs;openfnv-obscript/src/tests/mod.rs")]
struct GetPos {
    /// Requested `X`, `Y` or `Z` axis byte.
    #[arg(axis)]
    axis: u8,
}

impl ExecuteCommand for GetPos {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        let position = context.host.reference_position(context.owner()?)?;
        let angles = ScriptAngles {
            x: f64::from(position.x),
            y: f64::from(position.y),
            z: f64::from(position.z),
        };

        Ok(axis_value(self.axis, angles))
    }
}

/// Returns the owner reference value encoded as script double bits.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x0ce,
    name = "GetSelf",
    owner,
    alias = "this",
    description = "Get the calling reference.",
    docs = "https://geckwiki.com/index.php/GetSelf",
    audit = "openfnv-obscript/src/vm/command/commands/query.rs;openfnv-obscript/src/tests/mod.rs"
)]
struct GetSelf {}

impl ExecuteCommand for GetSelf {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        Ok(crate::vm::reference::encode_form(context.owner()?))
    }
}

/// Returns whether the owning reference is disabled.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x023,
    name = "GetDisabled",
    owner,
    description = "Check whether a reference is disabled.",
    docs = "https://geckwiki.com/index.php/GetDisabled",
    audit = "openfnv-obscript/src/vm/command/commands/query.rs;openfnv-obscript/src/tests/mod.rs"
)]
struct GetDisabled {}

impl ExecuteCommand for GetDisabled {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        let owner = context.owner()?;

        Ok(flag(context.host.reference_disabled(owner)?))
    }
}

/// Returns whether the owning reference is in an interior cell.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x12c,
    name = "IsInInterior",
    owner,
    description = "Check whether in an interior cell.",
    docs = "https://geckwiki.com/index.php/IsInInterior",
    audit = "openfnv-obscript/src/vm/command/commands/query.rs;openfnv-obscript/src/tests/mod.rs"
)]
struct IsInInterior {}

impl ExecuteCommand for IsInInterior {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        let owner = context.owner()?;

        context.host.is_in_interior(owner).map(flag)
    }
}

/// Returns the owner scale.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x018,
    name = "GetScale",
    owner,
    description = "Get a reference's scale.",
    docs = "https://geckwiki.com/index.php/GetScale",
    audit = "openfnv-obscript/src/vm/command/commands/query.rs;openfnv-obscript/src/tests/mod.rs"
)]
struct GetScale {}

impl ExecuteCommand for GetScale {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        let owner = context.owner()?;

        context.host.reference_scale(owner).map(f64::from)
    }
}

/// Returns one loaded game-setting value by editor ID.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x100,
    name = "GetGameSetting",
    alias = "GetGS",
    description = "Get a game setting value.",
    docs = "https://geckwiki.com/index.php/GetGameSetting",
    audit = "openfnv-obscript/src/vm/command/commands/query.rs;openfnv-obscript/src/tests/mod.rs"
)]
struct GetGameSetting {
    /// Editor ID of the setting to query.
    #[arg(string)]
    name: String,
}

impl ExecuteCommand for GetGameSetting {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        Ok(context
            .host
            .game_setting_value(&self.name)
            .and_then(|value| value.script_number())
            .unwrap_or(0.0))
    }
}

/// Returns the elapsed script seconds value.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x00c,
    name = "GetSecondsPassed",
    description = "Get seconds passed since the last script.",
    docs = "https://geckwiki.com/index.php/GetSecondsPassed",
    audit = "openfnv-obscript/src/vm/command/commands/query.rs;openfnv-obscript/src/tests/mod.rs"
)]
struct GetSecondsPassed {}

impl ExecuteCommand for GetSecondsPassed {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        Ok(context.host.seconds_passed())
    }
}

/// Returns the current game hour as a fractional value.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x012,
    name = "GetCurrentTime",
    description = "Get the current game hour.",
    docs = "https://geckwiki.com/index.php/GetCurrentTime",
    audit = "openfnv-obscript/src/vm/command/commands/query.rs;openfnv-obscript/src/tests/primitives.rs"
)]
struct GetCurrentTime {}

impl ExecuteCommand for GetCurrentTime {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        Ok(f64::from(context.host.game_time().hours()))
    }
}

/// Returns one global variable value, or minus one when missing.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x04a,
    name = "GetGlobalValue",
    description = "Get a global variable's value.",
    docs = "https://geckwiki.com/index.php/GetGlobalValue",
    audit = "openfnv-obscript/src/vm/command/commands/query.rs;openfnv-obscript/src/tests/primitives.rs"
)]
struct GetGlobalValue {
    /// Form ID resolved from the referenced-object table; non-global or
    /// missing forms return minus one.
    #[arg(reference)]
    global: FormId,
}

impl ExecuteCommand for GetGlobalValue {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        match context.host.global_value(self.global) {
            Ok(value) => Ok(value),
            Err(ScriptError::MissingReference) => Ok(-1.0),
            Err(error) => Err(error),
        }
    }
}

/// Returns a random integer from zero through ninety-nine.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x04d,
    name = "GetRandomPercent",
    description = "Get a random integer from 0 to 99.",
    docs = "https://geckwiki.com/index.php/GetRandomPercent",
    audit = "openfnv-obscript/src/vm/command/commands/query.rs;openfnv-obscript/src/tests/primitives.rs"
)]
struct GetRandomPercent {}

impl ExecuteCommand for GetRandomPercent {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        Ok(f64::from(context.host.random_percent()))
    }
}

/// Returns the current day of week, with Sunday as zero.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x0aa,
    name = "GetDayOfWeek",
    description = "Get the current day of the week.",
    docs = "https://geckwiki.com/index.php/GetDayOfWeek",
    audit = "openfnv-obscript/src/vm/command/commands/query.rs;openfnv-obscript/src/tests/primitives.rs"
)]
struct GetDayOfWeek {}

impl ExecuteCommand for GetDayOfWeek {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        Ok(f64::from(context.host.day_of_week()))
    }
}

/// Returns whether rain is currently active.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x03e,
    name = "IsRaining",
    description = "Check whether it is raining.",
    docs = "https://geckwiki.com/index.php/IsRaining",
    audit = "openfnv-obscript/src/vm/command/commands/query.rs;openfnv-obscript/src/tests/mod.rs"
)]
struct IsRaining {}

impl ExecuteCommand for IsRaining {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        Ok(flag(context.host.is_raining()))
    }
}

/// Returns whether snow is currently active.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x04b,
    name = "IsSnowing",
    description = "Check whether it is snowing.",
    docs = "https://geckwiki.com/index.php/IsSnowing",
    audit = "openfnv-obscript/src/vm/command/commands/query.rs;openfnv-obscript/src/tests/mod.rs"
)]
struct IsSnowing {}

impl ExecuteCommand for IsSnowing {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        Ok(flag(context.host.is_snowing()))
    }
}

/// Returns the active weather transition percentage.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x094,
    name = "GetCurrentWeatherPercent",
    alias = "getweatherpct",
    description = "Get the current weather transition percent.",
    docs = "https://geckwiki.com/index.php/GetCurrentWeatherPercent",
    audit = "openfnv-obscript/src/vm/command/commands/query.rs;openfnv-obscript/src/tests/mod.rs"
)]
struct GetCurrentWeatherPercent {}

impl ExecuteCommand for GetCurrentWeatherPercent {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        Ok(f64::from(context.host.weather_percent()))
    }
}

/// Returns whether a weather form is the current weather.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x095,
    name = "GetIsCurrentWeather",
    alias = "getweather",
    description = "Check the active weather form.",
    docs = "https://geckwiki.com/index.php/GetIsCurrentWeather",
    audit = "openfnv-obscript/src/vm/command/commands/query.rs;openfnv-obscript/src/tests/mod.rs"
)]
struct GetIsCurrentWeather {
    /// Weather form to compare with the active weather.
    #[arg(reference)]
    weather: FormId,
}

impl ExecuteCommand for GetIsCurrentWeather {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        Ok(flag(context.host.current_weather() == Some(self.weather)))
    }
}
