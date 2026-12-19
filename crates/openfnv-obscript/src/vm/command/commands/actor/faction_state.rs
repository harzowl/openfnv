//! Faction crime-count queries.

use super::super::prelude::*;

/// Returns the actor's minor-crime count across its factions.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x074, name = "GetMinorCrimeCount", owner, console_result = integer)]
struct GetMinorCrimeCount {}

impl ExecuteCommand for GetMinorCrimeCount {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        Ok(f64::from(context.host.minor_crime_count(context.owner()?)?))
    }
}

/// Returns the actor's major-crime count across its factions.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x075, name = "GetMajorCrimeCount", owner, console_result = integer)]
struct GetMajorCrimeCount {}

impl ExecuteCommand for GetMajorCrimeCount {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        Ok(f64::from(context.host.major_crime_count(context.owner()?)?))
    }
}

/// Clears the player-enemy flag on one faction.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x1c9, name = "ClearFactionPlayerEnemyFlag", console_result = silent)]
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
