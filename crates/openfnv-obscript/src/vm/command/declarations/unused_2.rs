//! Non-runnable `unused` declarations (part 2).

use crate::ObscriptCommand;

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
struct OutputMemStats {}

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
