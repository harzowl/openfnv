//! objectives

use super::super::{flag, prelude::*};
use crate::vm::command::arguments::*;

/// Marks one quest objective visible in the HUD.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x1a3,
    name = "SetObjectiveDisplayed",
    description = "Set objective displayed status: 0-Off, 1-On",
    docs = "https://geckwiki.com/index.php/SetObjectiveDisplayed",
    audit = "openfnv-obscript/src/vm/command/commands/opening.rs;openfnv-obscript/src/tests/commands.rs"
)]
struct SetObjectiveDisplayed {
    /// Quest owning the objective.
    #[arg(reference)]
    quest: FormId,

    /// Objective index within the owning quest.
    #[arg(integer)]
    objective: ObjectiveArg,

    /// Non-zero displays the objective.
    #[arg(integer)]
    state: StateArg,
}

impl ExecuteCommand for SetObjectiveDisplayed {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context.host.set_objective_displayed(
            self.quest,
            self.objective.value(),
            self.state.value() != 0,
        )?;

        Ok(0.0)
    }
}

/// Marks one quest objective complete on the quest tracker.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x1a2,
    name = "SetObjectiveCompleted",
    description = "Set objective completion status: 0-Off, 1-On",
    docs = "https://geckwiki.com/index.php/SetObjectiveCompleted",
    audit = "openfnv-obscript/src/vm/command/commands/opening.rs;openfnv-obscript/src/tests/commands.rs"
)]
struct SetObjectiveCompleted {
    /// Quest owning the objective.
    #[arg(reference)]
    quest: FormId,

    /// Objective index within the owning quest.
    #[arg(integer)]
    objective: ObjectiveArg,

    /// Non-zero completes the objective.
    #[arg(integer)]
    state: StateArg,
}

impl ExecuteCommand for SetObjectiveCompleted {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context.host.set_objective_completed(
            self.quest,
            self.objective.value(),
            self.state.value() != 0,
        )?;

        Ok(0.0)
    }
}

/// Reports whether one quest objective is visible in the HUD.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x1a5,
    name = "GetObjectiveDisplayed",
    description = "Get objective displayed status: 0-Off, 1-On",
    docs = "https://geckwiki.com/index.php/GetObjectiveDisplayed",
    audit = "openfnv-obscript/src/vm/command/commands/opening.rs;openfnv-obscript/src/tests/commands.rs"
)]
struct GetObjectiveDisplayed {
    /// Quest owning the objective.
    #[arg(reference)]
    quest: FormId,

    /// Objective index within the owning quest.
    #[arg(integer)]
    objective: ObjectiveArg,
}

impl ExecuteCommand for GetObjectiveDisplayed {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context
            .host
            .objective_displayed(self.quest, self.objective.value())
            .map(flag)
    }
}

/// Reports whether one quest objective is marked complete.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x1a4,
    name = "GetObjectiveCompleted",
    description = "Get objective completion status: 0-Off, 1-On",
    docs = "https://geckwiki.com/index.php/GetObjectiveCompleted",
    audit = "openfnv-obscript/src/vm/command/commands/opening.rs;openfnv-obscript/src/tests/commands.rs"
)]
struct GetObjectiveCompleted {
    /// Quest owning the objective.
    #[arg(reference)]
    quest: FormId,

    /// Objective index within the owning quest.
    #[arg(integer)]
    objective: ObjectiveArg,
}

impl ExecuteCommand for GetObjectiveCompleted {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context
            .host
            .objective_completed(self.quest, self.objective.value())
            .map(flag)
    }
}

/// Completes every objective on a quest.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x1ad,
    name = "CompleteAllObjectives",
    description = "Complete all of a quest's objectives",
    docs = "https://geckwiki.com/index.php/CompleteAllObjectives",
    audit = "openfnv-obscript/src/vm/command/commands/opening.rs;openfnv-obscript/src/tests/commands.rs"
)]
struct CompleteAllObjectives {
    /// Quest whose objectives complete.
    #[arg(reference)]
    quest: FormId,
}

impl ExecuteCommand for CompleteAllObjectives {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context.host.complete_all_objectives(self.quest)?;

        Ok(0.0)
    }
}

/// Enables or disables automatic objective display.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x225,
    name = "AutoDisplayObjectives",
    description = "Enable or disable automatic objective display.",
    docs = "https://geckwiki.com/index.php/AutoDisplayObjectives",
    audit = "openfnv-obscript/src/vm/command/commands/opening.rs;openfnv-obscript/src/tests/commands.rs"
)]
struct AutoDisplayObjectives {
    /// Non-zero enables automatic display.
    #[arg(integer)]
    enabled: i32,
}

impl ExecuteCommand for AutoDisplayObjectives {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context.host.set_auto_display_objectives(self.enabled != 0);

        Ok(0.0)
    }
}
