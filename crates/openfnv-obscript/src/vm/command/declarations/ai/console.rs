//! Blocked or non-runnable `ai` console declarations.

use crate::ObscriptCommand;

/// Blocked 'ToggleAI' declaration for the ai subsystem. Toggle AI processing.
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 262, name = "ToggleAI", alias = "TAI", description = "Toggle AI processing.", docs = "https://geckwiki.com/index.php?search=ToggleAI", unimplemented, blocked = ai, parameters = [(6, 1, "Actor")])]
struct ToggleAI {}

/// Blocked 'ToggleNavMesh' declaration for the ai subsystem. Toggle blocked display.
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 279, name = "ToggleNavMesh", alias = "TNM", description = "Toggle blocked display.", docs = "https://geckwiki.com/index.php?search=ToggleNavMesh", unimplemented, blocked = ai, parameters = [(1, 1, "Integer")])]
struct ToggleNavMesh {}

/// Blocked 'TogglePathLine' declaration for the ai subsystem. Toggle path display.
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 280, name = "TogglePathLine", alias = "TPL", description = "Toggle path display.", docs = "https://geckwiki.com/index.php?search=TogglePathLine", unimplemented, blocked = ai, parameters = [(0, 1, "String")])]
struct TogglePathLine {}

/// Blocked 'CalcPathToPoint' declaration for the ai subsystem. Calculate a path to a point.
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 296, name = "CalcPathToPoint", alias = "P2P", description = "Calculate a path to a point.", docs = "https://geckwiki.com/index.php?search=CalcPathToPoint", owner, unimplemented, blocked = ai)]
struct CalcPathToPoint {}

/// Blocked 'CalcLowPathToPoint' declaration for the ai subsystem. ignore locks, allow disabled doors, ignore min use
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 297, name = "CalcLowPathToPoint", alias = "LP2P", description = "ignore locks, allow disabled doors, ignore min use", docs = "https://geckwiki.com/index.php?search=CalcLowPathToPoint", owner, unimplemented, blocked = ai, parameters = [(1, 0, "Integer"), (1, 0, "Integer"), (1, 0, "Integer")])]
struct CalcLowPathToPoint {}

/// Blocked 'ToggleDetection' declaration for the ai subsystem. Toggle AI player detection.
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 302, name = "ToggleDetection", alias = "TDETECT", description = "Toggle AI player detection.", docs = "https://geckwiki.com/index.php?search=ToggleDetection", unimplemented, blocked = ai)]
struct ToggleDetection {}

/// Blocked 'ToggleHighProcess' declaration for the ai subsystem. Toggle high process AI.
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 303, name = "ToggleHighProcess", alias = "THIGHPROCESS", description = "Toggle high process AI.", docs = "https://geckwiki.com/index.php?search=ToggleHighProcess", unimplemented, blocked = ai)]
struct ToggleHighProcess {}

/// Blocked 'ToggleLowProcess' declaration for the ai subsystem. Toggle low process AI.
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 304, name = "ToggleLowProcess", alias = "TLOWPROCESS", description = "Toggle low process AI.", docs = "https://geckwiki.com/index.php?search=ToggleLowProcess", unimplemented, blocked = ai)]
struct ToggleLowProcess {}

/// Blocked 'ToggleMiddleLowProcess' declaration for the ai subsystem. Toggle middle-low process AI.
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 305, name = "ToggleMiddleLowProcess", alias = "TMLOWPROCESS", description = "Toggle middle-low process AI.", docs = "https://geckwiki.com/index.php?search=ToggleMiddleLowProcess", unimplemented, blocked = ai)]
struct ToggleMiddleLowProcess {}

/// Blocked 'ToggleMiddleHighProcess' declaration for the ai subsystem. Toggle middle-high process AI.
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 306, name = "ToggleMiddleHighProcess", alias = "TMHIGHPROCESS", description = "Toggle middle-high process AI.", docs = "https://geckwiki.com/index.php?search=ToggleMiddleHighProcess", unimplemented, blocked = ai)]
struct ToggleMiddleHighProcess {}

/// Blocked 'ToggleAiSchedules' declaration for the ai subsystem. Toggle AI schedules.
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 307, name = "ToggleAiSchedules", alias = "TAIS", description = "Toggle AI schedules.", docs = "https://geckwiki.com/index.php?search=ToggleAiSchedules", unimplemented, blocked = ai)]
struct ToggleAiSchedules {}

/// Blocked 'PrintAiList' declaration for the ai subsystem. Printed Ai Lists.
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 330, name = "PrintAiList", alias = "pai", description = "Printed Ai Lists.", docs = "https://geckwiki.com/index.php?search=PrintAiList", unimplemented, blocked = ai)]
struct PrintAiList {}

/// Blocked 'ToggleDetectionStats' declaration for the ai subsystem. Show the detection stats of the current seletected Ref.
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 351, name = "ToggleDetectionStats", alias = "tds", description = "Show the detection stats of the current seletected Ref.", docs = "https://geckwiki.com/index.php?search=ToggleDetectionStats", unimplemented, blocked = ai, parameters = [(6, 1, "Actor")])]
struct ToggleDetectionStats {}

/// Blocked 'ShowWhoDetectsPlayer' declaration for the ai subsystem. Show who detects the player
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 372, name = "ShowWhoDetectsPlayer", alias = "SWDP", description = " Show who detects the player", docs = "https://geckwiki.com/index.php?search=ShowWhoDetectsPlayer", unimplemented, blocked = ai)]
struct ShowWhoDetectsPlayer {}

/// Blocked 'ToggleCombatAI' declaration for the ai subsystem. Toggles ALL Combat AI
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 373, name = "ToggleCombatAI", alias = "tcai", description = "Toggles ALL Combat AI", docs = "https://geckwiki.com/index.php?search=ToggleCombatAI", unimplemented, blocked = ai)]
struct ToggleCombatAI {}

/// Blocked 'FlushNonPersistActors' declaration for the ai subsystem. Deletes all the actors in High who are not persistant
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 383, name = "FlushNonPersistActors", alias = "Flush", description = "Deletes all the actors in High who are not persistant", docs = "https://geckwiki.com/index.php?search=FlushNonPersistActors", unimplemented, blocked = ai, parameters = [(1, 0, "Integer")])]
struct FlushNonPersistActors {}

/// Blocked 'ForceGroupStrategy' declaration for the ai subsystem. Forces a combat group strategy
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 409, name = "ForceGroupStrategy", alias = "fgs", description = "Forces a combat group strategy", docs = "https://geckwiki.com/index.php?search=ForceGroupStrategy", owner, unimplemented, blocked = ai, parameters = [(0, 1, "String")])]
struct ForceGroupStrategy {}
