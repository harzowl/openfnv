//! Disposition, perk and actor-flag commands.

use super::super::flag;
use super::super::prelude::*;
use crate::vm::command::arguments::*;

/// Returns the caller's disposition toward another actor.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x04c, name = "GetDisposition", owner, console_result = integer, description = "Returns disposition toward another actor.", docs = "https://geckwiki.com/index.php/GetDisposition", audit = "openfnv-obscript/src/vm/command/commands/actor/misc.rs;openfnv-obscript/src/tests/actor_commands.rs")]
struct GetDisposition {
    /// Actor whose disposition is tested.
    #[arg(reference)]
    target: FormId,
}

impl ExecuteCommand for GetDisposition {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        let value = context.host.disposition(context.owner()?, self.target)?;

        Ok(f64::from(value))
    }
}

/// Sets the caller's disposition toward another actor.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x184, name = "SetDisposition", owner, console_result = integer, alias = "SetDisp", description = "Sets the dispostion with modifiers", docs = "https://geckwiki.com/index.php/SetDisposition", audit = "openfnv-obscript/src/vm/command/commands/actor/misc.rs;openfnv-obscript/src/tests/actor_commands.rs")]
struct SetDisposition {
    /// Actor whose disposition changes.
    #[arg(reference)]
    target: FormId,

    /// New disposition value.
    #[arg(integer)]
    value: ValueArg,
}

impl ExecuteCommand for SetDisposition {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        let value =
            context
                .host
                .set_disposition(context.owner()?, self.target, self.value.value())?;

        Ok(f64::from(value))
    }
}

/// Adds a delta to the caller's disposition toward another actor.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x053, name = "ModDisposition", owner, console_result = integer, description = "Adjusts disposition toward another actor.", docs = "https://geckwiki.com/index.php/ModDisposition", audit = "openfnv-obscript/src/vm/command/commands/actor/misc.rs;openfnv-obscript/src/tests/actor_commands.rs")]
struct ModDisposition {
    /// Actor whose disposition changes.
    #[arg(reference)]
    target: FormId,

    /// Signed disposition delta.
    #[arg(integer)]
    delta: DeltaArg,
}

impl ExecuteCommand for ModDisposition {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        let value =
            context
                .host
                .mod_disposition(context.owner()?, self.target, self.delta.value())?;

        Ok(f64::from(value))
    }
}

/// Reports whether the actor considers the player a friend.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x193, name = "HasFriendDisposition", owner, console_result = flag, description = "Checks whether the actor has friend disposition.", docs = "https://geckwiki.com/index.php/HasFriendDisposition", audit = "openfnv-obscript/src/vm/command/commands/actor/misc.rs;openfnv-obscript/src/tests/actor_commands.rs")]
struct HasFriendDisposition {}

impl ExecuteCommand for HasFriendDisposition {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context
            .host
            .has_friend_disposition(context.owner()?)
            .map(flag)
    }
}

/// Raises the actor's disposition toward the player to the friend threshold.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x195, name = "FriendDispositionBoost", owner, console_result = silent, description = "Raises disposition toward friend status.", docs = "https://geckwiki.com/index.php/FriendDispositionBoost", audit = "openfnv-obscript/src/vm/command/commands/actor/misc.rs;openfnv-obscript/src/tests/actor_commands.rs")]
struct FriendDispositionBoost {}

impl ExecuteCommand for FriendDispositionBoost {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context.host.friend_disposition_boost(context.owner()?)?;

        Ok(0.0)
    }
}

/// Adds a perk rank to the actor.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x176, name = "AddPerk", owner, console_result = integer, description = "Adds a perk rank to the actor.", docs = "https://geckwiki.com/index.php/AddPerk", audit = "openfnv-obscript/src/vm/command/commands/actor/misc.rs;openfnv-obscript/src/tests/actor_commands.rs")]
struct AddPerk {
    /// Perk form added to the actor.
    #[arg(reference)]
    perk: FormId,

    /// Optional teammate perk selector.
    #[arg(integer, optional, default = 0)]
    teammate: TeammateArg,
}

impl ExecuteCommand for AddPerk {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        self.teammate.acknowledge();

        context
            .host
            .add_perk(context.owner()?, self.perk)
            .map(f64::from)
    }
}

/// Removes a perk from the actor.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x1a8, name = "RemovePerk", owner, console_result = silent, description = "Removes a perk from the actor.", docs = "https://geckwiki.com/index.php/RemovePerk", audit = "openfnv-obscript/src/vm/command/commands/actor/misc.rs;openfnv-obscript/src/tests/actor_commands.rs")]
struct RemovePerk {
    /// Perk form removed from the actor.
    #[arg(reference)]
    perk: FormId,

    /// Optional teammate perk selector.
    #[arg(integer, optional, default = 0)]
    teammate: TeammateArg,
}

impl ExecuteCommand for RemovePerk {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        self.teammate.acknowledge();

        context.host.remove_perk(context.owner()?, self.perk)?;

        Ok(0.0)
    }
}

/// Reports whether the actor owns a perk.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x1c1, name = "HasPerk", owner, console_result = flag, description = "Checks whether the actor has a perk.", docs = "https://geckwiki.com/index.php/HasPerk", audit = "openfnv-obscript/src/vm/command/commands/actor/misc.rs;openfnv-obscript/src/tests/actor_commands.rs")]
struct HasPerk {
    /// Perk form checked on the actor.
    #[arg(reference)]
    perk: FormId,

    /// Optional teammate perk selector.
    #[arg(integer, optional, default = 0)]
    teammate: TeammateArg,
}

impl ExecuteCommand for HasPerk {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        self.teammate.acknowledge();

        context
            .host
            .perk_rank(context.owner()?, self.perk)
            .map(|rank| flag(rank > 0))
    }
}

/// Sets whether the actor ignores friendly hits.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x151, name = "SetIgnoreFriendlyHits", owner, console_result = silent, alias = "sifh", description = "Set whether an actor should ignore friendly hits (0-no, 1-yes)", docs = "https://geckwiki.com/index.php/SetIgnoreFriendlyHits", audit = "openfnv-obscript/src/vm/command/commands/actor/misc.rs;openfnv-obscript/src/tests/actor_commands.rs")]
struct SetIgnoreFriendlyHits {
    /// Non-zero makes the actor ignore friendly hits.
    #[arg(integer)]
    flag: i32,
}

impl ExecuteCommand for SetIgnoreFriendlyHits {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context
            .host
            .set_ignore_friendly_hits(context.owner()?, self.flag != 0)?;

        Ok(0.0)
    }
}

/// Returns whether the actor ignores friendly hits.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x152, name = "GetIgnoreFriendlyHits", owner, console_result = flag, alias = "gifh", description = "See if an actor is ignoring friendly hits", docs = "https://geckwiki.com/index.php/GetIgnoreFriendlyHits", audit = "openfnv-obscript/src/vm/command/commands/actor/misc.rs;openfnv-obscript/src/tests/actor_commands.rs")]
struct GetIgnoreFriendlyHits {}

impl ExecuteCommand for GetIgnoreFriendlyHits {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context
            .host
            .ignore_friendly_hits(context.owner()?)
            .map(flag)
    }
}

/// Returns the actor's friendly-hit count.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x120, name = "GetFriendHit", owner, console_result = integer, description = "Returns the actor friendly hit count.", docs = "https://geckwiki.com/index.php/GetFriendHit", audit = "openfnv-obscript/src/vm/command/commands/actor/misc.rs;openfnv-obscript/src/tests/actor_commands.rs")]
struct GetFriendHit {}

impl ExecuteCommand for GetFriendHit {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        Ok(f64::from(context.host.friend_hits(context.owner()?)?))
    }
}

/// Sets the actor's unconscious state.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x0f1, name = "SetUnconscious", console_result = silent, description = "A value of 1 will be unconscious.", docs = "https://geckwiki.com/index.php/SetUnconscious", audit = "openfnv-obscript/src/vm/command/commands/actor/misc.rs;openfnv-obscript/src/tests/actor_commands.rs")]
struct SetUnconscious {
    /// Non-zero marks the actor unconscious.
    #[arg(integer)]
    flag: i32,
}

impl ExecuteCommand for SetUnconscious {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        let owner = context.owner.unwrap_or(crate::host::PLAYER_REFERENCE);

        context.host.set_unconscious(owner, self.flag != 0)?;

        Ok(0.0)
    }
}

/// Reports whether the actor is unconscious.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x0f2, name = "GetUnconscious", owner, console_result = flag, description = "Returns 1 if is unconscious.", docs = "https://geckwiki.com/index.php/GetUnconscious", audit = "openfnv-obscript/src/vm/command/commands/actor/misc.rs;openfnv-obscript/src/tests/actor_commands.rs")]
struct GetUnconscious {}

impl ExecuteCommand for GetUnconscious {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context.host.unconscious(context.owner()?).map(flag)
    }
}

/// Sets whether the actor is a player teammate.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x1c5, name = "SetPlayerTeammate", owner, console_result = silent, description = "Sets whether the actor is a player teammate.", docs = "https://geckwiki.com/index.php/SetPlayerTeammate", audit = "openfnv-obscript/src/vm/command/commands/actor/misc.rs;openfnv-obscript/src/tests/actor_commands.rs")]
struct SetPlayerTeammate {
    /// Non-zero marks the actor as a teammate.
    #[arg(integer)]
    flag: i32,
}

impl ExecuteCommand for SetPlayerTeammate {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context
            .host
            .set_teammate(context.owner()?, self.flag != 0)?;

        Ok(0.0)
    }
}

/// Reports whether the actor is a player teammate.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x1c6, name = "GetPlayerTeammate", owner, console_result = flag, description = "Checks whether the actor is a player teammate.", docs = "https://geckwiki.com/index.php/GetPlayerTeammate", audit = "openfnv-obscript/src/vm/command/commands/actor/misc.rs;openfnv-obscript/src/tests/actor_commands.rs")]
struct GetPlayerTeammate {}

impl ExecuteCommand for GetPlayerTeammate {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context.host.teammate(context.owner()?).map(flag)
    }
}

/// Counts actors currently marked as player teammates.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x1c7, name = "GetPlayerTeammateCount", console_result = integer, description = "Counts player teammates.", docs = "https://geckwiki.com/index.php/GetPlayerTeammateCount", audit = "openfnv-obscript/src/vm/command/commands/actor/misc.rs;openfnv-obscript/src/tests/actor_commands.rs")]
struct GetPlayerTeammateCount {}

impl ExecuteCommand for GetPlayerTeammateCount {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        Ok(f64::from(context.host.teammate_count()?))
    }
}

/// Toggles player invulnerability for the demigod mode script command.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x24c, name = "ToggleDemigodMode", console_result = mode, console_label = "Demigod", alias = "TDM", description = "Toggles player invulnerability.", docs = "https://geckwiki.com/index.php/ToggleDemigodMode", audit = "openfnv-obscript/src/vm/command/commands/actor/misc.rs;openfnv-obscript/src/tests/actor_commands.rs")]
struct ToggleDemigodMode {}

impl ExecuteCommand for ToggleDemigodMode {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        let enabled = context.host.toggle_invulnerable()?;

        Ok(flag(enabled))
    }
}
