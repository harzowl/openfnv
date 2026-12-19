//! Console toggle, travel and reference commands.

use super::{
    CommandContext, CommandResult, PLAYER_REFERENCE, lines_outcome, target_owner, toggle_outcome,
    travel_outcome,
};
use openfnv_data::ActorValue;

use crate::{ConsoleOutcome, ExecuteConsoleCommand, ObscriptCommand};

/// Toggles player invulnerability and prints the new god-mode state.
#[derive(Debug, ObscriptCommand)]
#[command(
    console,
    opcode = 313,
    name = "ToggleGodMode",
    alias = "TGM",
    description = "Toggle God mode",
    docs = "https://geckwiki.com/index.php?search=ToggleGodMode",
    audit = "openfnv-obscript/src/vm/command/commands/console/world.rs;openfnv-host/src/tests/console_actors/mod.rs"
)]
struct ToggleGodMode {}

impl ExecuteConsoleCommand for ToggleGodMode {
    fn execute(self, context: &mut CommandContext<'_>) -> CommandResult {
        toggle_outcome(
            context.host_mut().toggle_invulnerable(),
            "God mode enabled.",
            "God mode disabled.",
        )
    }
}

/// Toggles quest script processing and prints its new state.
#[derive(Debug, ObscriptCommand)]
#[command(
    console,
    opcode = 315,
    name = "ToggleScripts",
    alias = "TSCR",
    description = "Turn Script processing on/off",
    docs = "https://geckwiki.com/index.php?search=ToggleScripts",
    audit = "openfnv-obscript/src/vm/command/commands/console/world.rs;openfnv-host/src/tests/console_primitives.rs"
)]
struct ToggleScripts {}

impl ExecuteConsoleCommand for ToggleScripts {
    fn execute(self, context: &mut CommandContext<'_>) -> CommandResult {
        toggle_outcome(
            context.host_mut().toggle_scripts(),
            "Script processing enabled.",
            "Script processing disabled.",
        )
    }
}

/// Centers the player on exterior grid coordinates in a named worldspace.
#[derive(Debug, ObscriptCommand)]
#[command(
    console,
    opcode = 322,
    name = "CenterOnWorld",
    alias = "COW",
    description = "[COW worldname -10 5]",
    docs = "https://geckwiki.com/index.php?search=CenterOnWorld",
    audit = "openfnv-obscript/src/vm/command/commands/console/world.rs;openfnv-host/src/tests/console_world.rs"
)]
struct CenterOnWorld {
    /// Worldspace name or FormID.
    #[arg(string)]
    worldspace: String,

    /// Exterior grid X coordinate.
    #[arg(integer)]
    x: i32,

    /// Exterior grid Y coordinate.
    #[arg(integer)]
    y: i32,
}

impl ExecuteConsoleCommand for CenterOnWorld {
    fn execute(self, context: &mut CommandContext<'_>) -> CommandResult {
        let moved = context
            .host_mut()
            .center_on_world(&self.worldspace, self.x, self.y);

        Ok(travel_outcome(moved))
    }
}

/// Prints the inventory of the console target reference.
#[derive(Debug, ObscriptCommand)]
#[command(
    console,
    opcode = 411,
    name = "ShowInventory",
    owner,
    alias = "inv",
    description = "Shows reference inventory",
    docs = "https://geckwiki.com/index.php?search=ShowInventory",
    audit = "openfnv-obscript/src/vm/command/commands/console/world.rs;openfnv-host/src/tests/console_primitives.rs"
)]
struct ShowInventory {}

impl ExecuteConsoleCommand for ShowInventory {
    fn execute(self, context: &mut CommandContext<'_>) -> CommandResult {
        let owner = target_owner(context);
        let lines = context.host_mut().inventory_lines(owner);

        lines_outcome(lines)
    }
}

/// Deletes the selected or explicit console reference.
#[derive(Debug, ObscriptCommand)]
#[command(
    console,
    opcode = 417,
    name = "DeleteReference",
    owner,
    alias = "zap",
    description = "Deletes the specified object ref",
    docs = "https://geckwiki.com/index.php?search=DeleteReference",
    audit = "openfnv-obscript/src/vm/command/commands/console/world.rs;openfnv-host/src/tests/console_world.rs"
)]
struct DeleteReference {}

impl ExecuteConsoleCommand for DeleteReference {
    fn execute(self, context: &mut CommandContext<'_>) -> CommandResult {
        let owner = target_owner(context);

        if owner != PLAYER_REFERENCE {
            context.host_mut().delete_reference(owner);
        }

        Ok(ConsoleOutcome::done())
    }
}

/// Prints detailed current, computed and permanent actor-value layers.
#[derive(Debug, ObscriptCommand)]
#[command(
    console,
    opcode = 433,
    name = "GetActorValueInfo",
    owner,
    alias = "GetAVInfo",
    description = "Get detailed an actor value info. [player.getav luck]",
    docs = "https://geckwiki.com/index.php?search=GetActorValueInfo",
    audit = "openfnv-obscript/src/vm/command/commands/console/world.rs;openfnv-host/src/tests/console_actors/mod.rs"
)]
struct GetActorValueInfo {
    /// Actor value whose layers are printed.
    #[arg(actor_value)]
    value: ActorValue,
}

impl ExecuteConsoleCommand for GetActorValueInfo {
    fn execute(self, context: &mut CommandContext<'_>) -> CommandResult {
        let target = target_owner(context);

        Ok(context.host_mut().actor_value_info(target, self.value))
    }
}
