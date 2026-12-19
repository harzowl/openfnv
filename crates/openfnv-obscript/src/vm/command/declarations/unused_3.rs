//! Non-runnable `unused` declarations (part 3).

use crate::ObscriptCommand;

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

/// Unused 'UnusedFunction0' declaration outside gameplay parity.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x000,
    name = "UnusedFunction0",
    docs = "https://geckwiki.com/index.php/UnusedFunction0",
    owner,
    unimplemented,
    unused
)]
struct UnusedFunction0 {}

/// Unused 'UnusedFunction21' declaration outside gameplay parity.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x0c9,
    name = "UnusedFunction21",
    docs = "https://geckwiki.com/index.php/UnusedFunction21",
    owner,
    unimplemented,
    unused
)]
struct UnusedFunction21 {}

/// Unused 'UnusedFunction22' declaration outside gameplay parity.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x0ca,
    name = "UnusedFunction22",
    docs = "https://geckwiki.com/index.php/UnusedFunction22",
    owner,
    unimplemented,
    unused
)]
struct UnusedFunction22 {}

/// Unused 'UnusedFunction26' declaration outside gameplay parity.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x0de,
    name = "UnusedFunction26",
    docs = "https://geckwiki.com/index.php/UnusedFunction26",
    owner,
    unimplemented,
    unused
)]
struct UnusedFunction26 {}

/// Unused 'UnusedFunction9' declaration outside gameplay parity.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x0f8,
    name = "UnusedFunction9",
    docs = "https://geckwiki.com/index.php/UnusedFunction9",
    owner,
    unimplemented,
    unused
)]
struct UnusedFunction9 {}

/// Unused 'UnusedFunction10' declaration outside gameplay parity.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x0f9,
    name = "UnusedFunction10",
    docs = "https://geckwiki.com/index.php/UnusedFunction10",
    owner,
    unimplemented,
    unused
)]
struct UnusedFunction10 {}

/// Unused 'UnusedFunction11' declaration outside gameplay parity.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x0fa,
    name = "UnusedFunction11",
    docs = "https://geckwiki.com/index.php/UnusedFunction11",
    owner,
    unimplemented,
    unused
)]
struct UnusedFunction11 {}

/// Unused 'UnusedFunction12' declaration outside gameplay parity.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x0fb,
    name = "UnusedFunction12",
    docs = "https://geckwiki.com/index.php/UnusedFunction12",
    owner,
    unimplemented,
    unused
)]
struct UnusedFunction12 {}

/// Unused 'UnusedFunction13' declaration outside gameplay parity.
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x0fc,
    name = "UnusedFunction13",
    docs = "https://geckwiki.com/index.php/UnusedFunction13",
    owner,
    unimplemented,
    unused
)]
struct UnusedFunction13 {}
