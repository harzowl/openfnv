//! Console-only command definitions.

use openfnv_core::FormId;

use crate::{
    ConsoleCommandContext, ConsoleOutcome, ExecuteConsoleCommand, ObscriptCommand, ScriptError,
};

/// Player reference form used when no console selection exists.
const PLAYER_REFERENCE: FormId = FormId::from_raw(0x0000_0014);

/// Host context passed to one console-only command implementation.
type CommandContext<'a> = ConsoleCommandContext<'a>;

/// Result returned by one console-only command implementation.
type CommandResult = Result<ConsoleOutcome, ScriptError>;

/// Converts one travel result into the console close outcome.
fn travel_outcome(moved: bool) -> ConsoleOutcome {
    if moved {
        ConsoleOutcome {
            close_console: true,
            ..ConsoleOutcome::done()
        }
    } else {
        ConsoleOutcome::done()
    }
}

/// Returns the selected reference or the player fallback.
fn target_owner(context: &ConsoleCommandContext<'_>) -> FormId {
    context.owner().unwrap_or(PLAYER_REFERENCE)
}

/// Wraps output lines in a successful console outcome.
fn lines_outcome(lines: Vec<String>) -> CommandResult {
    Ok(ConsoleOutcome::ok(lines))
}

/// Converts one optional toggle result into an outcome sentence.
fn toggle_outcome(enabled: Option<bool>, enabled_line: &str, disabled_line: &str) -> CommandResult {
    let Some(enabled) = enabled else {
        return Ok(ConsoleOutcome::done());
    };
    let line = if enabled { enabled_line } else { disabled_line };

    Ok(ConsoleOutcome::ok(vec![line.to_string()]))
}

/// Prints one numeric script-style value with four decimal places.
#[derive(Debug, ObscriptCommand)]
#[command(
    console,
    opcode = 256,
    name = "Show",
    alias = "TST",
    description = "Show global scripts and variables.",
    docs = "https://geckwiki.com/index.php?search=Show",
    audit = "openfnv-obscript/src/vm/command/commands/console.rs;openfnv-host/src/tests/console/primitives.rs"
)]
struct Show {
    /// Numeric value printed by the command.
    #[arg(number)]
    value: f64,
}

impl ExecuteConsoleCommand for Show {
    fn execute(self, _context: &mut CommandContext<'_>) -> CommandResult {
        let rounded = f64::from(self.value as f32);

        Ok(ConsoleOutcome::ok(vec![format!("Value = {rounded:.4}")]))
    }
}

/// Prints reference and item script locals, or the global-variable listing.
#[derive(Debug, ObscriptCommand)]
#[command(
    console,
    opcode = 257,
    name = "ShowVars",
    owner,
    alias = "SV",
    description = "Show variables on object. [player->sv]",
    docs = "https://geckwiki.com/index.php?search=ShowVars",
    audit = "openfnv-obscript/src/vm/command/commands/console.rs;openfnv-host/src/tests/console/primitives.rs"
)]
struct ShowVars {}

impl ExecuteConsoleCommand for ShowVars {
    fn execute(self, context: &mut CommandContext<'_>) -> CommandResult {
        let owner = target_owner(context);
        let lines = context.host_mut().show_vars(owner);

        lines_outcome(lines)
    }
}

/// Toggles free-flight collision.
#[derive(Debug, ObscriptCommand)]
#[command(
    console,
    opcode = 269,
    name = "ToggleCollision",
    alias = "TCL",
    description = "Toggle collision (no clipping).",
    docs = "https://geckwiki.com/index.php?search=ToggleCollision",
    audit = "openfnv-obscript/src/vm/command/commands/console.rs;openfnv-host/src/tests/console/commands.rs"
)]
struct ToggleCollision {}

impl ExecuteConsoleCommand for ToggleCollision {
    fn execute(self, context: &mut CommandContext<'_>) -> CommandResult {
        context.host_mut().toggle_flying();

        Ok(ConsoleOutcome::done())
    }
}

/// Lists retail console and script commands matching an optional query.
#[derive(Debug, ObscriptCommand)]
#[command(
    console,
    opcode = 278,
    name = "Help",
    description = "Show this help.",
    docs = "https://geckwiki.com/index.php?search=Help",
    audit = "openfnv-obscript/src/vm/command/commands/console.rs;openfnv-host/src/tests/console/commands.rs"
)]
struct Help {
    /// Optional search text.
    #[arg(string, optional, default = String::new())]
    query: String,

    /// Optional page argument retained by the retail signature.
    #[arg(integer, optional, default = 0)]
    page: i32,
}

impl ExecuteConsoleCommand for Help {
    fn execute(self, context: &mut CommandContext<'_>) -> CommandResult {
        let _ = self.page;
        let lines = context.host_mut().help_lines(&self.query);

        lines_outcome(lines)
    }
}

/// Selects a reference by FormID or name for the console target.
#[derive(Debug, ObscriptCommand)]
#[command(
    console,
    opcode = 281,
    name = "PickRefByID",
    alias = "PRID",
    description = "Select a reference by id for the console.",
    docs = "https://geckwiki.com/index.php?search=PickRefByID",
    audit = "openfnv-obscript/src/vm/command/commands/console.rs;openfnv-host/src/tests/console/world.rs"
)]
struct PickRefById {
    /// Reference form resolved from the console token.
    #[arg(reference)]
    reference: FormId,
}

impl ExecuteConsoleCommand for PickRefById {
    fn execute(self, context: &mut CommandContext<'_>) -> CommandResult {
        context
            .host_mut()
            .set_selected_reference(Some(self.reference));

        Ok(ConsoleOutcome::done())
    }
}

/// Centers the player on a named cell or worldspace.
#[derive(Debug, ObscriptCommand)]
#[command(
    console,
    opcode = 291,
    name = "CenterOnCell",
    alias = "COC",
    description = "Teleport to the named cell.",
    docs = "https://geckwiki.com/index.php?search=CenterOnCell",
    audit = "openfnv-obscript/src/vm/command/commands/console.rs;openfnv-host/src/tests/console/world.rs"
)]
struct CenterOnCell {
    /// Cell or worldspace name.
    #[arg(string)]
    cell: String,
}

impl ExecuteConsoleCommand for CenterOnCell {
    fn execute(self, context: &mut CommandContext<'_>) -> CommandResult {
        Ok(travel_outcome(
            context.host_mut().center_on_cell(&self.cell),
        ))
    }
}

/// Assigns one loaded game setting from console text.
#[derive(Debug, ObscriptCommand)]
#[command(
    console,
    opcode = 292,
    name = "SetGameSetting",
    alias = "SetGS",
    description = "Set a game setting value.",
    docs = "https://geckwiki.com/index.php?search=SetGameSetting",
    audit = "openfnv-obscript/src/vm/command/commands/console.rs;openfnv-host/src/tests/console/commands.rs"
)]
struct SetGameSetting {
    /// Game-setting editor ID.
    #[arg(string)]
    name: String,

    /// Replacement text parsed by the game-setting type.
    #[arg(string)]
    value: String,
}

impl ExecuteConsoleCommand for SetGameSetting {
    fn execute(self, context: &mut CommandContext<'_>) -> CommandResult {
        Ok(context.host_mut().set_game_setting(&self.name, &self.value))
    }
}

/// Assigns one original INI setting name on the live settings view.
#[derive(Debug, ObscriptCommand)]
#[command(
    console,
    opcode = 293,
    name = "SetINISetting",
    alias = "SetINI",
    description = "\"setting:category\" value",
    docs = "https://geckwiki.com/index.php?search=SetINISetting",
    audit = "openfnv-obscript/src/vm/command/commands/console.rs;openfnv-host/src/tests/console/commands.rs"
)]
struct SetIniSetting {
    /// Original INI setting name.
    #[arg(string)]
    name: String,

    /// Replacement text parsed by the settings schema.
    #[arg(string)]
    value: String,
}

impl ExecuteConsoleCommand for SetIniSetting {
    fn execute(self, context: &mut CommandContext<'_>) -> CommandResult {
        Ok(context.host_mut().set_ini_setting(&self.name, &self.value))
    }
}

/// Prints one original INI setting value.
#[derive(Debug, ObscriptCommand)]
#[command(
    console,
    opcode = 294,
    name = "GetINISetting",
    alias = "GetINI",
    description = "\"setting:category\"",
    docs = "https://geckwiki.com/index.php?search=GetINISetting",
    audit = "openfnv-obscript/src/vm/command/commands/console.rs;openfnv-host/src/tests/console/commands.rs"
)]
struct GetIniSetting {
    /// Original INI setting name.
    #[arg(string)]
    name: String,
}

impl ExecuteConsoleCommand for GetIniSetting {
    fn execute(self, context: &mut CommandContext<'_>) -> CommandResult {
        Ok(context.host_mut().get_ini_setting(&self.name))
    }
}

/// Centers the player on exterior grid coordinates.
#[derive(Debug, ObscriptCommand)]
#[command(
    console,
    opcode = 295,
    name = "CenterOnExterior",
    alias = "COE",
    description = "Teleport to exterior cell coordinates.",
    docs = "https://geckwiki.com/index.php?search=CenterOnExterior",
    audit = "openfnv-obscript/src/vm/command/commands/console.rs;openfnv-host/src/tests/console/world.rs"
)]
struct CenterOnExterior {
    /// Exterior grid X coordinate.
    #[arg(integer)]
    x: i32,

    /// Exterior grid Y coordinate.
    #[arg(integer)]
    y: i32,
}

impl ExecuteConsoleCommand for CenterOnExterior {
    fn execute(self, context: &mut CommandContext<'_>) -> CommandResult {
        let moved = context.host_mut().center_on_exterior(self.x, self.y);

        Ok(travel_outcome(moved))
    }
}

mod saves;
mod world;
