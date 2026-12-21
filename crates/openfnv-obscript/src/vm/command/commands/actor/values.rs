//! Actor-value and health commands.

use super::super::prelude::*;

/// Reads the computed value for one actor-value index, including runtime layers.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x00e, name = "GetActorValue", owner, console_result = actor_value, alias = "GetAV", description = "Get an actor value. [player.getav luck]", docs = "https://geckwiki.com/index.php/GetActorValue", audit = "openfnv-obscript/src/vm/command/commands/actor/values.rs;openfnv-obscript/src/tests/actor_commands.rs")]
struct GetActorValue {
    /// Actor value index selected by the compiler.
    #[arg(actor_value)]
    value: ActorValue,
}

impl ExecuteCommand for GetActorValue {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        let value = context.host.actor_value(context.owner()?, self.value)?;

        Ok(f64::from(value))
    }
}

/// Sets one actor value's base value.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x00f, name = "SetActorValue", owner, console_result = silent, alias = "SetAV", description = "Set an actor value. [player.setav luck, 75]", docs = "https://geckwiki.com/index.php/SetActorValue", audit = "openfnv-obscript/src/vm/command/commands/actor/values.rs;openfnv-host/src/tests/console/actors/mod.rs")]
struct SetActorValue {
    /// Actor value index selected by the compiler.
    #[arg(actor_value)]
    value: ActorValue,

    /// New base value.
    #[arg(integer)]
    amount: AmountArg,
}

impl ExecuteCommand for SetActorValue {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context
            .host
            .set_actor_value(context.owner()?, self.value, self.amount.value() as f32)?;

        Ok(0.0)
    }
}

/// Adds a permanent delta to one actor value.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x010, name = "ModActorValue", owner, console_result = silent, alias = "ModAV", description = "Modify an actor value. [player.modav luck, -10]", docs = "https://geckwiki.com/index.php/ModActorValue", audit = "openfnv-obscript/src/vm/command/commands/actor/values.rs;openfnv-obscript/src/tests/actor_commands.rs")]
struct ModActorValue {
    /// Actor value index selected by the compiler.
    #[arg(actor_value)]
    value: ActorValue,

    /// Signed delta applied to the permanent layer.
    #[arg(integer)]
    amount: AmountArg,
}

impl ExecuteCommand for ModActorValue {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context
            .host
            .mod_actor_value(context.owner()?, self.value, self.amount.value() as f32)?;

        Ok(0.0)
    }
}

/// Adjusts one actor value so its current value equals a target.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x10e, name = "ForceActorValue", owner, console_result = silent, alias = "ForceAV", description = "Does modav XXX (value - getav XXX). [player.forceav luck 25]", docs = "https://geckwiki.com/index.php/ForceActorValue", audit = "openfnv-obscript/src/vm/command/commands/actor/values.rs;openfnv-obscript/src/tests/actor_commands.rs")]
struct ForceActorValue {
    /// Actor value index selected by the compiler.
    #[arg(actor_value)]
    value: ActorValue,

    /// Value assigned after solving the permanent-layer delta.
    #[arg(integer)]
    target: TargetArg,
}

impl ExecuteCommand for ForceActorValue {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context
            .host
            .force_actor_value(context.owner()?, self.value, self.target.value() as f32)?;

        Ok(0.0)
    }
}

/// Reads one actor value's base value.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x115, name = "GetBaseActorValue", owner, console_result = actor_value, alias = "GetBaseAV", description = "Get a base actor value. [player.getbaseav luck]", docs = "https://geckwiki.com/index.php/GetBaseActorValue", audit = "openfnv-obscript/src/vm/command/commands/actor/values.rs;openfnv-obscript/src/tests/actor_commands.rs")]
struct GetBaseActorValue {
    /// Actor value index selected by the compiler.
    #[arg(actor_value)]
    value: ActorValue,
}

impl ExecuteCommand for GetBaseActorValue {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        let value = context
            .host
            .base_actor_value(context.owner()?, self.value)?;

        Ok(f64::from(value))
    }
}

/// Reads one actor value's permanent value ignoring temporary damage.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x1ef, name = "GetPermanentActorValue", owner, console_result = actor_value, alias = "GetPermAV", description = "Get an actor value ignoring temporary modifiers. [player.getav luck]", docs = "https://geckwiki.com/index.php/GetPermanentActorValue", audit = "openfnv-obscript/src/vm/command/commands/actor/values.rs;openfnv-obscript/src/tests/actor_commands.rs")]
struct GetPermanentActorValue {
    /// Actor value index selected by the compiler.
    #[arg(actor_value)]
    value: ActorValue,
}

impl ExecuteCommand for GetPermanentActorValue {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        let value = context
            .host
            .permanent_actor_value(context.owner()?, self.value)?;

        Ok(f64::from(value))
    }
}

/// Applies temporary damage to one actor value.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x181, name = "DamageActorValue", owner, console_result = silent, alias = "DamageAV", description = "Damage an actor value.", docs = "https://geckwiki.com/index.php/DamageActorValue", audit = "openfnv-obscript/src/vm/command/commands/actor/values.rs;openfnv-obscript/src/tests/actor_commands.rs")]
struct DamageActorValue {
    /// Actor value index selected by the compiler.
    #[arg(actor_value)]
    value: ActorValue,

    /// Magnitude of damage to apply.
    #[arg(number)]
    amount: FloatAmountArg,
}

impl ExecuteCommand for DamageActorValue {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context.host.damage_actor_value(
            context.owner()?,
            self.value,
            self.amount.value() as f32,
        )?;

        Ok(0.0)
    }
}

/// Restores temporary damage on one actor value.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x182, name = "RestoreActorValue", owner, console_result = silent, alias = "RestoreAV", description = "Restore an actor value.", docs = "https://geckwiki.com/index.php/RestoreActorValue", audit = "openfnv-obscript/src/vm/command/commands/actor/values.rs;openfnv-obscript/src/tests/actor_commands.rs")]
struct RestoreActorValue {
    /// Actor value index selected by the compiler.
    #[arg(actor_value)]
    value: ActorValue,

    /// Magnitude of restoration to apply.
    #[arg(number)]
    amount: FloatAmountArg,
}

impl ExecuteCommand for RestoreActorValue {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context.host.restore_actor_value(
            context.owner()?,
            self.value,
            self.amount.value() as f32,
        )?;

        Ok(0.0)
    }
}

/// Returns current health as a percentage of maximum health.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x1af, name = "GetHealthPercentage", owner, console_result = float, console_label = "HealthPercentage", description = "Returns the actor health percentage.", docs = "https://geckwiki.com/index.php/GetHealthPercentage", audit = "openfnv-obscript/src/vm/command/commands/actor/values.rs;openfnv-obscript/src/tests/actor_commands.rs")]
struct GetHealthPercentage {}

impl ExecuteCommand for GetHealthPercentage {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        let value = context.host.health_percentage(context.owner()?)?;

        Ok(f64::from(value))
    }
}

/// Returns current fatigue as a percentage of maximum fatigue.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x080, name = "GetFatiguePercentage", owner, console_result = float, console_label = "FatiguePercentage", alias = "GetFatigue", description = "Returns the actor fatigue percentage.", docs = "https://geckwiki.com/index.php/GetFatiguePercentage", audit = "openfnv-obscript/src/vm/command/commands/actor/values.rs;openfnv-obscript/src/tests/actor_commands.rs")]
struct GetFatiguePercentage {}

impl ExecuteCommand for GetFatiguePercentage {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        let value = context.host.fatigue_percentage(context.owner()?)?;

        Ok(f64::from(value))
    }
}

/// Restores health and limb conditions to full.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x150, name = "ResetHealth", owner, console_result = silent, description = "Restores actor health and limb conditions.", docs = "https://geckwiki.com/index.php/ResetHealth", audit = "openfnv-obscript/src/vm/command/commands/actor/values.rs;openfnv-obscript/src/tests/actor_commands.rs")]
struct ResetHealth {}

impl ExecuteCommand for ResetHealth {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context.host.reset_health(context.owner()?)?;

        Ok(0.0)
    }
}

/// Returns the actor's effective level.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x050, name = "GetLevel", owner, console_result = integer, console_label = "level", description = "Returns the actor level.", docs = "https://geckwiki.com/index.php/GetLevel", audit = "openfnv-obscript/src/vm/command/commands/actor/values.rs;openfnv-obscript/src/tests/actor_commands.rs")]
struct GetLevel {}

impl ExecuteCommand for GetLevel {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        Ok(f64::from(context.host.actor_level(context.owner()?)?))
    }
}

/// Sets level and optional calculation bounds.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x133, name = "SetLevel", owner, console_result = silent, description = "Sets the actor level.", docs = "https://geckwiki.com/index.php/SetLevel", audit = "openfnv-obscript/src/vm/command/commands/actor/values.rs;openfnv-obscript/src/tests/actor_commands.rs")]
struct SetLevel {
    /// Requested actor level before calculation bounds.
    #[arg(integer)]
    level: i32,

    /// Optional non-zero flag enabling player-level scaling.
    #[arg(integer, optional, default = 0)]
    use_calc: i32,

    /// Optional minimum calculated level, or negative to leave unchanged.
    #[arg(integer, optional, default = -1)]
    minimum: i32,

    /// Optional maximum calculated level, or negative to leave unchanged.
    #[arg(integer, optional, default = -1)]
    maximum: i32,
}

impl ExecuteCommand for SetLevel {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        let minimum = (self.minimum >= 0).then_some(self.minimum);
        let maximum = (self.maximum >= 0).then_some(self.maximum);

        context.host.set_actor_level(
            context.owner()?,
            self.level,
            self.use_calc != 0,
            minimum,
            maximum,
        )?;

        Ok(0.0)
    }
}

/// Modifies one of the player's skill actor values.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x10f, name = "ModPCSkill", console_result = silent, alias = "ModPCS", description = "Modify the Players Skill. [modpcs Blunt, 10]", docs = "https://geckwiki.com/index.php/ModPCSkill", audit = "openfnv-obscript/src/vm/command/commands/actor/values.rs;openfnv-obscript/src/tests/actor_commands.rs")]
struct ModPcSkill {
    /// Skill actor value index.
    #[arg(actor_value)]
    value: ActorValue,

    /// Signed skill delta.
    #[arg(integer)]
    amount: AmountArg,
}

impl ExecuteCommand for ModPcSkill {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        if self.value.is_skill() {
            context.host.mod_actor_value(
                PLAYER_REFERENCE,
                self.value,
                self.amount.value() as f32,
            )?;
        }

        Ok(0.0)
    }
}

/// Modifies one of the player's SPECIAL attributes.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x110, name = "ModPCAttribute", console_result = silent, alias = "ModPCA", description = "Modify an actor value. [modpca luck, 10]", docs = "https://geckwiki.com/index.php/ModPCAttribute", audit = "openfnv-obscript/src/vm/command/commands/actor/values.rs;openfnv-obscript/src/tests/actor_commands.rs")]
struct ModPcAttribute {
    /// Attribute actor value index.
    #[arg(actor_value)]
    value: ActorValue,

    /// Signed attribute delta.
    #[arg(integer)]
    amount: AmountArg,
}

impl ExecuteCommand for ModPcAttribute {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        if self.value.is_attribute() {
            context.host.mod_actor_value(
                PLAYER_REFERENCE,
                self.value,
                self.amount.value() as f32,
            )?;
        }

        Ok(0.0)
    }
}

/// Advances one of the player's skills by a point delta.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x0d4, name = "AdvancePCSkill", console_result = silent, alias = "AdvSkill", description = "Advances one of the player skills.", docs = "https://geckwiki.com/index.php/AdvancePCSkill", audit = "openfnv-obscript/src/vm/command/commands/actor/values.rs;openfnv-obscript/src/tests/actor_commands.rs")]
struct AdvancePcSkill {
    /// Skill actor value index.
    #[arg(actor_value)]
    value: ActorValue,

    /// Signed skill delta.
    #[arg(integer)]
    amount: AmountArg,
}

impl ExecuteCommand for AdvancePcSkill {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        if !self.value.is_skill() {
            return Ok(0.0);
        }

        let delta = f32::from(self.amount.value() as i16);

        context
            .host
            .mod_actor_value(PLAYER_REFERENCE, self.value, delta)?;

        Ok(0.0)
    }
}
