//! Faction crime-count queries.

use super::super::prelude::*;

/// Returns the actor's minor-crime count across its factions.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x074, name = "GetMinorCrimeCount", owner, console_result = integer, description = "Returns the actor minor crime count.", docs = "https://geckwiki.com/index.php/GetMinorCrimeCount", audit = "openfnv-obscript/src/vm/command/commands/actor/faction_state.rs;openfnv-obscript/src/tests/actor_commands.rs")]
struct GetMinorCrimeCount {}

impl ExecuteCommand for GetMinorCrimeCount {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        Ok(f64::from(context.host.minor_crime_count(context.owner()?)?))
    }
}

/// Returns the actor's major-crime count across its factions.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x075, name = "GetMajorCrimeCount", owner, console_result = integer, description = "Returns the actor major crime count.", docs = "https://geckwiki.com/index.php/GetMajorCrimeCount", audit = "openfnv-obscript/src/vm/command/commands/actor/faction_state.rs;openfnv-obscript/src/tests/actor_commands.rs")]
struct GetMajorCrimeCount {}

impl ExecuteCommand for GetMajorCrimeCount {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        Ok(f64::from(context.host.major_crime_count(context.owner()?)?))
    }
}

/// Clears the player-enemy flag on one faction.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x1c9, name = "ClearFactionPlayerEnemyFlag", console_result = silent, description = "Clears the faction player enemy flag.", docs = "https://geckwiki.com/index.php/ClearFactionPlayerEnemyFlag", audit = "openfnv-obscript/src/vm/command/commands/actor/faction_state.rs;openfnv-obscript/src/tests/actor_commands.rs")]
struct ClearFactionPlayerEnemyFlag {
    /// Faction whose player-enemy flag is cleared.
    #[arg(reference)]
    faction: FormId,
}

impl ExecuteCommand for ClearFactionPlayerEnemyFlag {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context.host.set_pc_enemy_of_faction(self.faction, false)?;

        Ok(0.0)
    }
}
