//! Console-only command definitions.

use openfnv_core::FormId;
use openfnv_data::ActorValue;
use openfnv_obscript::{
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
        ConsoleOutcome::done().with_close_console()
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
#[command(console, opcode = 256, name = "Show")]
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
#[command(console, opcode = 257, name = "ShowVars", owner)]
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
#[command(console, opcode = 269, name = "ToggleCollision")]
struct ToggleCollision {}

impl ExecuteConsoleCommand for ToggleCollision {
    fn execute(self, context: &mut CommandContext<'_>) -> CommandResult {
        context.host_mut().toggle_flying();

        Ok(ConsoleOutcome::done())
    }
}

/// Lists retail console and script commands matching an optional query.
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 278, name = "Help")]
struct Help {
    /// Optional search text.
    #[arg(string, optional, default = String::new())]
    query: String,

    /// Optional page argument retained by the retail table signature.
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
#[command(console, opcode = 281, name = "PickRefByID")]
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
#[command(console, opcode = 291, name = "CenterOnCell")]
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
#[command(console, opcode = 292, name = "SetGameSetting")]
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
#[command(console, opcode = 293, name = "SetINISetting")]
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
#[command(console, opcode = 294, name = "GetINISetting")]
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
#[command(console, opcode = 295, name = "CenterOnExterior")]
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

/// Toggles player invulnerability and prints the new god-mode state.
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 313, name = "ToggleGodMode")]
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
#[command(console, opcode = 315, name = "ToggleScripts")]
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
#[command(console, opcode = 322, name = "CenterOnWorld")]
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

/// Restores the live settings view from its saved or loaded baseline.
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 325, name = "RefreshINI")]
struct RefreshIni {}

impl ExecuteConsoleCommand for RefreshIni {
    fn execute(self, context: &mut CommandContext<'_>) -> CommandResult {
        Ok(context.host_mut().refresh_ini())
    }
}

/// Saves the session to an OpenFNV save file.
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 333, name = "SaveGame")]
struct SaveGame {
    /// Save name or requested file name.
    #[arg(string)]
    name: String,

    /// Optional numeric slot argument retained by the retail signature.
    #[arg(integer, optional, default = 0)]
    index: i32,
}

impl ExecuteConsoleCommand for SaveGame {
    fn execute(self, context: &mut CommandContext<'_>) -> CommandResult {
        let _ = self.index;

        Ok(context.host_mut().save_game(Some(&self.name)))
    }
}

/// Loads the session from an OpenFNV save file.
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 334, name = "LoadGame")]
struct LoadGame {
    /// Save name or requested file name.
    #[arg(string)]
    name: String,

    /// Optional numeric slot argument retained by the retail signature.
    #[arg(integer, optional, default = 0)]
    slot: i32,
}

impl ExecuteConsoleCommand for LoadGame {
    fn execute(self, context: &mut CommandContext<'_>) -> CommandResult {
        let _ = self.slot;

        Ok(context.host_mut().load_game(Some(&self.name)))
    }
}

/// Snapshots the live settings view without writing retail INI files.
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 365, name = "SaveIniFiles")]
struct SaveIniFiles {}

impl ExecuteConsoleCommand for SaveIniFiles {
    fn execute(self, context: &mut CommandContext<'_>) -> CommandResult {
        Ok(context.host_mut().save_ini())
    }
}

/// Prints the inventory of the console target reference.
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 411, name = "ShowInventory", owner)]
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
#[command(console, opcode = 417, name = "DeleteReference", owner)]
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
#[command(console, opcode = 433, name = "GetActorValueInfo", owner)]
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

/// Toggles collision geometry debug drawing; declared until the renderer owns it.
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 263, name = "ToggleCollisionGeometry", unimplemented)]
struct ToggleCollisionGeometry {}
