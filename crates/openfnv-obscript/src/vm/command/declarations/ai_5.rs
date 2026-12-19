//! Non-runnable `ai` declarations (part 5).

use crate::ObscriptCommand;

/// Blocked 'GetIsUsedItem' declaration for the ai subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x0f6, name = "GetIsUsedItem", docs = "https://geckwiki.com/index.php/GetIsUsedItem", unimplemented, blocked = ai, parameters = [(53, 0, "ObjectID")])]
struct GetIsUsedItem {}

/// Blocked 'GetIsUsedItemType' declaration for the ai subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x0f7, name = "GetIsUsedItemType", docs = "https://geckwiki.com/index.php/GetIsUsedItemType", unimplemented, blocked = ai, parameters = [(32, 0, "Form Type")])]
struct GetIsUsedItemType {}

/// Blocked 'GetUsedItemLevel' declaration for the ai subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x102, name = "GetUsedItemLevel", docs = "https://geckwiki.com/index.php/GetUsedItemLevel", unimplemented, blocked = ai)]
struct GetUsedItemLevel {}

/// Blocked 'GetUsedItemActivate' declaration for the ai subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x103, name = "GetUsedItemActivate", docs = "https://geckwiki.com/index.php/GetUsedItemActivate", unimplemented, blocked = ai)]
struct GetUsedItemActivate {}

/// Blocked 'ForceTakeCover' declaration for the ai subsystem. Forces a actor to move away from the target actor for a period of time
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x105, name = "ForceTakeCover", alias = "TakeCover", description = "Forces a actor to move away from the target actor for a period of time", docs = "https://geckwiki.com/index.php/ForceTakeCover", owner, unimplemented, blocked = ai, parameters = [(6, 0, "Actor"), (1, 0, "Value")])]
struct ForceTakeCover {}

/// Blocked 'TrapUpdate' declaration for the ai subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x10c, name = "TrapUpdate", docs = "https://geckwiki.com/index.php/TrapUpdate", unimplemented, blocked = ai)]
struct TrapUpdate {}

/// Blocked 'SetPackDuration' declaration for the ai subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x122, name = "SetPackDuration", alias = "SPDur", docs = "https://geckwiki.com/index.php/SetPackDuration", owner, unimplemented, blocked = ai, parameters = [(2, 0, "Float")])]
struct SetPackDuration {}

/// Blocked 'EnableLinkedPathPoints' declaration for the ai subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x12a, name = "EnableLinkedPathPoints", docs = "https://geckwiki.com/index.php/EnableLinkedPathPoints", owner, unimplemented, blocked = ai)]
struct EnableLinkedPathPoints {}

/// Blocked 'DisableLinkedPathPoints' declaration for the ai subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x12b, name = "DisableLinkedPathPoints", docs = "https://geckwiki.com/index.php/DisableLinkedPathPoints", owner, unimplemented, blocked = ai)]
struct DisableLinkedPathPoints {}

/// Blocked 'ToggleActorsAI' declaration for the ai subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x12e, name = "ToggleActorsAI", docs = "https://geckwiki.com/index.php/ToggleActorsAI", owner, unimplemented, blocked = ai)]
struct ToggleActorsAI {}

/// Blocked 'IsActorsAIOff' declaration for the ai subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x12f, name = "IsActorsAIOff", docs = "https://geckwiki.com/index.php/IsActorsAIOff", owner, unimplemented, blocked = ai)]
struct IsActorsAIOff {}

/// Blocked 'GetIdleDoneOnce' declaration for the ai subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x13e, name = "GetIdleDoneOnce", docs = "https://geckwiki.com/index.php/GetIdleDoneOnce", unimplemented, blocked = ai)]
struct GetIdleDoneOnce {}

/// Blocked 'DuplicateNPCStats' declaration for the ai subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x14f, name = "DuplicateNPCStats", docs = "https://geckwiki.com/index.php/DuplicateNPCStats", owner, unimplemented, blocked = ai, parameters = [(6, 1, "Actor")])]
struct DuplicateNPCStats {}

/// Blocked 'SetAllReachable' declaration for the ai subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x159, name = "SetAllReachable", docs = "https://geckwiki.com/index.php/SetAllReachable", unimplemented, blocked = ai, parameters = [(1, 0, "Integer")])]
struct SetAllReachable {}

/// Blocked 'SetAllVisible' declaration for the ai subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x15a, name = "SetAllVisible", docs = "https://geckwiki.com/index.php/SetAllVisible", unimplemented, blocked = ai, parameters = [(1, 0, "Integer")])]
struct SetAllVisible {}

/// Blocked 'SetNoAvoidance' declaration for the ai subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x15b, name = "SetNoAvoidance", docs = "https://geckwiki.com/index.php/SetNoAvoidance", unimplemented, blocked = ai, parameters = [(1, 0, "Integer")])]
struct SetNoAvoidance {}
