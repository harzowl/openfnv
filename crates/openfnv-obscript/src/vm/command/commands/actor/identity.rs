//! Actor identity, race, class, sex and alignment queries.

use super::super::flag;
use super::super::prelude::*;

/// Reports whether the caller is an actor.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x161, name = "IsActor", owner, console_result = flag, description = "Checks whether the reference is an actor.", docs = "https://geckwiki.com/index.php/IsActor", audit = "openfnv-obscript/src/vm/command/commands/actor/identity.rs;openfnv-obscript/src/tests/actor_commands.rs")]
struct IsActor {}

impl ExecuteCommand for IsActor {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context.host.is_actor(context.owner()?).map(flag)
    }
}

/// Reports whether the actor base is a creature.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x040, name = "GetIsCreature", owner, console_result = flag, description = "Checks whether the actor base is a creature.", docs = "https://geckwiki.com/index.php/GetIsCreature", audit = "openfnv-obscript/src/vm/command/commands/actor/identity.rs;openfnv-obscript/src/tests/actor_commands.rs")]
struct GetIsCreature {}

impl ExecuteCommand for GetIsCreature {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context.host.is_creature(context.owner()?).map(flag)
    }
}

/// Reports whether a creature belongs to one creature family.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x1b6, name = "GetIsCreatureType", owner, console_result = flag, description = "Checks the creature type.", docs = "https://geckwiki.com/index.php/GetIsCreatureType", audit = "openfnv-obscript/src/vm/command/commands/actor/identity.rs;openfnv-obscript/src/tests/actor_commands.rs")]
struct GetIsCreatureType {
    /// Creature family byte.
    #[arg(integer)]
    kind: i32,
}

impl ExecuteCommand for GetIsCreatureType {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context
            .host
            .is_creature_type(context.owner()?, self.kind)
            .map(flag)
    }
}

/// Reports whether the actor belongs to a child race.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x16d, name = "IsChild", owner, console_result = flag, description = "Checks whether the actor is a child.", docs = "https://geckwiki.com/index.php/IsChild", audit = "openfnv-obscript/src/vm/command/commands/actor/identity.rs;openfnv-obscript/src/tests/actor_commands.rs")]
struct IsChild {}

impl ExecuteCommand for IsChild {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context.host.is_child(context.owner()?).map(flag)
    }
}

/// Reports whether the actor's race is playable.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x0fe, name = "GetIsPlayableRace", owner, console_result = flag, description = "Checks whether the actor race is playable.", docs = "https://geckwiki.com/index.php/GetIsPlayableRace", audit = "openfnv-obscript/src/vm/command/commands/actor/identity.rs;openfnv-obscript/src/tests/actor_commands.rs")]
struct GetIsPlayableRace {}

impl ExecuteCommand for GetIsPlayableRace {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context.host.is_playable_race(context.owner()?).map(flag)
    }
}

/// Reports whether the actor's race matches a race form.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x045, name = "GetIsRace", owner, console_result = flag, description = "Checks whether the actor has a race.", docs = "https://geckwiki.com/index.php/GetIsRace", audit = "openfnv-obscript/src/vm/command/commands/actor/identity.rs;openfnv-obscript/src/tests/actor_commands.rs")]
struct GetIsRace {
    /// Race form compared with the actor base.
    #[arg(reference)]
    race: FormId,
}

impl ExecuteCommand for GetIsRace {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context.host.is_race(context.owner()?, self.race).map(flag)
    }
}

/// Reports whether the actor's class matches a class form.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x044, name = "GetIsClass", owner, console_result = flag, description = "Checks whether the actor has a class.", docs = "https://geckwiki.com/index.php/GetIsClass", audit = "openfnv-obscript/src/vm/command/commands/actor/identity.rs;openfnv-obscript/src/tests/actor_commands.rs")]
struct GetIsClass {
    /// Class form compared with the actor base.
    #[arg(reference)]
    class: FormId,
}

impl ExecuteCommand for GetIsClass {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context
            .host
            .is_class(context.owner()?, self.class)
            .map(flag)
    }
}

/// Reports whether the actor's sex matches an engine sex code.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x046, name = "GetIsSex", owner, console_result = flag, description = "Checks whether the actor has a sex.", docs = "https://geckwiki.com/index.php/GetIsSex", audit = "openfnv-obscript/src/vm/command/commands/actor/identity.rs;openfnv-obscript/src/tests/actor_commands.rs")]
struct GetIsSex {
    /// Engine sex code (`0` male, `1` female).
    #[arg(integer)]
    sex: i32,
}

impl ExecuteCommand for GetIsSex {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context.host.is_sex(context.owner()?, self.sex).map(flag)
    }
}

/// Reports whether the actor's voice type matches a voice-type form.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x1ab, name = "GetIsVoiceType", owner, console_result = flag, description = "Checks whether the actor has a voice type.", docs = "https://geckwiki.com/index.php/GetIsVoiceType", audit = "openfnv-obscript/src/vm/command/commands/actor/identity.rs;openfnv-obscript/src/tests/actor_commands.rs")]
struct GetIsVoiceType {
    /// Voice-type form compared with the actor base.
    #[arg(reference)]
    voice: FormId,
}

impl ExecuteCommand for GetIsVoiceType {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context
            .host
            .is_voice_type(context.owner()?, self.voice)
            .map(flag)
    }
}

/// Reports whether the caller and another actor share a race.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x02b, name = "SameRace", owner, console_result = flag, description = "Checks whether two actors share a race.", docs = "https://geckwiki.com/index.php/SameRace", audit = "openfnv-obscript/src/vm/command/commands/actor/identity.rs;openfnv-obscript/src/tests/actor_commands.rs")]
struct SameRace {
    /// Actor compared with the caller.
    #[arg(reference)]
    target: FormId,
}

impl ExecuteCommand for SameRace {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context
            .host
            .same_race(context.owner()?, self.target)
            .map(flag)
    }
}

/// Reports whether the caller and another actor share a sex.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x02c, name = "SameSex", owner, console_result = flag, description = "Checks whether two actors share a sex.", docs = "https://geckwiki.com/index.php/SameSex", audit = "openfnv-obscript/src/vm/command/commands/actor/identity.rs;openfnv-obscript/src/tests/actor_commands.rs")]
struct SameSex {
    /// Actor compared with the caller.
    #[arg(reference)]
    target: FormId,
}

impl ExecuteCommand for SameSex {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context
            .host
            .same_sex(context.owner()?, self.target)
            .map(flag)
    }
}

/// Reports whether the caller shares a race with the player.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x086, name = "SameRaceAsPC", owner, console_result = flag, description = "Checks whether the actor shares a race with the player.", docs = "https://geckwiki.com/index.php/SameRaceAsPC", audit = "openfnv-obscript/src/vm/command/commands/actor/identity.rs;openfnv-obscript/src/tests/actor_commands.rs")]
struct SameRaceAsPc {}

impl ExecuteCommand for SameRaceAsPc {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context
            .host
            .same_race(context.owner()?, crate::host::PLAYER_REFERENCE)
            .map(flag)
    }
}

/// Reports whether the caller shares a sex with the player.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x087, name = "SameSexAsPC", owner, console_result = flag, description = "Checks whether the actor shares a sex with the player.", docs = "https://geckwiki.com/index.php/SameSexAsPC", audit = "openfnv-obscript/src/vm/command/commands/actor/identity.rs;openfnv-obscript/src/tests/actor_commands.rs")]
struct SameSexAsPc {}

impl ExecuteCommand for SameSexAsPc {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context
            .host
            .same_sex(context.owner()?, crate::host::PLAYER_REFERENCE)
            .map(flag)
    }
}

/// Reports whether the player's class matches a class form.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x081, name = "GetPCIsClass", console_result = flag, description = "Checks whether the player has a class.", docs = "https://geckwiki.com/index.php/GetPCIsClass", audit = "openfnv-obscript/src/vm/command/commands/actor/identity.rs;openfnv-obscript/src/tests/actor_commands.rs")]
struct GetPcIsClass {
    /// Class form compared with the player.
    #[arg(reference)]
    class: FormId,
}

impl ExecuteCommand for GetPcIsClass {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context.host.pc_is_class(self.class).map(flag)
    }
}

/// Reports whether the player's race matches a race form.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x082, name = "GetPCIsRace", console_result = flag, description = "Checks whether the player has a race.", docs = "https://geckwiki.com/index.php/GetPCIsRace", audit = "openfnv-obscript/src/vm/command/commands/actor/identity.rs;openfnv-obscript/src/tests/actor_commands.rs")]
struct GetPcIsRace {
    /// Race form compared with the player.
    #[arg(reference)]
    race: FormId,
}

impl ExecuteCommand for GetPcIsRace {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context.host.pc_is_race(self.race).map(flag)
    }
}

/// Reports whether the player's sex matches an engine sex code.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x083, name = "GetPCIsSex", console_result = flag, description = "Checks whether the player has a sex.", docs = "https://geckwiki.com/index.php/GetPCIsSex", audit = "openfnv-obscript/src/vm/command/commands/actor/identity.rs;openfnv-obscript/src/tests/actor_commands.rs")]
struct GetPcIsSex {
    /// Engine sex code (`0` male, `1` female).
    #[arg(integer)]
    sex: i32,
}

impl ExecuteCommand for GetPcIsSex {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context.host.pc_is_sex(self.sex).map(flag)
    }
}

/// Reports whether the actor's karma alignment matches an alignment code.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x1da, name = "GetIsAlignment", owner, console_result = flag, description = "Checks whether the actor karma alignment matches.", docs = "https://geckwiki.com/index.php/GetIsAlignment", audit = "openfnv-obscript/src/vm/command/commands/actor/identity.rs;openfnv-obscript/src/tests/actor_commands.rs")]
struct GetIsAlignment {
    /// Numeric alignment bucket from evil/very evil through neutral to good.
    #[arg(integer)]
    alignment: i32,
}

impl ExecuteCommand for GetIsAlignment {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context
            .host
            .is_alignment(context.owner()?, self.alignment)
            .map(flag)
    }
}

/// Reports whether the actor is sneaking.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x11e, name = "IsSneaking", owner, console_result = flag, description = "Checks whether the actor is sneaking.", docs = "https://geckwiki.com/index.php/IsSneaking", audit = "openfnv-obscript/src/vm/command/commands/actor/identity.rs;openfnv-obscript/src/tests/actor_commands.rs")]
struct IsSneaking {}

impl ExecuteCommand for IsSneaking {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context.host.is_sneaking(context.owner()?).map(flag)
    }
}

/// Reports whether the actor belongs to an evil faction.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x139, name = "IsActorEvil", owner, console_result = flag, description = "Checks whether the actor is in an evil faction.", docs = "https://geckwiki.com/index.php/IsActorEvil", audit = "openfnv-obscript/src/vm/command/commands/actor/identity.rs;openfnv-obscript/src/tests/actor_commands.rs")]
struct IsActorEvil {}

impl ExecuteCommand for IsActorEvil {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context.host.is_actor_evil(context.owner()?).map(flag)
    }
}
