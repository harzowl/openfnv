//! Non-runnable `ui` declarations (part 2).

use crate::ObscriptCommand;

/// Blocked 'CloseAllMenus' declaration for the ui subsystem. Closes all open menus
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 434, name = "CloseAllMenus", alias = "cam", description = "Closes all open menus", docs = "https://geckwiki.com/index.php?search=CloseAllMenus", unimplemented, blocked = ui)]
struct CloseAllMenus {}

/// Blocked 'CopySaves' declaration for the ui subsystem. Copy save games from the host machine or a memory stick (ms).
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 443, name = "CopySaves", alias = "CopySaves", description = "Copy save games from the host machine or a memory stick (ms).", docs = "https://geckwiki.com/index.php?search=CopySaves", unimplemented, blocked = ui, parameters = [(0, 1, "String")])]
struct CopySaves {}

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
