//! quest

use super::super::prelude::*;

/// Returns a quest's current stage.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x03a,
    name = "GetStage",
    description = "Returns the quest stage.",
    docs = "https://geckwiki.com/index.php/GetStage",
    audit = "openfnv-obscript/src/vm/command/commands/opening.rs;openfnv-obscript/src/tests/commands.rs"
)]
struct GetStage {
    /// Quest whose stage is read.
    #[arg(reference)]
    quest: FormId,
}

impl ExecuteCommand for GetStage {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context.host.quest_stage(self.quest).map(f64::from)
    }
}

/// Records a quest stage and queues its stage script.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x039,
    name = "SetStage",
    description = "Sets the quest stage.",
    docs = "https://geckwiki.com/index.php/SetStage",
    audit = "openfnv-obscript/src/vm/command/commands/opening.rs;openfnv-obscript/src/tests/commands.rs"
)]
struct SetStage {
    /// Quest whose stage changes.
    #[arg(reference)]
    quest: FormId,

    /// Quest stage number to record and queue.
    #[arg(integer)]
    stage: StageArg,
}

impl ExecuteCommand for SetStage {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context.host.set_stage(self.quest, self.stage.value())?;

        Ok(0.0)
    }
}

/// Reports whether a quest stage has been set.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x03b,
    name = "GetStageDone",
    description = "Returns whether a quest stage is done.",
    docs = "https://geckwiki.com/index.php/GetStageDone",
    audit = "openfnv-obscript/src/vm/command/commands/opening.rs;openfnv-obscript/src/tests/commands.rs"
)]
struct GetStageDone {
    /// Quest checked.
    #[arg(reference)]
    quest: FormId,

    /// Stage checked.
    #[arg(integer)]
    stage: StageArg,
}

impl ExecuteCommand for GetStageDone {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context
            .host
            .stage_done(self.quest, self.stage.value())
            .map(flag)
    }
}

/// Starts a quest.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x036,
    name = "StartQuest",
    description = "Starts a quest.",
    docs = "https://geckwiki.com/index.php/StartQuest",
    audit = "openfnv-obscript/src/vm/command/commands/opening.rs;openfnv-obscript/src/tests/commands.rs"
)]
struct StartQuest {
    /// Quest started.
    #[arg(reference)]
    quest: FormId,
}

impl ExecuteCommand for StartQuest {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context.host.start_quest(self.quest)?;

        Ok(0.0)
    }
}

/// Stops a quest.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x037,
    name = "StopQuest",
    description = "Stops a quest.",
    docs = "https://geckwiki.com/index.php/StopQuest",
    audit = "openfnv-obscript/src/vm/command/commands/opening.rs;openfnv-obscript/src/tests/commands.rs"
)]
struct StopQuest {
    /// Quest stopped.
    #[arg(reference)]
    quest: FormId,
}

impl ExecuteCommand for StopQuest {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context.host.stop_quest(self.quest)?;

        Ok(0.0)
    }
}

/// Reports whether a quest is running.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x038,
    name = "GetQuestRunning",
    alias = "GetQR",
    description = "Returns whether the quest is running.",
    docs = "https://geckwiki.com/index.php/GetQuestRunning",
    audit = "openfnv-obscript/src/vm/command/commands/opening.rs;openfnv-obscript/src/tests/commands.rs"
)]
struct GetQuestRunning {
    /// Quest checked.
    #[arg(reference)]
    quest: FormId,
}

impl ExecuteCommand for GetQuestRunning {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context.host.quest_running(self.quest).map(flag)
    }
}

/// Marks a quest completed.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x071,
    name = "CompleteQuest",
    description = "Completes a quest.",
    docs = "https://geckwiki.com/index.php/CompleteQuest",
    audit = "openfnv-obscript/src/vm/command/commands/opening.rs;openfnv-obscript/src/tests/commands.rs"
)]
struct CompleteQuest {
    /// Quest completed.
    #[arg(reference)]
    quest: FormId,
}

impl ExecuteCommand for CompleteQuest {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context.host.complete_quest(self.quest)?;

        Ok(0.0)
    }
}

/// Reports whether a quest is completed.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x222,
    name = "GetQuestCompleted",
    alias = "GetQC",
    description = "Returns whether the quest is completed.",
    docs = "https://geckwiki.com/index.php/GetQuestCompleted",
    audit = "openfnv-obscript/src/vm/command/commands/opening.rs;openfnv-obscript/src/tests/commands.rs"
)]
struct GetQuestCompleted {
    /// Quest checked.
    #[arg(reference)]
    quest: FormId,
}

impl ExecuteCommand for GetQuestCompleted {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context.host.quest_completed(self.quest).map(flag)
    }
}

/// Records the player's in-character-generation flag.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x0e7,
    name = "SetInChargen",
    description = "A value of 1 will be in chargen.",
    docs = "https://geckwiki.com/index.php/SetInChargen",
    audit = "openfnv-obscript/src/vm/command/commands/opening.rs;openfnv-obscript/src/tests/commands.rs"
)]
struct SetInChargen {
    /// Non-zero marks the player in character generation.
    #[arg(integer)]
    value: i32,
}

impl ExecuteCommand for SetInChargen {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context.host.set_in_chargen(self.value != 0);

        Ok(0.0)
    }
}

/// Reports whether the player is in character generation.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x27f,
    name = "GetInCharGen",
    description = "A value of 1 will be in chargen.",
    docs = "https://geckwiki.com/index.php/GetInCharGen",
    audit = "openfnv-obscript/src/vm/command/commands/opening.rs;openfnv-obscript/src/tests/commands.rs"
)]
struct GetInChargen {}

impl ExecuteCommand for GetInChargen {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        Ok(flag(context.host.in_chargen()))
    }
}

/// Adds a note item to the player.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x17c,
    name = "AddNote",
    alias = "AN",
    description = "Adds a note to the player.",
    docs = "https://geckwiki.com/index.php/AddNote",
    audit = "openfnv-obscript/src/vm/command/commands/opening.rs;openfnv-obscript/src/tests/commands.rs"
)]
struct AddNote {
    /// Note form added.
    #[arg(reference)]
    note: FormId,
}

impl ExecuteCommand for AddNote {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context
            .host
            .add_item(FormId::from_raw(0x0000_0014), self.note, 1, None)?;
        context
            .host
            .push_action(ScriptAction::AddNote { note: self.note })?;

        Ok(0.0)
    }
}

/// Awards one achievement identifier.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x14a,
    name = "AddAchievement",
    description = "Awards an achievement.",
    docs = "https://geckwiki.com/index.php/AddAchievement",
    audit = "openfnv-obscript/src/vm/command/commands/opening.rs;openfnv-obscript/src/tests/commands.rs"
)]
struct AddAchievement {
    /// Achievement identifier.
    #[arg(integer)]
    id: i32,
}

impl ExecuteCommand for AddAchievement {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context
            .host
            .push_action(ScriptAction::AddAchievement { id: self.id })?;

        Ok(0.0)
    }
}

/// Returns one player miscellaneous statistic.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x138,
    name = "GetPCMiscStat",
    alias = "GetPCMS",
    description = "Returns a player miscellaneous statistic.",
    docs = "https://geckwiki.com/index.php/GetPCMiscStat",
    audit = "openfnv-obscript/src/vm/command/commands/opening.rs;openfnv-obscript/src/tests/commands.rs"
)]
struct GetPcMiscStat {
    /// Miscellaneous stat category index.
    #[arg(integer)]
    stat: i32,
}

impl ExecuteCommand for GetPcMiscStat {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        let _ = (self.stat, context);

        Ok(0.0)
    }
}
