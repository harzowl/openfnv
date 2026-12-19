//! Non-runnable `ui` declarations (part 6).

use crate::ObscriptCommand;

/// Blocked 'EnableLoadingMenu' declaration for the ui subsystem. Enable or disables the loading menu
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x270, name = "EnableLoadingMenu", description = "Enable or disables the loading menu", docs = "https://geckwiki.com/index.php/EnableLoadingMenu", unimplemented, blocked = ui, parameters = [(1, 0, "Integer")])]
struct EnableLoadingMenu {}

/// Blocked 'IsLoadingMenuEnabled' declaration for the ui subsystem. Checks if the loading menu is open
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x271, name = "IsLoadingMenuEnabled", alias = "LoadMenuCheck", description = "Checks if the loading menu is open", docs = "https://geckwiki.com/index.php/IsLoadingMenuEnabled", unimplemented, blocked = ui)]
struct IsLoadingMenuEnabled {}

/// Blocked 'AlwaysShowActorSubtitles' declaration for the ui subsystem. Set actor to always show subtitles
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x277, name = "AlwaysShowActorSubtitles", description = "Set actor to always show subtitles", docs = "https://geckwiki.com/index.php/AlwaysShowActorSubtitles", unimplemented, blocked = ui, parameters = [(1, 0, "Integer")])]
struct AlwaysShowActorSubtitles {}

/// Blocked 'ShowSleepWaitMenu' declaration for the ui subsystem. Show sleep wait menu
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x279, name = "ShowSleepWaitMenu", description = "Show sleep wait menu", docs = "https://geckwiki.com/index.php/ShowSleepWaitMenu", unimplemented, blocked = ui, parameters = [(1, 0, "Integer"), (1, 1, "Integer")])]
struct ShowSleepWaitMenu {}

/// Blocked 'SystemSave' declaration for the ui subsystem. Init a System Save
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x27b, name = "SystemSave", description = "Init a System Save", docs = "https://geckwiki.com/index.php/SystemSave", unimplemented, blocked = ui)]
struct SystemSave {}
