//! Essential, death, resurrection and killer commands.

use super::super::flag;
use super::super::prelude::*;
use crate::host::PLAYER_REFERENCE;

/// Converts an optional zero form ID to `None`.
fn optional_form(form: FormId) -> Option<FormId> {
    (form.raw() != 0).then_some(form)
}

/// Reports whether the actor base or reference override marks the actor essential.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x162, name = "IsEssential", owner, console_result = flag, description = "Checks whether the actor is essential.", docs = "https://geckwiki.com/index.php/IsEssential", audit = "openfnv-obscript/src/vm/command/commands/actor/death.rs;openfnv-obscript/src/tests/actor_commands.rs")]
struct IsEssential {}

impl ExecuteCommand for IsEssential {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context.host.is_essential(context.owner()?).map(flag)
    }
}

/// Sets or clears the essential flag on an actor base form.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x003, name = "SetEssential", console_result = silent, description = "Sets whether an actor base is essential.", docs = "https://geckwiki.com/index.php/SetEssential", audit = "openfnv-obscript/src/vm/command/commands/actor/death.rs;openfnv-obscript/src/tests/actor_commands.rs")]
struct SetEssential {
    /// Actor base form whose flag changes.
    #[arg(reference)]
    base: FormId,

    /// Optional non-zero value sets essential; omitted defaults to essential.
    #[arg(integer, optional, default = 1)]
    value: i32,
}

impl ExecuteCommand for SetEssential {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context
            .host
            .set_actor_base_essential(self.base, self.value != 0)?;

        Ok(0.0)
    }
}

/// Reports whether a reference has the reference-specific essential override.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x272, name = "IsActorRefEssential", console_result = flag, description = "Is an actor reference essential", docs = "https://geckwiki.com/index.php/IsActorRefEssential", audit = "openfnv-obscript/src/vm/command/commands/actor/death.rs;openfnv-obscript/src/tests/actor_commands.rs")]
struct IsActorRefEssential {}

impl ExecuteCommand for IsActorRefEssential {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        let owner = context.owner.unwrap_or(PLAYER_REFERENCE);

        context.host.is_actor_ref_essential(owner).map(flag)
    }
}

/// Sets a reference's essential override.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x273, name = "SetActorRefEssential", console_result = silent, description = "Set actor reference to essential", docs = "https://geckwiki.com/index.php/SetActorRefEssential", audit = "openfnv-obscript/src/vm/command/commands/actor/death.rs;openfnv-obscript/src/tests/actor_commands.rs")]
struct SetActorRefEssential {
    /// Non-zero makes the reference essential.
    #[arg(integer)]
    value: i32,
}

impl ExecuteCommand for SetActorRefEssential {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        let target = context.owner.unwrap_or(PLAYER_REFERENCE);

        context
            .host
            .set_actor_ref_essential(target, self.value != 0)?;

        Ok(0.0)
    }
}

/// Reports whether the actor is dead.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x02e, name = "GetDead", owner, console_result = flag, description = "Returns whether the reference is dead.", docs = "https://geckwiki.com/index.php/GetDead", audit = "openfnv-obscript/src/vm/command/commands/actor/death.rs;openfnv-obscript/src/tests/actor_commands.rs")]
struct GetDead {}

impl ExecuteCommand for GetDead {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context.host.is_dead(context.owner()?).map(flag)
    }
}

/// Counts dead references of one actor base.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x054, name = "GetDeadCount", console_result = integer, description = "Counts dead references of an actor base.", docs = "https://geckwiki.com/index.php/GetDeadCount", audit = "openfnv-obscript/src/vm/command/commands/actor/death.rs;openfnv-obscript/src/tests/actor_commands.rs")]
struct GetDeadCount {
    /// Actor base form counted in the dead total.
    #[arg(reference)]
    base: FormId,
}

impl ExecuteCommand for GetDeadCount {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        Ok(f64::from(context.host.dead_count(self.base)?))
    }
}

/// Kills the calling actor with an optional killer and limb flags.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x08b, name = "KillActor", owner, console_result = silent, alias = "kill", description = "Kills the calling actor.", docs = "https://geckwiki.com/index.php/KillActor", audit = "openfnv-obscript/src/vm/command/commands/actor/death.rs;openfnv-obscript/src/tests/actor_commands.rs")]
struct KillActor {
    /// Optional killer actor reference.
    #[arg(reference, optional, default = FormId::from_raw(0))]
    killer: FormId,

    /// Optional body-part selector retained for combat parity.
    #[arg(integer, optional, default = -1)]
    body_part: i32,

    /// Optional dismemberment flag retained for combat parity.
    #[arg(integer, optional, default = -1)]
    dismember: i32,
}

impl ExecuteCommand for KillActor {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        let _ = (self.body_part, self.dismember);

        context
            .host
            .kill_actor(context.owner()?, optional_form(self.killer))?;

        Ok(0.0)
    }
}

/// Kills every loaded actor.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x13f, name = "KillAllActors", console_result = silent, alias = "killall", description = "Kills all loaded actors.", docs = "https://geckwiki.com/index.php/KillAllActors", audit = "openfnv-obscript/src/vm/command/commands/actor/death.rs;openfnv-obscript/src/tests/actor_commands.rs")]
struct KillAllActors {
    /// Optional killer actor reference.
    #[arg(reference, optional, default = FormId::from_raw(0))]
    killer: FormId,
}

impl ExecuteCommand for KillAllActors {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context.host.kill_all_actors(optional_form(self.killer))?;

        Ok(0.0)
    }
}

/// Resurrects the calling actor and restores health.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x08c, name = "ResurrectActor", owner, console_result = silent, alias = "resurrect", description = "Resurrects the calling actor.", docs = "https://geckwiki.com/index.php/ResurrectActor", audit = "openfnv-obscript/src/vm/command/commands/actor/death.rs;openfnv-obscript/src/tests/actor_commands.rs")]
struct ResurrectActor {
    /// Optional reset flag retained for actor reset parity.
    #[arg(integer, optional, default = 0)]
    reset: i32,
}

impl ExecuteCommand for ResurrectActor {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        let _ = self.reset;

        context.host.resurrect_actor(context.owner()?)?;

        Ok(0.0)
    }
}

/// Returns game-clock hours since the actor died.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x169, name = "GetTimeDead", owner, console_result = float, description = "Returns game hours since the actor died.", docs = "https://geckwiki.com/index.php/GetTimeDead", audit = "openfnv-obscript/src/vm/command/commands/actor/death.rs;openfnv-obscript/src/tests/actor_commands.rs")]
struct GetTimeDead {}

impl ExecuteCommand for GetTimeDead {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        let value = context.host.time_dead(context.owner()?)?;

        Ok(f64::from(value))
    }
}

/// Returns the recorded cause-of-death code, or `-1` when unset.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x18d, name = "GetCauseofDeath", owner, console_result = integer, description = "What killed the actor", docs = "https://geckwiki.com/index.php/GetCauseofDeath", audit = "openfnv-obscript/src/vm/command/commands/actor/death.rs;openfnv-obscript/src/tests/actor_commands.rs")]
struct GetCauseOfDeath {}

impl ExecuteCommand for GetCauseOfDeath {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        Ok(f64::from(context.host.cause_of_death(context.owner()?)?))
    }
}

/// Reports whether another actor killed the caller.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x199, name = "IsKiller", owner, console_result = flag, description = "Checks whether an actor killed the caller.", docs = "https://geckwiki.com/index.php/IsKiller", audit = "openfnv-obscript/src/vm/command/commands/actor/death.rs;openfnv-obscript/src/tests/actor_commands.rs")]
struct IsKiller {
    /// Actor checked as the caller's killer.
    #[arg(reference)]
    killer: FormId,
}

impl ExecuteCommand for IsKiller {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context
            .host
            .is_killer(context.owner()?, self.killer)
            .map(flag)
    }
}

/// Reports whether the caller's killer belongs to a form list.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x19a, name = "IsKillerObject", owner, console_result = flag, description = "Checks whether the killer is in a form list.", docs = "https://geckwiki.com/index.php/IsKillerObject", audit = "openfnv-obscript/src/vm/command/commands/actor/death.rs;openfnv-obscript/src/tests/actor_commands.rs")]
struct IsKillerObject {
    /// Form list containing acceptable killer forms.
    #[arg(reference)]
    list: FormId,
}

impl ExecuteCommand for IsKillerObject {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context
            .host
            .killer_in_list(context.owner()?, self.list)
            .map(flag)
    }
}
