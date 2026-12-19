//! Blocked or non-runnable `ui` console declarations.

use crate::ObscriptCommand;

/// Blocked 'ToggleSafeZone' declaration for the ui subsystem. Display the television 85%% safe zone.
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 261, name = "ToggleSafeZone", alias = "TSZ", description = "Display the television 85%% safe zone.", docs = "https://geckwiki.com/index.php?search=ToggleSafeZone", unimplemented, blocked = ui)]
struct ToggleSafeZone {}

/// Blocked 'ToggleMenus' declaration for the ui subsystem. Hide all the menus. Used for taking screen shots.
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 271, name = "ToggleMenus", alias = "TM", description = "Hide all the menus. Used for taking screen shots.", docs = "https://geckwiki.com/index.php?search=ToggleMenus", unimplemented, blocked = ui)]
struct ToggleMenus {}

/// Blocked 'Show1stPerson' declaration for the ui subsystem. Show the 1st person Model from the 3rd person camera. If in 3rd person mode it will show both.
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 277, name = "Show1stPerson", alias = "S1ST", description = "Show the 1st person Model from the 3rd person camera. If in 3rd person mode it will show both.", docs = "https://geckwiki.com/index.php?search=Show1stPerson", unimplemented, blocked = ui)]
struct Show1stPerson {}

/// Blocked 'SetTerminalMenuPos' declaration for the ui subsystem. Set terminal menu position.
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 285, name = "SetTerminalMenuPos", alias = "STMP", description = "Set terminal menu position.", docs = "https://geckwiki.com/index.php?search=SetTerminalMenuPos", unimplemented, blocked = ui, parameters = [(2, 1, "Float"), (2, 1, "Float"), (2, 1, "Float"), (2, 1, "Float")])]
struct SetTerminalMenuPos {}

/// Blocked 'MovePipboyKnob' declaration for the ui subsystem. move pipboy knob
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 286, name = "MovePipboyKnob", alias = "MPK", description = "move pipboy knob", docs = "https://geckwiki.com/index.php?search=MovePipboyKnob", unimplemented, blocked = ui, parameters = [(1, 0, "Integer"), (2, 0, "Float")])]
struct MovePipboyKnob {}

/// Blocked 'HighlightBodyPart' declaration for the ui subsystem. highlight body part
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 287, name = "HighlightBodyPart", alias = "HBP", description = "highlight body part", docs = "https://geckwiki.com/index.php?search=HighlightBodyPart", owner, unimplemented, blocked = ui, parameters = [(2, 1, "Float"), (2, 1, "Float"), (2, 1, "Float"), (2, 1, "Float")])]
struct HighlightBodyPart {}

/// Blocked 'HighlightAdditionalReference' declaration for the ui subsystem. highlight a reference
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 288, name = "HighlightAdditionalReference", alias = "HAR", description = "highlight a reference", docs = "https://geckwiki.com/index.php?search=HighlightAdditionalReference", owner, unimplemented, blocked = ui, parameters = [(2, 1, "Float"), (2, 1, "Float"), (2, 1, "Float"), (2, 1, "Float")])]
struct HighlightAdditionalReference {}

/// Blocked 'DeactivateAllHighlights' declaration for the ui subsystem. remove all VATS highlights
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 289, name = "DeactivateAllHighlights", alias = "DAH", description = "remove all VATS highlights", docs = "https://geckwiki.com/index.php?search=DeactivateAllHighlights", owner, unimplemented, blocked = ui, parameters = [(2, 1, "Float"), (2, 1, "Float"), (2, 1, "Float"), (2, 1, "Float")])]
struct DeactivateAllHighlights {}

/// Blocked 'ToggleFullHelp' declaration for the ui subsystem. Toggle Full Help
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 317, name = "ToggleFullHelp", alias = "TFH", description = "Toggle Full Help", docs = "https://geckwiki.com/index.php?search=ToggleFullHelp", unimplemented, blocked = ui)]
struct ToggleFullHelp {}

/// Blocked 'DumpModelMap' declaration for the ui subsystem. Dump model map contents to file
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 321, name = "DumpModelMap", alias = "DMM", description = "Dump model map contents to file", docs = "https://geckwiki.com/index.php?search=DumpModelMap", unimplemented, blocked = ui, parameters = [(0, 1, "String")])]
struct DumpModelMap {}

/// Blocked 'ShowSubtitle' declaration for the ui subsystem. show all dialog subtitles (1 shows always, 0 hides always)
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 345, name = "ShowSubtitle", description = "show all dialog subtitles (1 shows always, 0 hides always)", docs = "https://geckwiki.com/index.php?search=ShowSubtitle", unimplemented, blocked = ui, parameters = [(1, 1, "Integer")])]
struct ShowSubtitle {}

/// Blocked 'QuitGame' declaration for the ui subsystem. Exit game without going through menus.
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 364, name = "QuitGame", alias = "qqq", description = "Exit game without going through menus.", docs = "https://geckwiki.com/index.php?search=QuitGame", unimplemented, blocked = ui)]
struct QuitGame {}

/// Blocked 'ToggleFogOfWar' declaration for the ui subsystem. Turns fog of war on or off.
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 384, name = "ToggleFogOfWar", alias = "TFOW", description = "Turns fog of war on or off.", docs = "https://geckwiki.com/index.php?search=ToggleFogOfWar", unimplemented, blocked = ui)]
struct ToggleFogOfWar {}

/// Blocked 'OutputLocalMapPictures' declaration for the ui subsystem. Writes out the current local map.
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 385, name = "OutputLocalMapPictures", alias = "OLMP", description = "Writes out the current local map.", docs = "https://geckwiki.com/index.php?search=OutputLocalMapPictures", unimplemented, blocked = ui)]
struct OutputLocalMapPictures {}

/// Blocked 'SetHudGlowConstants' declaration for the ui subsystem. Set parameters for HUD glow.
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 390, name = "SetHudGlowConstants", alias = "shgc", description = "Set parameters for HUD glow.", docs = "https://geckwiki.com/index.php?search=SetHudGlowConstants", unimplemented, blocked = ui, parameters = [(2, 1, "Float"), (2, 1, "Float"), (2, 1, "Float"), (2, 1, "Float")])]
struct SetHudGlowConstants {}

/// Blocked 'ResetAllTerminals' declaration for the ui subsystem. Debug resets all hacked/locked terminals.
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 432, name = "ResetAllTerminals", alias = "rat", description = "Debug resets all hacked/locked terminals.", docs = "https://geckwiki.com/index.php?search=ResetAllTerminals", unimplemented, blocked = ui)]
struct ResetAllTerminals {}

/// Blocked 'CloseAllMenus' declaration for the ui subsystem. Closes all open menus
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 434, name = "CloseAllMenus", alias = "cam", description = "Closes all open menus", docs = "https://geckwiki.com/index.php?search=CloseAllMenus", unimplemented, blocked = ui)]
struct CloseAllMenus {}

/// Blocked 'CopySaves' declaration for the ui subsystem. Copy save games from the host machine or a memory stick (ms).
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 443, name = "CopySaves", alias = "CopySaves", description = "Copy save games from the host machine or a memory stick (ms).", docs = "https://geckwiki.com/index.php?search=CopySaves", unimplemented, blocked = ui, parameters = [(0, 1, "String")])]
struct CopySaves {}
