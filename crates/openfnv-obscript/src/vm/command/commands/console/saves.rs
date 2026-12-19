//! Console settings snapshot and save/load commands.

use super::{CommandContext, CommandResult};
use crate::{ExecuteConsoleCommand, ObscriptCommand};

/// Restores the live settings view from its saved or loaded baseline.
#[derive(Debug, ObscriptCommand)]
#[command(
    console,
    opcode = 325,
    name = "RefreshINI",
    alias = "REFINI",
    description = "Refresh INI settings from file.",
    docs = "https://geckwiki.com/index.php?search=RefreshINI",
    audit = "openfnv-obscript/src/vm/command/commands/console/saves.rs;openfnv-host/src/tests/console_commands.rs"
)]
struct RefreshIni {}

impl ExecuteConsoleCommand for RefreshIni {
    fn execute(self, context: &mut CommandContext<'_>) -> CommandResult {
        Ok(context.host_mut().refresh_ini())
    }
}

/// Saves the session to an OpenFNV save file.
#[derive(Debug, ObscriptCommand)]
#[command(
    console,
    opcode = 333,
    name = "SaveGame",
    alias = "save",
    description = "SaveGame <filename>",
    docs = "https://geckwiki.com/index.php?search=SaveGame",
    audit = "openfnv-obscript/src/vm/command/commands/console/saves.rs;openfnv-host/src/tests/console_commands.rs"
)]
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
#[command(
    console,
    opcode = 334,
    name = "LoadGame",
    alias = "load",
    description = "LoadGame <filename>",
    docs = "https://geckwiki.com/index.php?search=LoadGame",
    audit = "openfnv-obscript/src/vm/command/commands/console/saves.rs;openfnv-host/src/tests/console_commands.rs"
)]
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
#[command(
    console,
    opcode = 365,
    name = "SaveIniFiles",
    alias = "saveini",
    description = "Writes all the .ini files.",
    docs = "https://geckwiki.com/index.php?search=SaveIniFiles",
    audit = "openfnv-obscript/src/vm/command/commands/console/saves.rs;openfnv-host/src/tests/console_commands.rs"
)]
struct SaveIniFiles {}

impl ExecuteConsoleCommand for SaveIniFiles {
    fn execute(self, context: &mut CommandContext<'_>) -> CommandResult {
        Ok(context.host_mut().save_ini())
    }
}
