//! Non-runnable `unused` declarations (part 1).

use crate::ObscriptCommand;

/// Unused 'BetaComment' declaration outside gameplay parity. Add comment to [General] 'sBetaCommentFile' file. NOTE: select object first. [bc "This rock is too high."]
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 309, name = "BetaComment", alias = "BC", description = "Add comment to [General] 'sBetaCommentFile' file.\n  NOTE: select object first.\n  [bc \"This rock is too high.\"]", docs = "https://geckwiki.com/index.php?search=BetaComment", unimplemented, unused, parameters = [(0, 0, "String")])]
struct BetaComment {}

/// Unused 'Verbose' declaration outside gameplay parity. Toggle verbose combat/AI messages
#[derive(Debug, ObscriptCommand)]
#[command(
    console,
    opcode = 312,
    name = "Verbose",
    alias = "VERBOSE",
    description = "Toggle verbose combat/AI messages",
    docs = "https://geckwiki.com/index.php?search=Verbose",
    unimplemented,
    unused
)]
struct Verbose {}

/// Unused 'TestCode' declaration outside gameplay parity. Run engine test code.
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 328, name = "TestCode", description = "Run engine test code.", docs = "https://geckwiki.com/index.php?search=TestCode", unimplemented, unused, parameters = [(2, 1, "Float")])]
struct TestCode {}

/// Unused 'TestAllCells' declaration outside gameplay parity. Test All Cells (0 - stop, 1 - start, 2 - interiors, 3 - current world)
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 335, name = "TestAllCells", alias = "TAC", description = "Test All Cells (0 - stop, 1 - start, 2 - interiors, 3 - current world)", docs = "https://geckwiki.com/index.php?search=TestAllCells", unimplemented, unused, parameters = [(1, 0, "Integer")])]
struct TestAllCells {}

/// Unused 'RenderTestCell' declaration outside gameplay parity. runs Render Test on player's current parent cell
#[derive(Debug, ObscriptCommand)]
#[command(
    console,
    opcode = 336,
    name = "RenderTestCell",
    alias = "rtc",
    description = "runs Render Test on player's current parent cell",
    docs = "https://geckwiki.com/index.php?search=RenderTestCell",
    unimplemented,
    unused
)]
struct RenderTestCell {}

/// Unused 'RenderTestHere' declaration outside gameplay parity. runs Render Test on player's current position
#[derive(Debug, ObscriptCommand)]
#[command(
    console,
    opcode = 337,
    name = "RenderTestHere",
    alias = "rth",
    description = "runs Render Test on player's current position",
    docs = "https://geckwiki.com/index.php?search=RenderTestHere",
    unimplemented,
    unused
)]
struct RenderTestHere {}

/// Unused 'SaveWorld' declaration outside gameplay parity. Save hkWorld <filename>
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 338, name = "SaveWorld", description = "Save hkWorld <filename>", docs = "https://geckwiki.com/index.php?search=SaveWorld", unimplemented, unused, parameters = [(0, 0, "String")])]
struct SaveWorld {}

/// Unused 'TestSeenData' declaration outside gameplay parity. Visually displays the current seen data
#[derive(Debug, ObscriptCommand)]
#[command(
    console,
    opcode = 341,
    name = "TestSeenData",
    alias = "tsd",
    description = "Visually displays the current seen data",
    docs = "https://geckwiki.com/index.php?search=TestSeenData",
    unimplemented,
    unused
)]
struct TestSeenData {}

/// Unused 'TestLocalMap' declaration outside gameplay parity. Simulates the local map. (1 or 0 for FOW on or off)
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 342, name = "TestLocalMap", alias = "tlm", description = "Simulates the local map. (1 or 0 for FOW on or off)", docs = "https://geckwiki.com/index.php?search=TestLocalMap", unimplemented, unused, parameters = [(1, 0, "Integer")])]
struct TestLocalMap {}

/// Unused 'OutputMemContexts' declaration outside gameplay parity. Output Mem Context info to a file
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 349, name = "OutputMemContexts", alias = "omc", description = "Output Mem Context info to a file", docs = "https://geckwiki.com/index.php?search=OutputMemContexts", unimplemented, unused, parameters = [(0, 1, "String")])]
struct OutputMemContexts {}

/// Unused 'OutputMemStats' declaration outside gameplay parity. Output Mem Stats info to a file
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 350, name = "OutputMemStats", alias = "oms", description = "Output Mem Stats info to a file", docs = "https://geckwiki.com/index.php?search=OutputMemStats", unimplemented, unused, parameters = [(0, 1, "String")])]
struct OutputMemStats {}

/// Unused 'RevertWorld' declaration outside gameplay parity. Revert the world
#[derive(Debug, ObscriptCommand)]
#[command(
    console,
    opcode = 362,
    name = "RevertWorld",
    alias = "rw",
    description = "Revert the world",
    docs = "https://geckwiki.com/index.php?search=RevertWorld",
    unimplemented,
    unused
)]
struct RevertWorld {}

/// Unused 'OutputArchiveProfile' declaration outside gameplay parity. Output Archive profile info to a file
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 363, name = "OutputArchiveProfile", alias = "oap", description = "Output Archive profile info to a file", docs = "https://geckwiki.com/index.php?search=OutputArchiveProfile", unimplemented, unused, parameters = [(0, 1, "String")])]
struct OutputArchiveProfile {}

/// Unused 'RunMemoryPass' declaration outside gameplay parity. Runs a cleanup memory pass
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 368, name = "RunMemoryPass", alias = "rmp", description = "Runs a cleanup memory pass", docs = "https://geckwiki.com/index.php?search=RunMemoryPass", unimplemented, unused, parameters = [(1, 0, "Integer")])]
struct RunMemoryPass {}

/// Unused 'ResetMemContexts' declaration outside gameplay parity. Reset Max Mem Contexts
#[derive(Debug, ObscriptCommand)]
#[command(
    console,
    opcode = 369,
    name = "ResetMemContexts",
    alias = "rmc",
    description = "Reset Max Mem Contexts",
    docs = "https://geckwiki.com/index.php?search=ResetMemContexts",
    unimplemented,
    unused
)]
struct ResetMemContexts {}

/// Unused 'BeginTrace' declaration outside gameplay parity. Creates a trace file (Xenon only)
#[derive(Debug, ObscriptCommand)]
#[command(
    console,
    opcode = 379,
    name = "BeginTrace",
    alias = "bt",
    description = "Creates a trace file (Xenon only)",
    docs = "https://geckwiki.com/index.php?search=BeginTrace",
    unimplemented,
    unused
)]
struct BeginTrace {}
