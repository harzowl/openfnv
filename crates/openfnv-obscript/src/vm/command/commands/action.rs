//! State-changing reference, quest and weather commands.

use crate::vm::command::arguments::*;
use openfnv_core::{FormId, Seconds};

use crate::ObscriptCommand;
use crate::error::ScriptError;
use crate::vm::command::{CommandContext, ExecuteCommand};

/// Enables the owning reference with an optional fade flag.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x021,
    name = "Enable",
    owner,
    description = "Enable a reference.",
    docs = "https://geckwiki.com/index.php/Enable",
    audit = "openfnv-obscript/src/vm/command/commands/action.rs;openfnv-obscript/src/tests/mod.rs"
)]
struct Enable {
    /// Optional non-zero fade argument.
    #[arg(integer, optional, default = 0)]
    fade: i32,
}

impl ExecuteCommand for Enable {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context
            .host
            .set_reference_enabled(context.owner()?, true, self.fade != 0)?;

        Ok(0.0)
    }
}

/// Disables the owning reference with an optional fade flag.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x022,
    name = "Disable",
    owner,
    description = "Disable a reference.",
    docs = "https://geckwiki.com/index.php/Disable",
    audit = "openfnv-obscript/src/vm/command/commands/action.rs;openfnv-obscript/src/tests/mod.rs"
)]
struct Disable {
    /// Optional non-zero fade argument.
    #[arg(integer, optional, default = 0)]
    fade: i32,
}

impl ExecuteCommand for Disable {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context
            .host
            .set_reference_enabled(context.owner()?, false, self.fade != 0)?;

        Ok(0.0)
    }
}

/// Sets the global time multiplier and optional audio ignore flag.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x186,
    name = "SetGlobalTimeMultiplier",
    alias = "sgtm",
    description = "Set the global time multiplier.",
    docs = "https://geckwiki.com/index.php/SetGlobalTimeMultiplier",
    audit = "openfnv-obscript/src/vm/command/commands/action.rs;openfnv-obscript/src/tests/primitives.rs"
)]
struct SetGlobalTimeMultiplier {
    /// New global time multiplier.
    #[arg(number)]
    multiplier: f64,

    /// Optional non-zero flag keeping audio unaffected by the multiplier.
    #[arg(integer, optional, default = 0)]
    ignore_audio: i32,
}

impl ExecuteCommand for SetGlobalTimeMultiplier {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context
            .host
            .set_time_multiplier(self.multiplier as f32, self.ignore_audio != 0)?;

        Ok(0.0)
    }
}

/// Sets a quest's script processing delay.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x1dc,
    name = "SetQuestDelay",
    description = "Set a quest's script delay.",
    docs = "https://geckwiki.com/index.php/SetQuestDelay",
    audit = "openfnv-obscript/src/vm/command/commands/action.rs;openfnv-obscript/src/tests/scheduler.rs"
)]
struct SetQuestDelay {
    /// Quest reference whose delay changes.
    #[arg(reference)]
    quest: FormId,

    /// New delay in seconds.
    #[arg(number)]
    delay: DelayArg,
}

impl ExecuteCommand for SetQuestDelay {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context
            .host
            .set_quest_delay(self.quest, Seconds::new(self.delay.value() as f32))?;

        Ok(0.0)
    }
}

/// Requests a weather change with an override flag.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x104, name = "SetWeather", console_result = silent, alias = "sw", description = "Sets the active weather to the specified type", docs = "https://geckwiki.com/index.php/SetWeather", audit = "openfnv-obscript/src/vm/command/commands/action.rs;openfnv-obscript/src/tests/mod.rs")]
struct SetWeather {
    /// Weather reference to switch to.
    #[arg(weather)]
    weather: FormId,

    /// Optional non-zero value overriding competing weather changes.
    #[arg(number, optional, default = 0.0)]
    flag: FloatFlagArg,
}

impl ExecuteCommand for SetWeather {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context
            .host
            .set_weather(self.weather, self.flag.value() != 0.0)?;

        Ok(0.0)
    }
}

/// Immediately forces a weather form.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x12d, name = "ForceWeather", console_result = silent, alias = "fw", description = "Forces the active weather to the specified type, without transition.", docs = "https://geckwiki.com/index.php/ForceWeather", audit = "openfnv-obscript/src/vm/command/commands/action.rs;openfnv-obscript/src/tests/mod.rs")]
struct ForceWeather {
    /// Weather reference to force.
    #[arg(weather)]
    weather: FormId,

    /// Optional non-zero value pinning the forced weather override.
    #[arg(integer, optional, default = 0)]
    flag: FlagArg,
}

impl ExecuteCommand for ForceWeather {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context
            .host
            .force_weather(self.weather, self.flag.value() != 0)?;

        Ok(0.0)
    }
}

/// Releases a pinned weather override.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x158, name = "ReleaseWeatherOverride", console_result = silent, alias = "rwo", description = "Release the pinned weather override.", docs = "https://geckwiki.com/index.php/ReleaseWeatherOverride", audit = "openfnv-obscript/src/vm/command/commands/action.rs;openfnv-obscript/src/tests/mod.rs")]
struct ReleaseWeatherOverride {}

impl ExecuteCommand for ReleaseWeatherOverride {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context.host.release_weather_override().map(|()| 0.0)
    }
}
