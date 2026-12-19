//! Reference and world query commands.

use openfnv_core::FormId;

use super::{axis_value, flag};
use crate::ObscriptCommand;
use crate::ScriptAngles;
use crate::error::ScriptError;
use crate::vm::command::{CommandContext, ExecuteCommand};

/// Returns the distance between the owner and another reference.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x001, name = "GetDistance", owner)]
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
#[command(index = 0x006, name = "GetPos", owner, console_result = axis)]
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
#[command(index = 0x0ce, name = "GetSelf", owner)]
struct GetSelf {}

impl ExecuteCommand for GetSelf {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        Ok(crate::vm::reference::encode_form(context.owner()?))
    }
}

/// Returns whether the owning reference is disabled.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x023, name = "GetDisabled", owner)]
struct GetDisabled {}

impl ExecuteCommand for GetDisabled {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        let owner = context.owner()?;

        Ok(flag(context.host.reference_disabled(owner)?))
    }
}

/// Returns whether the owning reference is in an interior cell.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x12c, name = "IsInInterior", owner)]
struct IsInInterior {}

impl ExecuteCommand for IsInInterior {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        let owner = context.owner()?;

        context.host.is_in_interior(owner).map(flag)
    }
}

/// Returns the owner scale.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x018, name = "GetScale", owner)]
struct GetScale {}

impl ExecuteCommand for GetScale {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        let owner = context.owner()?;

        context.host.reference_scale(owner).map(f64::from)
    }
}

/// Returns one loaded game-setting value by editor ID.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x100, name = "GetGameSetting")]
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
#[command(index = 0x00c, name = "GetSecondsPassed")]
struct GetSecondsPassed {}

impl ExecuteCommand for GetSecondsPassed {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        Ok(context.host.seconds_passed())
    }
}

/// Returns the current game hour as a fractional value.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x012, name = "GetCurrentTime")]
struct GetCurrentTime {}

impl ExecuteCommand for GetCurrentTime {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        Ok(f64::from(context.host.game_time().hours()))
    }
}

/// Returns one global variable value, or minus one when missing.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x04a, name = "GetGlobalValue")]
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
#[command(index = 0x04d, name = "GetRandomPercent")]
struct GetRandomPercent {}

impl ExecuteCommand for GetRandomPercent {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        Ok(f64::from(context.host.random_percent()))
    }
}

/// Returns the current day of week, with Sunday as zero.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x0aa, name = "GetDayOfWeek")]
struct GetDayOfWeek {}

impl ExecuteCommand for GetDayOfWeek {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        Ok(f64::from(context.host.day_of_week()))
    }
}

/// Returns whether rain is currently active.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x03e, name = "IsRaining")]
struct IsRaining {}

impl ExecuteCommand for IsRaining {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        Ok(flag(context.host.is_raining()))
    }
}

/// Returns whether snow is currently active.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x04b, name = "IsSnowing")]
struct IsSnowing {}

impl ExecuteCommand for IsSnowing {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        Ok(flag(context.host.is_snowing()))
    }
}

/// Returns the active weather transition percentage.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x094, name = "GetCurrentWeatherPercent")]
struct GetCurrentWeatherPercent {}

impl ExecuteCommand for GetCurrentWeatherPercent {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        Ok(f64::from(context.host.weather_percent()))
    }
}

/// Returns whether a weather form is the current weather.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x095, name = "GetIsCurrentWeather")]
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
