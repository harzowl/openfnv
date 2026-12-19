//! Faction reaction, crime and player faction flag commands.

use super::super::flag;
use super::super::prelude::*;
use crate::host::PLAYER_REFERENCE;

/// Returns the stored reaction modifier between two factions.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x0a7, name = "GetFactionReaction", console_result = integer, description = "Returns the reaction between two factions.", docs = "https://geckwiki.com/index.php/GetFactionReaction", audit = "openfnv-obscript/src/vm/command/commands/actor/factions.rs;openfnv-obscript/src/tests/actor_commands.rs")]
struct GetFactionReaction {
    /// Source faction.
    #[arg(reference)]
    faction: FormId,

    /// Target faction.
    #[arg(reference)]
    target: FormId,
}

impl ExecuteCommand for GetFactionReaction {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        let value = context.host.faction_reaction(self.faction, self.target)?;

        Ok(f64::from(value))
    }
}

/// Sets the reaction modifier between two factions.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x0a8, name = "SetFactionReaction", console_result = silent, description = "Sets the reaction between two factions.", docs = "https://geckwiki.com/index.php/SetFactionReaction", audit = "openfnv-obscript/src/vm/command/commands/actor/factions.rs;openfnv-obscript/src/tests/actor_commands.rs")]
struct SetFactionReaction {
    /// Source faction.
    #[arg(reference)]
    faction: FormId,

    /// Target faction.
    #[arg(reference)]
    target: FormId,

    /// New reaction modifier.
    #[arg(integer)]
    value: i32,
}

impl ExecuteCommand for SetFactionReaction {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context
            .host
            .set_faction_reaction(self.faction, self.target, self.value)?;

        Ok(0.0)
    }
}

/// Adds a delta to the reaction modifier between two factions.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x0a9, name = "ModFactionReaction", console_result = silent, description = "Adjusts the reaction between two factions.", docs = "https://geckwiki.com/index.php/ModFactionReaction", audit = "openfnv-obscript/src/vm/command/commands/actor/factions.rs;openfnv-obscript/src/tests/actor_commands.rs")]
struct ModFactionReaction {
    /// Source faction.
    #[arg(reference)]
    faction: FormId,

    /// Target faction.
    #[arg(reference)]
    target: FormId,

    /// Signed reaction modifier delta.
    #[arg(integer)]
    delta: i32,
}

impl ExecuteCommand for ModFactionReaction {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context
            .host
            .mod_faction_reaction(self.faction, self.target, self.delta)?;

        Ok(0.0)
    }
}

/// Returns an actor's faction relation code toward another actor.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x1c2, name = "GetFactionRelation", owner, console_result = integer, description = "Returns the faction relation toward another actor.", docs = "https://geckwiki.com/index.php/GetFactionRelation", audit = "openfnv-obscript/src/vm/command/commands/actor/factions.rs;openfnv-obscript/src/tests/actor_commands.rs")]
struct GetFactionRelation {
    /// Actor compared against the caller's factions.
    #[arg(reference)]
    target: FormId,
}

impl ExecuteCommand for GetFactionRelation {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        let value = context
            .host
            .faction_relation(context.owner()?, self.target)?;

        Ok(f64::from(value))
    }
}

/// Sets reciprocal fight reactions between two factions into enemy or
/// neutral states depending on the optional flags.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x078, name = "SetEnemy", console_result = silent, description = "Sets enemy or neutral faction reactions.", docs = "https://geckwiki.com/index.php/SetEnemy", audit = "openfnv-obscript/src/vm/command/commands/actor/factions.rs;openfnv-obscript/src/tests/actor_commands.rs")]
struct SetEnemy {
    /// First faction.
    #[arg(reference)]
    first: FormId,

    /// Second faction.
    #[arg(reference)]
    second: FormId,

    /// Optional flag selecting neutral for the first direction.
    #[arg(integer, optional, default = 0)]
    first_friend: i32,

    /// Optional flag selecting neutral for the second direction.
    #[arg(integer, optional, default = 0)]
    second_friend: i32,
}

impl ExecuteCommand for SetEnemy {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context.host.set_factions_enemy(
            self.first,
            self.second,
            self.first_friend,
            self.second_friend,
        )?;

        Ok(0.0)
    }
}

/// Sets reciprocal fight reactions between two factions into ally or friend
/// states depending on the optional flags.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x079, name = "SetAlly", console_result = silent, description = "Sets ally or friend faction reactions.", docs = "https://geckwiki.com/index.php/SetAlly", audit = "openfnv-obscript/src/vm/command/commands/actor/factions.rs;openfnv-obscript/src/tests/actor_commands.rs")]
struct SetAlly {
    /// First faction.
    #[arg(reference)]
    first: FormId,

    /// Second faction.
    #[arg(reference)]
    second: FormId,

    /// Optional flag selecting friend for the first direction.
    #[arg(integer, optional, default = 0)]
    first_friend: i32,

    /// Optional flag selecting friend for the second direction.
    #[arg(integer, optional, default = 0)]
    second_friend: i32,
}

impl ExecuteCommand for SetAlly {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context.host.set_factions_ally(
            self.first,
            self.second,
            self.first_friend,
            self.second_friend,
        )?;

        Ok(0.0)
    }
}

/// Sets whether the actor ignores crimes.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x0ab, name = "IgnoreCrime", owner, console_result = silent, description = "Sets whether the actor ignores crimes.", docs = "https://geckwiki.com/index.php/IgnoreCrime", audit = "openfnv-obscript/src/vm/command/commands/actor/factions.rs;openfnv-obscript/src/tests/actor_commands.rs")]
struct IgnoreCrime {
    /// Non-zero ignores crimes committed by the actor.
    #[arg(integer)]
    flag: i32,
}

impl ExecuteCommand for IgnoreCrime {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context
            .host
            .set_ignore_crime(context.owner()?, self.flag != 0)?;

        Ok(0.0)
    }
}

/// Returns whether the actor ignores crimes.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x0c0, name = "GetIgnoreCrime", console_result = flag, description = "Checks whether the actor ignores crimes.", docs = "https://geckwiki.com/index.php/GetIgnoreCrime", audit = "openfnv-obscript/src/vm/command/commands/actor/factions.rs;openfnv-obscript/src/tests/actor_commands.rs")]
struct GetIgnoreCrime {}

impl ExecuteCommand for GetIgnoreCrime {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        let lookup = context.owner.unwrap_or(PLAYER_REFERENCE);

        context.host.ignore_crime(lookup).map(flag)
    }
}

/// Returns whether the player was expelled from a faction.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x0c1, name = "GetPCExpelled", console_result = flag, description = "Checks whether the player was expelled from a faction.", docs = "https://geckwiki.com/index.php/GetPCExpelled", audit = "openfnv-obscript/src/vm/command/commands/actor/factions.rs;openfnv-obscript/src/tests/actor_commands.rs")]
struct GetPcExpelled {
    /// Faction form checked for the PC flag.
    #[arg(reference)]
    faction: FormId,
}

impl ExecuteCommand for GetPcExpelled {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context.host.pc_expelled(self.faction).map(flag)
    }
}

/// Sets the player's expelled flag for a faction.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x0c2, name = "SetPCExpelled", console_result = silent, description = "Sets the player expelled faction flag.", docs = "https://geckwiki.com/index.php/SetPCExpelled", audit = "openfnv-obscript/src/vm/command/commands/actor/factions.rs;openfnv-obscript/src/tests/actor_commands.rs")]
struct SetPcExpelled {
    /// Faction form receiving the flag.
    #[arg(reference)]
    faction: FormId,

    /// Non-zero sets the flag.
    #[arg(integer)]
    value: i32,
}

impl ExecuteCommand for SetPcExpelled {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context
            .host
            .set_pc_expelled(self.faction, self.value != 0)?;

        Ok(0.0)
    }
}

/// Returns whether the player murdered a member of a faction.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x0c3, name = "GetPCFactionMurder", console_result = flag, description = "Checks whether the player murdered a faction member.", docs = "https://geckwiki.com/index.php/GetPCFactionMurder", audit = "openfnv-obscript/src/vm/command/commands/actor/factions.rs;openfnv-obscript/src/tests/actor_commands.rs")]
struct GetPcFactionMurder {
    /// Faction form checked for the PC flag.
    #[arg(reference)]
    faction: FormId,
}

impl ExecuteCommand for GetPcFactionMurder {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context.host.pc_faction_murder(self.faction).map(flag)
    }
}

/// Sets the player's faction-murder flag.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x0c4, name = "SetPCFactionMurder", console_result = silent, description = "Sets the player faction murder flag.", docs = "https://geckwiki.com/index.php/SetPCFactionMurder", audit = "openfnv-obscript/src/vm/command/commands/actor/factions.rs;openfnv-obscript/src/tests/actor_commands.rs")]
struct SetPcFactionMurder {
    /// Faction form receiving the flag.
    #[arg(reference)]
    faction: FormId,

    /// Non-zero sets the flag.
    #[arg(integer)]
    value: i32,
}

impl ExecuteCommand for SetPcFactionMurder {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context
            .host
            .set_pc_faction_murder(self.faction, self.value != 0)?;

        Ok(0.0)
    }
}

/// Returns whether the player is an enemy of a faction.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x0c5, name = "GetPCEnemyofFaction", console_result = flag, description = "Checks whether the player is a faction enemy.", docs = "https://geckwiki.com/index.php/GetPCEnemyofFaction", audit = "openfnv-obscript/src/vm/command/commands/actor/factions.rs;openfnv-obscript/src/tests/actor_commands.rs")]
struct GetPcEnemyOfFaction {
    /// Faction form checked for the PC flag.
    #[arg(reference)]
    faction: FormId,
}

impl ExecuteCommand for GetPcEnemyOfFaction {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context.host.pc_enemy_of_faction(self.faction).map(flag)
    }
}

/// Sets the player's enemy-of-faction flag.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x0c6, name = "SetPCEnemyofFaction", console_result = silent, description = "Sets the player faction enemy flag.", docs = "https://geckwiki.com/index.php/SetPCEnemyofFaction", audit = "openfnv-obscript/src/vm/command/commands/actor/factions.rs;openfnv-obscript/src/tests/actor_commands.rs")]
struct SetPcEnemyOfFaction {
    /// Faction form receiving the flag.
    #[arg(reference)]
    faction: FormId,

    /// Non-zero sets the flag.
    #[arg(integer)]
    value: i32,
}

impl ExecuteCommand for SetPcEnemyOfFaction {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context
            .host
            .set_pc_enemy_of_faction(self.faction, self.value != 0)?;

        Ok(0.0)
    }
}

/// Returns whether the player attacked a faction member.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x0c7, name = "GetPCFactionAttack", console_result = flag, description = "Checks whether the player attacked a faction member.", docs = "https://geckwiki.com/index.php/GetPCFactionAttack", audit = "openfnv-obscript/src/vm/command/commands/actor/factions.rs;openfnv-obscript/src/tests/actor_commands.rs")]
struct GetPcFactionAttack {
    /// Faction form checked for the PC flag.
    #[arg(reference)]
    faction: FormId,
}

impl ExecuteCommand for GetPcFactionAttack {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context.host.pc_faction_attack(self.faction).map(flag)
    }
}

/// Sets the player's faction-attack flag.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x0c8, name = "SetPCFactionAttack", console_result = silent, description = "Sets the player faction attack flag.", docs = "https://geckwiki.com/index.php/SetPCFactionAttack", audit = "openfnv-obscript/src/vm/command/commands/actor/factions.rs;openfnv-obscript/src/tests/actor_commands.rs")]
struct SetPcFactionAttack {
    /// Faction form receiving the flag.
    #[arg(reference)]
    faction: FormId,

    /// Non-zero sets the flag.
    #[arg(integer)]
    value: i32,
}

impl ExecuteCommand for SetPcFactionAttack {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context
            .host
            .set_pc_faction_attack(self.faction, self.value != 0)?;

        Ok(0.0)
    }
}
