//! actor

use super::super::prelude::*;

/// Plays an idle on the calling actor.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x190,
    name = "PlayIdle",
    owner,
    description = "Play this idle on the current actor.",
    docs = "https://geckwiki.com/index.php/PlayIdle",
    audit = "openfnv-obscript/src/vm/command/commands/opening.rs;openfnv-obscript/src/tests/commands.rs"
)]
struct PlayIdle {
    /// Idle editor ID.
    #[arg(string)]
    idle: String,
}

impl ExecuteCommand for PlayIdle {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context.host.push_action(ScriptAction::PlayIdle {
            actor: context.owner()?,
            idle: crate::state::IdleEditorId { idle: self.idle },
        })?;

        Ok(0.0)
    }
}

/// Makes the calling actor look at a target.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x05c,
    name = "Look",
    owner,
    description = "Makes the actor look at a target.",
    docs = "https://geckwiki.com/index.php/Look",
    audit = "openfnv-obscript/src/vm/command/commands/opening.rs;openfnv-obscript/src/tests/commands.rs"
)]
struct Look {
    /// Target reference looked at.
    #[arg(reference)]
    target: FormId,

    /// Optional non-zero flag.
    #[arg(integer, optional, default = 0)]
    flag: FlagArg,
}

impl ExecuteCommand for Look {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        let _ = self.flag.value();
        context.host.push_action(ScriptAction::LookAt {
            actor: context.owner()?,
            target: self.target,
        })?;

        Ok(0.0)
    }
}

/// Stops the calling actor's look target.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x05d,
    name = "StopLook",
    owner,
    description = "Stops the actor look target.",
    docs = "https://geckwiki.com/index.php/StopLook",
    audit = "openfnv-obscript/src/vm/command/commands/opening.rs;openfnv-obscript/src/tests/commands.rs"
)]
struct StopLook {}

impl ExecuteCommand for StopLook {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context.host.push_action(ScriptAction::StopLook {
            actor: context.owner()?,
        })?;

        Ok(0.0)
    }
}

/// Assigns a script package to the calling actor.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x097,
    name = "AddScriptPackage",
    owner,
    description = "Assigns a script package.",
    docs = "https://geckwiki.com/index.php/AddScriptPackage",
    audit = "openfnv-obscript/src/vm/command/commands/opening.rs;openfnv-obscript/src/tests/commands.rs"
)]
struct AddScriptPackage {
    /// Package form assigned.
    #[arg(reference)]
    package: FormId,
}

impl ExecuteCommand for AddScriptPackage {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context.host.push_action(ScriptAction::AddScriptPackage {
            actor: context.owner()?,
            package: self.package,
        })?;

        Ok(0.0)
    }
}

/// Removes the calling actor's script package.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x098,
    name = "RemoveScriptPackage",
    owner,
    description = "Removes the current script package.",
    docs = "https://geckwiki.com/index.php/RemoveScriptPackage",
    audit = "openfnv-obscript/src/vm/command/commands/opening.rs;openfnv-obscript/src/tests/commands.rs"
)]
struct RemoveScriptPackage {}

impl ExecuteCommand for RemoveScriptPackage {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context
            .host
            .push_action(ScriptAction::RemoveScriptPackage {
                actor: context.owner()?,
            })?;

        Ok(0.0)
    }
}

/// Re-evaluates the calling actor's package.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x05e,
    name = "EvaluatePackage",
    owner,
    alias = "evp",
    description = "Re-evaluates the actor package.",
    docs = "https://geckwiki.com/index.php/EvaluatePackage",
    audit = "openfnv-obscript/src/vm/command/commands/opening.rs;openfnv-obscript/src/tests/commands.rs"
)]
struct EvaluatePackage {}

impl ExecuteCommand for EvaluatePackage {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        push_reset_ai(context)
    }
}

/// Resets the calling actor's AI.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x1fa,
    name = "ResetAI",
    owner,
    description = "Resets actor AI.",
    docs = "https://geckwiki.com/index.php/ResetAI",
    audit = "openfnv-obscript/src/vm/command/commands/opening.rs;openfnv-obscript/src/tests/commands.rs"
)]
struct ResetAi {}

impl ExecuteCommand for ResetAi {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        push_reset_ai(context)
    }
}

/// Returns the furniture marker id currently used by an actor.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x0a0,
    name = "GetFurnitureMarkerID",
    owner,
    description = "Returns the current furniture marker id.",
    docs = "https://geckwiki.com/index.php/GetFurnitureMarkerID",
    audit = "openfnv-obscript/src/vm/command/commands/opening.rs;openfnv-obscript/src/tests/commands.rs"
)]
struct GetFurnitureMarkerId {}

impl ExecuteCommand for GetFurnitureMarkerId {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        let _ = context.owner()?;

        Ok(0.0)
    }
}

/// Reports whether an actor currently uses a furniture reference.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x0a2,
    name = "IsCurrentFurnitureRef",
    owner,
    description = "Returns whether the actor uses this furniture.",
    docs = "https://geckwiki.com/index.php/IsCurrentFurnitureRef",
    audit = "openfnv-obscript/src/vm/command/commands/opening.rs;openfnv-obscript/src/tests/commands.rs"
)]
struct IsCurrentFurnitureRef {
    /// Furniture reference checked.
    #[arg(reference)]
    furniture: FormId,
}

impl ExecuteCommand for IsCurrentFurnitureRef {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        Ok(flag(context.host.is_current_furniture_ref(
            context.owner()?,
            self.furniture,
        )))
    }
}

/// Plays a topic line from the calling speaker to a target.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x034,
    name = "SayTo",
    owner,
    description = "Plays a topic line from the speaker to a target.",
    docs = "https://geckwiki.com/index.php/SayTo",
    audit = "openfnv-obscript/src/vm/command/commands/opening.rs;openfnv-obscript/src/tests/commands.rs"
)]
struct SayTo {
    /// Listening target reference.
    #[arg(reference)]
    target: FormId,

    /// Topic form started.
    #[arg(reference)]
    topic: FormId,

    /// Opaque SayTo speaker flag retained for parity.
    #[arg(integer, optional, default = 0)]
    first: FirstArg,

    /// Opaque SayTo target flag retained for parity.
    #[arg(integer, optional, default = 0)]
    second: SecondArg,
}

impl ExecuteCommand for SayTo {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        let _ = (self.first.value(), self.second.value());
        context.host.push_action(ScriptAction::SayTo {
            speaker: context.owner()?,
            target: self.target,
            topic: self.topic,
        })?;

        Ok(0.0)
    }
}

/// Starts a conversation from the calling speaker.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x056,
    name = "StartConversation",
    owner,
    description = "Start a conversation [Bob.StartConversation Joe, SecretTopic]",
    docs = "https://geckwiki.com/index.php/StartConversation",
    audit = "openfnv-obscript/src/vm/command/commands/opening.rs;openfnv-obscript/src/tests/commands.rs"
)]
struct StartConversation {
    /// Target reference of the conversation.
    #[arg(reference)]
    target: FormId,

    /// Optional starting topic.
    #[arg(reference, optional, default = FormId::from_raw(0))]
    topic: FormId,
}

impl ExecuteCommand for StartConversation {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context.host.push_action(ScriptAction::StartConversation {
            speaker: context.owner()?,
            target: Some(self.target),
            topic: (self.topic.raw() != 0).then_some(self.topic),
        })?;

        Ok(0.0)
    }
}

/// Reports whether the calling actor is talking.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x08d,
    name = "IsTalking",
    owner,
    description = "Returns whether the actor is talking.",
    docs = "https://geckwiki.com/index.php/IsTalking",
    audit = "openfnv-obscript/src/vm/command/commands/opening.rs;openfnv-obscript/src/tests/commands.rs"
)]
struct IsTalking {}

impl ExecuteCommand for IsTalking {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        Ok(flag(context.host.is_talking(context.owner()?)))
    }
}

/// Activates the calling reference or an optional target.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x00d,
    name = "Activate",
    owner,
    description = "Activates a reference.",
    docs = "https://geckwiki.com/index.php/Activate",
    audit = "openfnv-obscript/src/vm/command/commands/opening.rs;openfnv-obscript/src/tests/commands.rs"
)]
struct Activate {
    /// Optional reference form activated instead of the owner.
    #[arg(reference, optional, default = FormId::from_raw(0))]
    target: FormId,

    /// Optional non-zero flag.
    #[arg(integer, optional, default = 0)]
    flag: FlagArg,
}

impl ExecuteCommand for Activate {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        let _ = self.flag.value();
        let owner = context.owner().ok();
        let target = (self.target.raw() != 0).then_some(self.target);
        let reference = owner.or(target).ok_or(ScriptError::MissingOwner)?;
        let activator = target
            .filter(|form| owner.is_some() && *form != reference)
            .unwrap_or(FormId::from_raw(0x0000_0014));

        context.host.push_action(ScriptAction::Activate {
            reference,
            activator,
        })?;

        Ok(0.0)
    }
}

/// Reports whether an owner is the reference that triggered an event.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x069,
    name = "IsActionRef",
    description = "Checks whether a reference is the event action ref.",
    docs = "https://geckwiki.com/index.php/IsActionRef",
    audit = "openfnv-obscript/src/vm/command/commands/opening.rs;openfnv-obscript/src/tests/commands.rs"
)]
struct IsActionRef {
    /// Reference compared with the event action ref.
    #[arg(reference)]
    target: FormId,
}

impl ExecuteCommand for IsActionRef {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        Ok(flag(
            context.host.is_action_ref(FormId::from_raw(0), self.target),
        ))
    }
}

/// Queues an AI reset for the calling actor and returns command success.
fn push_reset_ai(context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
    context.host.push_action(ScriptAction::ResetAi {
        actor: context.owner()?,
    })?;

    Ok(0.0)
}
