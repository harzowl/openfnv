//! Blocked or non-runnable `unused` console declarations.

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

/// Unused 'RunCellTest' declaration outside gameplay parity. Runs a cell test
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 380, name = "RunCellTest", alias = "rct", description = "Runs a cell test", docs = "https://geckwiki.com/index.php?search=RunCellTest", unimplemented, unused, parameters = [(1, 1, "Integer")])]
struct RunCellTest {}

/// Unused 'WasteMemory' declaration outside gameplay parity. Allocates some memory (in MB).
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 387, name = "WasteMemory", alias = "wm", description = "Allocates some memory (in MB).", docs = "https://geckwiki.com/index.php?search=WasteMemory", unimplemented, unused, parameters = [(2, 0, "Float")])]
struct WasteMemory {}

/// Unused 'CloseFile' declaration outside gameplay parity. Close the current log file.
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 391, name = "CloseFile", description = "Close the current log file.", docs = "https://geckwiki.com/index.php?search=CloseFile", unimplemented, unused, parameters = [(0, 0, "String")])]
struct CloseFile {}

/// Unused 'SendSherlockDebugText' declaration outside gameplay parity. Send Sherlock debug text.
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 393, name = "SendSherlockDebugText", alias = "ssdt", description = "Send Sherlock debug text.", docs = "https://geckwiki.com/index.php?search=SendSherlockDebugText", unimplemented, unused, parameters = [(0, 1, "String")])]
struct SendSherlockDebugText {}

/// Unused 'DumpMenuPackingInfo' declaration outside gameplay parity. Dump menu packing information
#[derive(Debug, ObscriptCommand)]
#[command(
    console,
    opcode = 394,
    name = "DumpMenuPackingInfo",
    alias = "dpmi",
    description = "Dump menu packing information",
    docs = "https://geckwiki.com/index.php?search=DumpMenuPackingInfo",
    unimplemented,
    unused
)]
struct DumpMenuPackingInfo {}

/// Unused 'OutputMemStats' declaration outside gameplay parity. Output Mem Stats info to a file
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 397, name = "OutputMemStats", alias = "omsfw", description = "Output Mem Stats info to a file", docs = "https://geckwiki.com/index.php?search=OutputMemStats", unimplemented, unused, parameters = [(0, 1, "String")])]
struct OutputMemStatsOmsfw {}

/// Unused 'DebugCombatPlan' declaration outside gameplay parity. Debugs the combat plan on an actor
#[derive(Debug, ObscriptCommand)]
#[command(
    console,
    opcode = 406,
    name = "DebugCombatPlan",
    alias = "dcp",
    description = "Debugs the combat plan on an actor",
    docs = "https://geckwiki.com/index.php?search=DebugCombatPlan",
    owner,
    unimplemented,
    unused
)]
struct DebugCombatPlan {}

/// Unused 'ToggleCombatDebug' declaration outside gameplay parity. Toggles combat debug info
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 408, name = "ToggleCombatDebug", alias = "tcd", description = "Toggles combat debug info", docs = "https://geckwiki.com/index.php?search=ToggleCombatDebug", unimplemented, unused, parameters = [(0, 1, "String")])]
struct ToggleCombatDebug {}

/// Unused 'TogglePathingInfoFunction' declaration outside gameplay parity. Toggle pathing information.
#[derive(Debug, ObscriptCommand)]
#[command(
    console,
    opcode = 410,
    name = "TogglePathingInfoFunction",
    alias = "TPI",
    description = "Toggle pathing information.",
    docs = "https://geckwiki.com/index.php?search=TogglePathingInfoFunction",
    unimplemented,
    unused
)]
struct TogglePathingInfoFunction {}

/// Unused 'ResetPerformanceTimers' declaration outside gameplay parity. Resets the performance timers
#[derive(Debug, ObscriptCommand)]
#[command(
    console,
    opcode = 412,
    name = "ResetPerformanceTimers",
    alias = "rpt",
    description = "Resets the performance timers",
    docs = "https://geckwiki.com/index.php?search=ResetPerformanceTimers",
    unimplemented,
    unused
)]
struct ResetPerformanceTimers {}

/// Unused 'OutputTextureUseMap' declaration outside gameplay parity. Writes out texture use map data to file.
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 427, name = "OutputTextureUseMap", alias = "OTUM", description = "Writes out texture use map data to file.", docs = "https://geckwiki.com/index.php?search=OutputTextureUseMap", unimplemented, unused, parameters = [(0, 1, "String")])]
struct OutputTextureUseMap {}

/// Unused 'DebugMilesPS3' declaration outside gameplay parity. Enumerates Miles samples and streams
#[derive(Debug, ObscriptCommand)]
#[command(
    console,
    opcode = 436,
    name = "DebugMilesPS3",
    alias = "dm3",
    description = "Enumerates Miles samples and streams",
    docs = "https://geckwiki.com/index.php?search=DebugMilesPS3",
    unimplemented,
    unused
)]
struct DebugMilesPS3 {}

/// Unused 'SetConsoleOuputFile' declaration outside gameplay parity. Sets the given file as target for console output.
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 437, name = "SetConsoleOuputFile", alias = "scof", description = "Sets the given file as target for console output.", docs = "https://geckwiki.com/index.php?search=SetConsoleOuputFile", unimplemented, unused, parameters = [(0, 0, "String")])]
struct SetConsoleOuputFile {}

/// Unused 'TestRaceSexTerimnal' declaration outside gameplay parity. Test race/sex menu rendered terminal
#[derive(Debug, ObscriptCommand)]
#[command(
    console,
    opcode = 438,
    name = "TestRaceSexTerimnal",
    alias = "trst",
    description = "Test race/sex menu rendered terminal",
    docs = "https://geckwiki.com/index.php?search=TestRaceSexTerimnal",
    unimplemented,
    unused
)]
struct TestRaceSexTerimnal {}

/// Unused 'IgnoreRenderPass' declaration outside gameplay parity. Ignore the given renderpass
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 439, name = "IgnoreRenderPass", alias = "irp", description = "Ignore the given renderpass", docs = "https://geckwiki.com/index.php?search=IgnoreRenderPass", unimplemented, unused, parameters = [(1, 1, "Integer"), (1, 1, "Integer")])]
struct IgnoreRenderPass {}

/// Unused 'ForceFileCache' declaration outside gameplay parity. Enumerates Miles samples and streams
#[derive(Debug, ObscriptCommand)]
#[command(
    console,
    opcode = 446,
    name = "ForceFileCache",
    alias = "ffc",
    description = "Enumerates Miles samples and streams",
    docs = "https://geckwiki.com/index.php?search=ForceFileCache",
    unimplemented,
    unused
)]
struct ForceFileCache {}

/// Unused 'DumpNiUpdates' declaration outside gameplay parity. Dumps the next frame's calls to NiNode/NiAVObject::UpdateDownwardPass to NiDump*.xls (only Debug/PIX 360 builds)
#[derive(Debug, ObscriptCommand)]
#[command(
    console,
    opcode = 447,
    name = "DumpNiUpdates",
    alias = "dnu",
    description = "Dumps the next frame's calls to NiNode/NiAVObject::UpdateDownwardPass to NiDump*.xls (only Debug/PIX 360 builds)",
    docs = "https://geckwiki.com/index.php?search=DumpNiUpdates",
    unimplemented,
    unused
)]
struct DumpNiUpdates {}

/// Unused 'TestDegrade' declaration outside gameplay parity. degrades the specified number of MB of textures. negative values degrade all possible. (only 360 builds)
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 448, name = "TestDegrade", description = "degrades the specified number of MB of textures. negative values degrade all possible. (only 360 builds)", docs = "https://geckwiki.com/index.php?search=TestDegrade", unimplemented, unused, parameters = [(1, 0, "Integer")])]
struct TestDegrade {}

/// Unused 'ToggleSPURenderBatch' declaration outside gameplay parity. toggles the SPU render batch on or off
#[derive(Debug, ObscriptCommand)]
#[command(
    console,
    opcode = 450,
    name = "ToggleSPURenderBatch",
    alias = "tSPURB",
    description = "toggles the SPU render batch on or off",
    docs = "https://geckwiki.com/index.php?search=ToggleSPURenderBatch",
    unimplemented,
    unused
)]
struct ToggleSPURenderBatch {}

/// Unused 'ToggleSPUTransformUpdate' declaration outside gameplay parity. toggles the SPU transform update on or off
#[derive(Debug, ObscriptCommand)]
#[command(
    console,
    opcode = 451,
    name = "ToggleSPUTransformUpdate",
    alias = "tSPUTU",
    description = "toggles the SPU transform update on or off",
    docs = "https://geckwiki.com/index.php?search=ToggleSPUTransformUpdate",
    unimplemented,
    unused
)]
struct ToggleSPUTransformUpdate {}

/// Unused 'ForceRSXCrash' declaration outside gameplay parity. Forces an RSX crash
#[derive(Debug, ObscriptCommand)]
#[command(
    console,
    opcode = 453,
    name = "ForceRSXCrash",
    alias = "fRSX",
    description = "Forces an RSX crash",
    docs = "https://geckwiki.com/index.php?search=ForceRSXCrash",
    unimplemented,
    unused
)]
struct ForceRSXCrash {}

/// Unused 'SetTaskThreadSleep' declaration outside gameplay parity. Sets the task thread sleep value (-1 to disable).
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 456, name = "SetTaskThreadSleep", description = "Sets the task thread sleep value (-1 to disable).", docs = "https://geckwiki.com/index.php?search=SetTaskThreadSleep", unimplemented, unused, parameters = [(1, 0, "Integer")])]
struct SetTaskThreadSleep {}

/// Unused 'SetTaskThreadUpdateSleep' declaration outside gameplay parity. Sets the task thread update sleep value (-1 to disable).
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 457, name = "SetTaskThreadUpdateSleep", description = "Sets the task thread update sleep value (-1 to disable).", docs = "https://geckwiki.com/index.php?search=SetTaskThreadUpdateSleep", unimplemented, unused, parameters = [(1, 0, "Integer")])]
struct SetTaskThreadUpdateSleep {}
