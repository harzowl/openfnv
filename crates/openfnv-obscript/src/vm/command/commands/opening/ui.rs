//! ui

use super::super::{flag, prelude::*};
use crate::state::ScriptAction;
use crate::vm::command::arguments::*;

/// Shows one message form.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x059,
    name = "ShowMessage",
    description = "Show a message box.",
    docs = "https://geckwiki.com/index.php/ShowMessage",
    audit = "openfnv-obscript/src/vm/command/commands/opening.rs;openfnv-obscript/src/tests/commands.rs"
)]
struct ShowMessage {
    /// Message form displayed.
    #[arg(reference)]
    message: FormId,
}

impl ExecuteCommand for ShowMessage {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context.host.push_action(ScriptAction::ShowMessage {
            message: self.message,
            flags: crate::state::MessageFlags { flags: 0 },
        })?;

        Ok(0.0)
    }
}

/// Returns the last message-box button pressed.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x01f,
    name = "GetButtonPressed",
    description = "Returns the message-box button pressed.",
    docs = "https://geckwiki.com/index.php/GetButtonPressed",
    audit = "openfnv-obscript/src/vm/command/commands/opening.rs;openfnv-obscript/src/tests/commands.rs"
)]
struct GetButtonPressed {}

impl ExecuteCommand for GetButtonPressed {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        Ok(f64::from(context.host.take_button_pressed()))
    }
}

/// Opens the player name-entry dialog.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x1e1,
    name = "GetPlayerName",
    description = "Opens the player name dialog.",
    docs = "https://geckwiki.com/index.php/GetPlayerName",
    audit = "openfnv-obscript/src/vm/command/commands/opening.rs;openfnv-obscript/src/tests/commands.rs"
)]
struct GetPlayerName {}

impl ExecuteCommand for GetPlayerName {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context.host.push_action(ScriptAction::RequestPlayerName)?;

        Ok(0.0)
    }
}

/// Opens the appearance editor.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x0da,
    name = "ShowRaceMenu",
    description = "Opens the appearance editor.",
    docs = "https://geckwiki.com/index.php/ShowRaceMenu",
    audit = "openfnv-obscript/src/vm/command/commands/opening.rs;openfnv-obscript/src/tests/commands.rs"
)]
struct ShowRaceMenu {}

impl ExecuteCommand for ShowRaceMenu {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context.host.push_action(ScriptAction::ShowRaceMenu)?;

        Ok(0.0)
    }
}

/// Opens the tag-skill selection screen.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x21a,
    name = "SetTagSkills",
    description = "Opens the tag-skill screen.",
    docs = "https://geckwiki.com/index.php/SetTagSkills",
    audit = "openfnv-obscript/src/vm/command/commands/opening.rs;openfnv-obscript/src/tests/commands.rs"
)]
struct SetTagSkills {
    /// Number of tags to assign.
    #[arg(integer)]
    count: i32,

    /// Optional non-zero flag showing the selection menu.
    #[arg(integer, optional, default = 1)]
    show_menu: i32,
}

impl ExecuteCommand for SetTagSkills {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        push_tag_skills(context, self.count, self.show_menu != 0)
    }
}

/// Adds tag-skill points without opening the screen.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x21b,
    name = "AddTagSkills",
    description = "Adds tag-skill points.",
    docs = "https://geckwiki.com/index.php/AddTagSkills",
    audit = "openfnv-obscript/src/vm/command/commands/opening.rs;openfnv-obscript/src/tests/commands.rs"
)]
struct AddTagSkills {
    /// Number of tag points added.
    #[arg(integer)]
    count: i32,
}

impl ExecuteCommand for AddTagSkills {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        push_tag_skills(context, self.count, false)
    }
}

/// Opens the SPECIAL allocator with a point budget.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x245,
    name = "ShowLoveTesterMenuParams",
    alias = "sltmp",
    description = "Opens the SPECIAL allocator with a budget.",
    docs = "https://geckwiki.com/index.php/ShowLoveTesterMenuParams",
    audit = "openfnv-obscript/src/vm/command/commands/opening.rs;openfnv-obscript/src/tests/commands.rs"
)]
struct ShowLoveTesterMenuParams {
    /// SPECIAL allocation points granted by the script.
    #[arg(integer)]
    budget: i32,
}

impl ExecuteCommand for ShowLoveTesterMenuParams {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context.host.push_action(ScriptAction::ShowLoveTesterMenu {
            budget: self.budget,
        })?;

        Ok(0.0)
    }
}

/// Opens the trait selection screen.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x268,
    name = "ShowTraitMenu",
    alias = "traitmenu",
    description = "Opens the trait menu.",
    docs = "https://geckwiki.com/index.php/ShowTraitMenu",
    audit = "openfnv-obscript/src/vm/command/commands/opening.rs;openfnv-obscript/src/tests/commands.rs"
)]
struct ShowTraitMenu {}

impl ExecuteCommand for ShowTraitMenu {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        push_trait_menu(context)
    }
}

/// Opens the alternate trait selection screen.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x247,
    name = "ShowTraitSelectMenu",
    alias = "stsm",
    description = "Opens the trait selector.",
    docs = "https://geckwiki.com/index.php/ShowTraitSelectMenu",
    audit = "openfnv-obscript/src/vm/command/commands/opening.rs;openfnv-obscript/src/tests/commands.rs"
)]
struct ShowTraitSelectMenu {}

impl ExecuteCommand for ShowTraitSelectMenu {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        push_trait_menu(context)
    }
}

/// Sets one of the player's three tag-skill slots.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x1cd,
    name = "SetPlayerTagSkill",
    description = "Sets one player tag-skill slot.",
    docs = "https://geckwiki.com/index.php/SetPlayerTagSkill",
    audit = "openfnv-obscript/src/vm/command/commands/opening.rs;openfnv-obscript/src/tests/commands.rs"
)]
struct SetPlayerTagSkill {
    /// Skill assigned to the slot.
    #[arg(actor_value)]
    skill: ActorValue,

    /// Zero-based tag slot.
    #[arg(integer)]
    slot: SlotArg,
}

impl ExecuteCommand for SetPlayerTagSkill {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        context
            .host
            .set_player_tag_skill(self.skill, self.slot.value())?;

        Ok(0.0)
    }
}

/// Reports whether one skill is a player tag skill.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x1ce,
    name = "IsPlayerTagSkill",
    description = "Returns whether a skill is tagged.",
    docs = "https://geckwiki.com/index.php/IsPlayerTagSkill",
    audit = "openfnv-obscript/src/vm/command/commands/opening.rs;openfnv-obscript/src/tests/commands.rs"
)]
struct IsPlayerTagSkill {
    /// Skill checked.
    #[arg(actor_value)]
    skill: ActorValue,
}

impl ExecuteCommand for IsPlayerTagSkill {
    fn execute(self, context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
        Ok(flag(context.host.is_player_tag_skill(self.skill)))
    }
}

/// Queues a tag-skill selection action and returns command success.
fn push_tag_skills(
    context: &mut CommandContext<'_>,
    count: i32,
    show_menu: bool,
) -> Result<f64, ScriptError> {
    context
        .host
        .push_action(ScriptAction::SetTagSkills { count, show_menu })?;

    Ok(0.0)
}

/// Queues the trait-selection action and returns command success.
fn push_trait_menu(context: &mut CommandContext<'_>) -> Result<f64, ScriptError> {
    context.host.push_action(ScriptAction::ShowTraitMenu)?;

    Ok(0.0)
}
