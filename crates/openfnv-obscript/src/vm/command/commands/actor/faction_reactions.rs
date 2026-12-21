//! Faction reaction, crime and player faction flag commands.

use super::super::composite_args;
use super::super::prelude::*;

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
    value: ValueArg,
}

impl ExecuteCommand for SetFactionReaction {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context
            .host
            .set_faction_reaction(self.faction, self.target, self.value.value())?;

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
    delta: DeltaArg,
}

impl ExecuteCommand for ModFactionReaction {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context
            .host
            .mod_faction_reaction(self.faction, self.target, self.delta.value())?;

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

/// Pair of factions and optional friend flags shared by reaction commands.
#[derive(Debug)]
struct FactionPairArgs {
    /// First faction form.
    first: FormId,

    /// Second faction form.
    second: FormId,

    /// Optional non-zero neutral/friend flag for the first direction.
    first_friend: FirstFriendArg,

    /// Optional non-zero neutral/friend flag for the second direction.
    second_friend: SecondFriendArg,
}

composite_args!(
    FactionPairArgs,
    2,
    4,
    [
        crate::command::parameter::CommandArgument::reference("First", false),
        crate::command::parameter::CommandArgument::reference("Second", false),
        crate::command::parameter::CommandArgument::integer("FirstFriend", true),
        crate::command::parameter::CommandArgument::integer("SecondFriend", true),
    ],
    |args, script, locals, host| {
        let first = args.next_reference(script, locals)?;
        let second = args.next_reference(script, locals)?;
        let first_friend =
            FirstFriendArg::from(args.next_optional_integer(script, locals, host, 0)?);
        let second_friend =
            SecondFriendArg::from(args.next_optional_integer(script, locals, host, 0)?);

        Ok(Self {
            first,
            second,
            first_friend,
            second_friend,
        })
    },
    |args| {
        if args.len() < 2 || args.len() > 4 {
            return Err(crate::error::ScriptError::BadArguments);
        }

        Ok(Self {
            first: crate::command::console::reference_argument(args, 0)?,
            second: crate::command::console::reference_argument(args, 1)?,
            first_friend: FirstFriendArg::from(crate::command::console::optional_integer_argument(
                args, 2, 0,
            )?),
            second_friend: SecondFriendArg::from(
                crate::command::console::optional_integer_argument(args, 3, 0)?,
            ),
        })
    }
);

impl FactionPairArgs {
    /// Applies enemy or ally reactions to the pair through the script host.
    fn apply(self, host: &mut dyn crate::ScriptHost, ally: bool) -> Result<(), ScriptError> {
        let first = self.first;
        let second = self.second;
        let first_friend = self.first_friend.value();
        let second_friend = self.second_friend.value();

        if ally {
            host.set_factions_ally(first, second, first_friend, second_friend)?;
        } else {
            host.set_factions_enemy(first, second, first_friend, second_friend)?;
        }

        Ok(())
    }
}

/// Sets reciprocal fight reactions between two factions into enemy or
/// neutral states depending on the optional flags.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x078, name = "SetEnemy", console_result = silent, description = "Sets enemy or neutral faction reactions.", docs = "https://geckwiki.com/index.php/SetEnemy", audit = "openfnv-obscript/src/vm/command/commands/actor/factions.rs;openfnv-obscript/src/tests/actor_commands.rs")]
struct SetEnemy {
    /// Faction pair and neutral-direction flags.
    #[arg(composite)]
    request: FactionPairArgs,
}

impl ExecuteCommand for SetEnemy {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        self.request.apply(context.host, false)?;

        Ok(0.0)
    }
}

/// Sets reciprocal fight reactions between two factions into ally or friend
/// states depending on the optional flags.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x079, name = "SetAlly", console_result = silent, description = "Sets ally or friend faction reactions.", docs = "https://geckwiki.com/index.php/SetAlly", audit = "openfnv-obscript/src/vm/command/commands/actor/factions.rs;openfnv-obscript/src/tests/actor_commands.rs")]
struct SetAlly {
    /// Faction pair and friend-direction flags.
    #[arg(composite)]
    request: FactionPairArgs,
}

impl ExecuteCommand for SetAlly {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        self.request.apply(context.host, true)?;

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
    value: ValueArg,
}

impl ExecuteCommand for SetPcExpelled {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context
            .host
            .set_pc_expelled(self.faction, self.value.value() != 0)?;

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
    value: ValueArg,
}

impl ExecuteCommand for SetPcFactionMurder {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context
            .host
            .set_pc_faction_murder(self.faction, self.value.value() != 0)?;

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
    value: ValueArg,
}

impl ExecuteCommand for SetPcEnemyOfFaction {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context
            .host
            .set_pc_enemy_of_faction(self.faction, self.value.value() != 0)?;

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
    value: ValueArg,
}

impl ExecuteCommand for SetPcFactionAttack {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context
            .host
            .set_pc_faction_attack(self.faction, self.value.value() != 0)?;

        Ok(0.0)
    }
}
