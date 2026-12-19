//! Non-runnable `ui` declarations (part 3).

use crate::ObscriptCommand;

/// Blocked 'EnableFastTravel' declaration for the ui subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x111, name = "EnableFastTravel", alias = "EnableFast", docs = "https://geckwiki.com/index.php/EnableFastTravel", unimplemented, blocked = ui, parameters = [(1, 0, "Integer"), (1, 1, "Integer"), (1, 1, "Integer")])]
struct EnableFastTravel {}

/// Blocked 'SetCellFullName' declaration for the ui subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x11b, name = "SetCellFullName", docs = "https://geckwiki.com/index.php/SetCellFullName", unimplemented, blocked = ui, parameters = [(9, 0, "Cell"), (49, 0, "Message")])]
struct SetCellFullName {}

/// Blocked 'WhichServiceMenu' declaration for the ui subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x143, name = "WhichServiceMenu", docs = "https://geckwiki.com/index.php/WhichServiceMenu", unimplemented, blocked = ui)]
struct WhichServiceMenu {}

/// Blocked 'ShowViewerStrings' declaration for the ui subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x157, name = "ShowViewerStrings", alias = "svs", docs = "https://geckwiki.com/index.php/ShowViewerStrings", owner, unimplemented, blocked = ui)]
struct ShowViewerStrings {}

/// Blocked 'Autosave' declaration for the ui subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x15e, name = "Autosave", docs = "https://geckwiki.com/index.php/Autosave", unimplemented, blocked = ui)]
struct Autosave {}

/// Blocked 'ShowDialogSubtitles' declaration for the ui subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x164, name = "ShowDialogSubtitles", docs = "https://geckwiki.com/index.php/ShowDialogSubtitles", unimplemented, blocked = ui, parameters = [(1, 1, "Integer")])]
struct ShowDialogSubtitles {}

/// Blocked 'IsPlayerMovingIntoNewSpace' declaration for the ui subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x166, name = "IsPlayerMovingIntoNewSpace", docs = "https://geckwiki.com/index.php/IsPlayerMovingIntoNewSpace", unimplemented, blocked = ui)]
struct IsPlayerMovingIntoNewSpace {}

/// Blocked 'ShowBarterMenu' declaration for the ui subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x173, name = "ShowBarterMenu", alias = "sbm", docs = "https://geckwiki.com/index.php/ShowBarterMenu", owner, unimplemented, blocked = ui, parameters = [(1, 1, "Integer")])]
struct ShowBarterMenu {}

/// Blocked 'ShowHackingMiniGame' declaration for the ui subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x178, name = "ShowHackingMiniGame", alias = "shmg", docs = "https://geckwiki.com/index.php/ShowHackingMiniGame", unimplemented, blocked = ui)]
struct ShowHackingMiniGame {}

/// Blocked 'ShowSurgeryMenu' declaration for the ui subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x179, name = "ShowSurgeryMenu", alias = "ssmg", docs = "https://geckwiki.com/index.php/ShowSurgeryMenu", unimplemented, blocked = ui)]
struct ShowSurgeryMenu {}

/// Blocked 'ShowRepairMenu' declaration for the ui subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x17a, name = "ShowRepairMenu", alias = "srm", docs = "https://geckwiki.com/index.php/ShowRepairMenu", unimplemented, blocked = ui)]
struct ShowRepairMenu {}

/// Blocked 'TriggerHUDShudder' declaration for the ui subsystem. Trigger shudder effect on HUD. Params=Intensity/Duration.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x183, name = "TriggerHUDShudder", alias = "hudsh", description = "Trigger shudder effect on HUD.  Params=Intensity/Duration.", docs = "https://geckwiki.com/index.php/TriggerHUDShudder", unimplemented, blocked = ui, parameters = [(2, 1, "Float"), (2, 1, "Float"), (2, 1, "Float"), (2, 1, "Float")])]
struct TriggerHUDShudder {}

/// Blocked 'ShowComputersInterface' declaration for the ui subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x185, name = "ShowComputersInterface", alias = "sci", docs = "https://geckwiki.com/index.php/ShowComputersInterface", unimplemented, blocked = ui)]
struct ShowComputersInterface {}

/// Blocked 'IsPC1stPerson' declaration for the ui subsystem. Is the player playing in 1st person mode?
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x188, name = "IsPC1stPerson", alias = "pc1st", description = "Is the player playing in 1st person mode?", docs = "https://geckwiki.com/index.php/IsPC1stPerson", unimplemented, blocked = ui)]
struct IsPC1stPerson {}

/// Blocked 'ShowChargenMenu' declaration for the ui subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x197, name = "ShowChargenMenu", alias = "scgm", docs = "https://geckwiki.com/index.php/ShowChargenMenu", unimplemented, blocked = ui)]
struct ShowChargenMenu {}

/// Blocked 'ShowChargenMenuParams' declaration for the ui subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x1b2, name = "ShowChargenMenuParams", alias = "scgmp", docs = "https://geckwiki.com/index.php/ShowChargenMenuParams", unimplemented, blocked = ui, parameters = [(1, 0, "Integer"), (1, 0, "Integer"), (1, 0, "Integer")])]
struct ShowChargenMenuParams {}
