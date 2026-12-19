//! Blocked or non-runnable `ui` script declarations.

use crate::ObscriptCommand;

/// Blocked 'GetButtonPressed' declaration for the ui subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x01f, name = "GetButtonPressed", docs = "https://geckwiki.com/index.php/GetButtonPressed", unimplemented, blocked = ui)]
struct GetButtonPressed {}

/// Blocked 'MenuMode' declaration for the ui subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x024, name = "MenuMode", docs = "https://geckwiki.com/index.php/MenuMode", unimplemented, blocked = ui, parameters = [(1, 1, "Integer")])]
struct MenuMode {}

/// Blocked 'ShowMap' declaration for the ui subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x055, name = "ShowMap", docs = "https://geckwiki.com/index.php/ShowMap", unimplemented, blocked = ui, parameters = [(24, 0, "Map Marker"), (1, 1, "Integer")])]
struct ShowMap {}

/// Blocked 'EnablePlayerControls' declaration for the ui subsystem. 7 optional (0/1) values. movement|pipboy|fighting|pov|looking|rollover|sneaking ex: 1 0 0 1 0 0 0
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x060, name = "EnablePlayerControls", description = "7 optional (0/1) values. movement|pipboy|fighting|pov|looking|rollover|sneaking ex: 1 0 0 1 0 0 0", docs = "https://geckwiki.com/index.php/EnablePlayerControls", unimplemented, blocked = ui, parameters = [(1, 1, "Integer"), (1, 1, "Integer"), (1, 1, "Integer"), (1, 1, "Integer"), (1, 1, "Integer"), (1, 1, "Integer"), (1, 1, "Integer")])]
struct EnablePlayerControls {}

/// Blocked 'DisablePlayerControls' declaration for the ui subsystem. 7 optional (0/1) values. movement|pipboy|fighting|pov|looking|rollover|sneaking ex: 1 0 0 1 0 0 0
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x061, name = "DisablePlayerControls", description = "7 optional (0/1) values. movement|pipboy|fighting|pov|looking|rollover|sneaking ex: 1 0 0 1 0 0 0", docs = "https://geckwiki.com/index.php/DisablePlayerControls", unimplemented, blocked = ui, parameters = [(1, 1, "Integer"), (1, 1, "Integer"), (1, 1, "Integer"), (1, 1, "Integer"), (1, 1, "Integer"), (1, 1, "Integer"), (1, 1, "Integer")])]
struct DisablePlayerControls {}

/// Blocked 'GetPlayerControlsDisabled' declaration for the ui subsystem. 7 optional (0/1) values. movement|pipboy|fighting|pov|looking|rollover|sneaking ex: 1 0 0 1 0 0 0
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x062, name = "GetPlayerControlsDisabled", description = "7 optional (0/1) values. movement|pipboy|fighting|pov|looking|rollover|sneaking ex: 1 0 0 1 0 0 0", docs = "https://geckwiki.com/index.php/GetPlayerControlsDisabled", unimplemented, blocked = ui, parameters = [(1, 1, "Integer"), (1, 1, "Integer"), (1, 1, "Integer"), (1, 1, "Integer"), (1, 1, "Integer"), (1, 1, "Integer"), (1, 1, "Integer")])]
struct GetPlayerControlsDisabled {}

/// Blocked 'WakeUpPC' declaration for the ui subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x0ae, name = "WakeUpPC", docs = "https://geckwiki.com/index.php/WakeUpPC", unimplemented, blocked = ui, parameters = [(1, 1, "Integer")])]
struct WakeUpPC {}

/// Blocked 'IsPCSleeping' declaration for the ui subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x0af, name = "IsPCSleeping", docs = "https://geckwiki.com/index.php/IsPCSleeping", unimplemented, blocked = ui)]
struct IsPCSleeping {}

/// Blocked 'GetPCSleepHours' declaration for the ui subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x0bc, name = "GetPCSleepHours", docs = "https://geckwiki.com/index.php/GetPCSleepHours", unimplemented, blocked = ui)]
struct GetPCSleepHours {}

/// Blocked 'SetPCSleepHours' declaration for the ui subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x0bd, name = "SetPCSleepHours", docs = "https://geckwiki.com/index.php/SetPCSleepHours", unimplemented, blocked = ui, parameters = [(1, 0, "Integer")])]
struct SetPCSleepHours {}

/// Blocked 'ShowClassMenu' declaration for the ui subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x0d9, name = "ShowClassMenu", docs = "https://geckwiki.com/index.php/ShowClassMenu", unimplemented, blocked = ui)]
struct ShowClassMenu {}

/// Blocked 'ShowRaceMenu' declaration for the ui subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x0da, name = "ShowRaceMenu", docs = "https://geckwiki.com/index.php/ShowRaceMenu", unimplemented, blocked = ui)]
struct ShowRaceMenu {}

/// Blocked 'ShowNameMenu' declaration for the ui subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x0dc, name = "ShowNameMenu", docs = "https://geckwiki.com/index.php/ShowNameMenu", unimplemented, blocked = ui)]
struct ShowNameMenu {}

/// Blocked 'ShowSpellMaking' declaration for the ui subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x0ea, name = "ShowSpellMaking", docs = "https://geckwiki.com/index.php/ShowSpellMaking", unimplemented, blocked = ui)]
struct ShowSpellMaking {}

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

/// Blocked 'ExitGame' declaration for the ui subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x1b5, name = "ExitGame", alias = "exit", docs = "https://geckwiki.com/index.php/ExitGame", unimplemented, blocked = ui)]
struct ExitGame {}

/// Blocked 'ShowWarning' declaration for the ui subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x1b9, name = "ShowWarning", docs = "https://geckwiki.com/index.php/ShowWarning", unimplemented, blocked = ui, parameters = [(0, 0, "String")])]
struct ShowWarning {}

/// Blocked 'OpenTeammateContainer' declaration for the ui subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x1c8, name = "OpenTeammateContainer", docs = "https://geckwiki.com/index.php/OpenTeammateContainer", owner, unimplemented, blocked = ui, parameters = [(1, 1, "Integer")])]
struct OpenTeammateContainer {}

/// Blocked 'ShowLockpickMenu' declaration for the ui subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x1d3, name = "ShowLockpickMenu", alias = "slpm", docs = "https://geckwiki.com/index.php/ShowLockpickMenu", unimplemented, blocked = ui, parameters = [(1, 1, "Integer")])]
struct ShowLockpickMenu {}

/// Blocked 'ShowTutorialMenu' declaration for the ui subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x1e3, name = "ShowTutorialMenu", docs = "https://geckwiki.com/index.php/ShowTutorialMenu", unimplemented, blocked = ui, parameters = [(49, 1, "Message")])]
struct ShowTutorialMenu {}

/// Blocked 'ShowSPECIALBookMenu' declaration for the ui subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x1e8, name = "ShowSPECIALBookMenu", alias = "ssbm", docs = "https://geckwiki.com/index.php/ShowSPECIALBookMenu", unimplemented, blocked = ui)]
struct ShowSPECIALBookMenu {}

/// Blocked 'GetMapMarkerVisible' declaration for the ui subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x1ec, name = "GetMapMarkerVisible", docs = "https://geckwiki.com/index.php/GetMapMarkerVisible", owner, unimplemented, blocked = ui)]
struct GetMapMarkerVisible {}

/// Blocked 'ShowSPECIALBookMenuParams' declaration for the ui subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x1ee, name = "ShowSPECIALBookMenuParams", alias = "ssbmp", docs = "https://geckwiki.com/index.php/ShowSPECIALBookMenuParams", unimplemented, blocked = ui, parameters = [(1, 0, "Integer")])]
struct ShowSPECIALBookMenuParams {}

/// Blocked 'ShowBarberMenu' declaration for the ui subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x1f1, name = "ShowBarberMenu", docs = "https://geckwiki.com/index.php/ShowBarberMenu", unimplemented, blocked = ui)]
struct ShowBarberMenu {}

/// Blocked 'ShowPlasticSurgeonMenu' declaration for the ui subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x1f2, name = "ShowPlasticSurgeonMenu", docs = "https://geckwiki.com/index.php/ShowPlasticSurgeonMenu", unimplemented, blocked = ui)]
struct ShowPlasticSurgeonMenu {}

/// Blocked 'ShowAllMapMarkers' declaration for the ui subsystem. Shows/hides map markers (1 shows, 0 hides)(1 travel(default), 0 no travel)(1 all, 0 all but hidden(default)).
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x1f8, name = "ShowAllMapMarkers", alias = "tmm", description = "Shows/hides map markers (1 shows, 0 hides)(1 travel(default), 0 no travel)(1 all, 0 all but hidden(default)).", docs = "https://geckwiki.com/index.php/ShowAllMapMarkers", unimplemented, blocked = ui, parameters = [(1, 0, "Integer"), (1, 1, "Integer"), (1, 1, "Integer")])]
struct ShowAllMapMarkers {}

/// Blocked 'ShowChargenMenuModValues' declaration for the ui subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x1f9, name = "ShowChargenMenuModValues", alias = "scgmod", docs = "https://geckwiki.com/index.php/ShowChargenMenuModValues", unimplemented, blocked = ui, parameters = [(1, 0, "Integer"), (1, 0, "Integer"), (1, 0, "Integer")])]
struct ShowChargenMenuModValues {}

/// Blocked 'SetLocationSpecificLoadScreensOnly' declaration for the ui subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x200, name = "SetLocationSpecificLoadScreensOnly", docs = "https://geckwiki.com/index.php/SetLocationSpecificLoadScreensOnly", unimplemented, blocked = ui, parameters = [(1, 0, "Integer")])]
struct SetLocationSpecificLoadScreensOnly {}

/// Blocked 'ResetPipboyManager' declaration for the ui subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x201, name = "ResetPipboyManager", docs = "https://geckwiki.com/index.php/ResetPipboyManager", unimplemented, blocked = ui)]
struct ResetPipboyManager {}

/// Blocked 'ForceSave' declaration for the ui subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x217, name = "ForceSave", docs = "https://geckwiki.com/index.php/ForceSave", unimplemented, blocked = ui)]
struct ForceSave {}

/// Blocked 'ForceTerminalBack' declaration for the ui subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x223, name = "ForceTerminalBack", docs = "https://geckwiki.com/index.php/ForceTerminalBack", unimplemented, blocked = ui)]
struct ForceTerminalBack {}

/// Blocked 'ShowLoveTesterMenu' declaration for the ui subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x244, name = "ShowLoveTesterMenu", alias = "sltm", docs = "https://geckwiki.com/index.php/ShowLoveTesterMenu", unimplemented, blocked = ui)]
struct ShowLoveTesterMenu {}

/// Blocked 'ShowLoveTesterMenuParams' declaration for the ui subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x245, name = "ShowLoveTesterMenuParams", alias = "sltmp", docs = "https://geckwiki.com/index.php/ShowLoveTesterMenuParams", unimplemented, blocked = ui, parameters = [(1, 0, "Integer")])]
struct ShowLoveTesterMenuParams {}

/// Blocked 'ShowTraitSelectMenu' declaration for the ui subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x247, name = "ShowTraitSelectMenu", alias = "stsm", docs = "https://geckwiki.com/index.php/ShowTraitSelectMenu", unimplemented, blocked = ui)]
struct ShowTraitSelectMenu {}

/// Blocked 'ShowRecipeMenu' declaration for the ui subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x250, name = "ShowRecipeMenu", alias = "craft", docs = "https://geckwiki.com/index.php/ShowRecipeMenu", owner, unimplemented, blocked = ui, parameters = [(61, 1, "Form")])]
struct ShowRecipeMenu {}

/// Blocked 'ShowSlotMachineMenu' declaration for the ui subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x251, name = "ShowSlotMachineMenu", alias = "sslm", docs = "https://geckwiki.com/index.php/ShowSlotMachineMenu", unimplemented, blocked = ui)]
struct ShowSlotMachineMenu {}

/// Blocked 'ShowSlotMachineMenuParams' declaration for the ui subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x252, name = "ShowSlotMachineMenuParams", alias = "sslmp", docs = "https://geckwiki.com/index.php/ShowSlotMachineMenuParams", unimplemented, blocked = ui, parameters = [(63, 0, "Casino"), (1, 0, "Min Bet"), (1, 0, "Max Bet"), (1, 0, "Max Winnings")])]
struct ShowSlotMachineMenuParams {}

/// Blocked 'ShowBlackJackMenu' declaration for the ui subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x253, name = "ShowBlackJackMenu", alias = "sbjm", docs = "https://geckwiki.com/index.php/ShowBlackJackMenu", unimplemented, blocked = ui)]
struct ShowBlackJackMenu {}

/// Blocked 'ShowBlackJackMenuParams' declaration for the ui subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x254, name = "ShowBlackJackMenuParams", alias = "sbjmp", docs = "https://geckwiki.com/index.php/ShowBlackJackMenuParams", unimplemented, blocked = ui, parameters = [(63, 0, "Casino"), (1, 0, "Min Bet"), (1, 0, "Max Bet"), (1, 0, "Max Winnings")])]
struct ShowBlackJackMenuParams {}

/// Blocked 'ShowRouletteMenu' declaration for the ui subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x255, name = "ShowRouletteMenu", alias = "srm", docs = "https://geckwiki.com/index.php/ShowRouletteMenu", unimplemented, blocked = ui)]
struct ShowRouletteMenu {}

/// Blocked 'ShowRouletteMenuParams' declaration for the ui subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x256, name = "ShowRouletteMenuParams", alias = "srmp", docs = "https://geckwiki.com/index.php/ShowRouletteMenuParams", unimplemented, blocked = ui, parameters = [(63, 0, "Casino"), (1, 0, "Min Bet"), (1, 0, "Max Bet"), (1, 0, "Max Winnings")])]
struct ShowRouletteMenuParams {}

/// Blocked 'ShowCaravanMenu' declaration for the ui subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x25a, name = "ShowCaravanMenu", alias = "crvn", docs = "https://geckwiki.com/index.php/ShowCaravanMenu", owner, unimplemented, blocked = ui, parameters = [(68, 0, "Caravan Deck"), (1, 0, "AI TYPE"), (2, 0, "BET PERCENTAGE")])]
struct ShowCaravanMenu {}

/// Blocked 'AddCardToPlayer' declaration for the ui subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x25b, name = "AddCardToPlayer", alias = "addcard", docs = "https://geckwiki.com/index.php/AddCardToPlayer", owner, unimplemented, blocked = ui)]
struct AddCardToPlayer {}

/// Blocked 'GetCasinoWinningsLevel' declaration for the ui subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x25c, name = "GetCasinoWinningsLevel", docs = "https://geckwiki.com/index.php/GetCasinoWinningsLevel", unimplemented, blocked = ui, parameters = [(63, 0, "Casino")])]
struct GetCasinoWinningsLevel {}

/// Blocked 'SetCasinoWinningsLevel' declaration for the ui subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x25d, name = "SetCasinoWinningsLevel", docs = "https://geckwiki.com/index.php/SetCasinoWinningsLevel", unimplemented, blocked = ui, parameters = [(63, 0, "Casino"), (1, 0, "Winning Level")])]
struct SetCasinoWinningsLevel {}

/// Blocked 'SetCasinoCheatLevel' declaration for the ui subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x261, name = "SetCasinoCheatLevel", alias = "casinocheat", docs = "https://geckwiki.com/index.php/SetCasinoCheatLevel", unimplemented, blocked = ui, parameters = [(1, 0, "Integer")])]
struct SetCasinoCheatLevel {}

/// Blocked 'ShowTraitMenu' declaration for the ui subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x268, name = "ShowTraitMenu", alias = "traitmenu", docs = "https://geckwiki.com/index.php/ShowTraitMenu", unimplemented, blocked = ui)]
struct ShowTraitMenu {}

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
