//! Actor faction membership and inter-faction reaction commands.

use super::super::flag;
use super::super::prelude::*;
use crate::host::PLAYER_REFERENCE;

/// Reports whether the caller and another actor share a faction.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x02a, name = "SameFaction", owner, console_result = flag)]
struct SameFaction {
    /// Actor compared with the caller.
    #[arg(reference)]
    target: FormId,
}

impl ExecuteCommand for SameFaction {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context
            .host
            .same_faction(context.owner()?, self.target)
            .map(flag)
    }
}

/// Reports whether the caller shares a faction with the player.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x085, name = "SameFactionAsPC", owner, console_result = flag)]
struct SameFactionAsPc {}

impl ExecuteCommand for SameFactionAsPc {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context
            .host
            .same_faction(context.owner()?, PLAYER_REFERENCE)
            .map(flag)
    }
}

/// Reports whether the player belongs to a faction.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x084, name = "GetPCInFaction", console_result = flag)]
struct GetPcInFaction {
    /// Faction form checked for the player.
    #[arg(reference)]
    faction: FormId,
}

impl ExecuteCommand for GetPcInFaction {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context.host.pc_in_faction(self.faction).map(flag)
    }
}

/// Reports whether the actor belongs to a faction.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x047, name = "GetInFaction", owner, console_result = flag)]
struct GetInFaction {
    /// Faction form checked for the actor.
    #[arg(reference)]
    faction: FormId,
}

impl ExecuteCommand for GetInFaction {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        let rank = context.host.faction_rank(context.owner()?, self.faction)?;

        Ok(flag(rank >= 0))
    }
}

/// Returns the actor's rank in a faction.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x049, name = "GetFactionRank", owner, console_result = integer)]
struct GetFactionRank {
    /// Faction form queried for a rank.
    #[arg(reference)]
    faction: FormId,
}

impl ExecuteCommand for GetFactionRank {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        Ok(f64::from(
            context.host.faction_rank(context.owner()?, self.faction)?,
        ))
    }
}

/// Returns the caller's rank advantage over another actor in a faction.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x03c, name = "GetFactionRankDifference", owner, console_result = integer)]
struct GetFactionRankDifference {
    /// Faction form queried for both ranks.
    #[arg(reference)]
    faction: FormId,

    /// Actor compared with the caller.
    #[arg(reference)]
    target: FormId,
}

impl ExecuteCommand for GetFactionRankDifference {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        let owner = context.owner()?;
        let owner_rank = context.host.faction_rank(owner, self.faction)?;
        let target_rank = context.host.faction_rank(self.target, self.faction)?;

        Ok(f64::from(owner_rank - target_rank))
    }
}

/// Sets the actor's rank in a faction.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x089, name = "SetFactionRank", owner, console_result = silent)]
struct SetFactionRank {
    /// Faction form receiving the rank.
    #[arg(reference)]
    faction: FormId,

    /// New signed rank.
    #[arg(integer)]
    rank: i32,
}

impl ExecuteCommand for SetFactionRank {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context
            .host
            .set_faction_rank(context.owner()?, self.faction, self.rank)?;

        Ok(0.0)
    }
}

/// Adds a signed delta to the actor's rank in a faction.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x08a, name = "ModFactionRank", owner, console_result = silent)]
struct ModFactionRank {
    /// Faction form whose rank changes.
    #[arg(reference)]
    faction: FormId,

    /// Signed rank delta.
    #[arg(integer)]
    delta: i32,
}

impl ExecuteCommand for ModFactionRank {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context
            .host
            .mod_faction_rank(context.owner()?, self.faction, self.delta)?;

        Ok(0.0)
    }
}

/// Adds the actor to a faction with a starting rank.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x17f, name = "AddToFaction", owner, console_result = silent)]
struct AddToFaction {
    /// Faction form joined by the actor.
    #[arg(reference)]
    faction: FormId,

    /// Starting signed rank.
    #[arg(integer)]
    rank: i32,
}

impl ExecuteCommand for AddToFaction {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context
            .host
            .add_to_faction(context.owner()?, self.faction, self.rank)?;

        Ok(0.0)
    }
}

/// Removes the actor from one faction.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x180, name = "RemoveFromFaction", owner, console_result = silent)]
struct RemoveFromFaction {
    /// Faction form removed from the actor.
    #[arg(reference)]
    faction: FormId,
}

impl ExecuteCommand for RemoveFromFaction {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context
            .host
            .remove_from_faction(context.owner()?, self.faction)?;

        Ok(0.0)
    }
}

/// Removes the actor from every faction.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x214, name = "RemoveFromAllFactions", owner, console_result = silent)]
struct RemoveFromAllFactions {}

impl ExecuteCommand for RemoveFromAllFactions {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context.host.remove_from_all_factions(context.owner()?)?;

        Ok(0.0)
    }
}
