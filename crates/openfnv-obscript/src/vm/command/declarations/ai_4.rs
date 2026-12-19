//! Non-runnable `ai` declarations (part 4).

use crate::ObscriptCommand;

/// Blocked 'IsCurrentFurnitureObj' declaration for the ai subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x0a3, name = "IsCurrentFurnitureObj", docs = "https://geckwiki.com/index.php/IsCurrentFurnitureObj", owner, unimplemented, blocked = ai, parameters = [(20, 0, "Furniture")])]
struct IsCurrentFurnitureObj {}

/// Blocked 'GetDetectionLevel' declaration for the ai subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x0b4, name = "GetDetectionLevel", docs = "https://geckwiki.com/index.php/GetDetectionLevel", owner, unimplemented, blocked = ai, parameters = [(6, 0, "Actor")])]
struct GetDetectionLevel {}

/// Blocked 'IsActorDetected' declaration for the ai subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x0b5, name = "IsActorDetected", docs = "https://geckwiki.com/index.php/IsActorDetected", owner, unimplemented, blocked = ai)]
struct IsActorDetected {}

/// Blocked 'Wait' declaration for the ai subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x0b7, name = "Wait", docs = "https://geckwiki.com/index.php/Wait", owner, unimplemented, blocked = ai, parameters = [(29, 0, "Package")])]
struct Wait {}

/// Blocked 'StopWaiting' declaration for the ai subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x0b8, name = "StopWaiting", docs = "https://geckwiki.com/index.php/StopWaiting", owner, unimplemented, blocked = ai, parameters = [(29, 0, "Package")])]
struct StopWaiting {}

/// Blocked 'GetForceRun' declaration for the ai subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x0d0, name = "GetForceRun", docs = "https://geckwiki.com/index.php/GetForceRun", owner, unimplemented, blocked = ai)]
struct GetForceRun {}

/// Blocked 'SetForceRun' declaration for the ai subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x0d1, name = "SetForceRun", docs = "https://geckwiki.com/index.php/SetForceRun", owner, unimplemented, blocked = ai, parameters = [(1, 0, "Integer")])]
struct SetForceRun {}

/// Blocked 'GetForceSneak' declaration for the ai subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x0d2, name = "GetForceSneak", docs = "https://geckwiki.com/index.php/GetForceSneak", owner, unimplemented, blocked = ai)]
struct GetForceSneak {}

/// Blocked 'SetForceSneak' declaration for the ai subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x0d3, name = "SetForceSneak", docs = "https://geckwiki.com/index.php/SetForceSneak", owner, unimplemented, blocked = ai, parameters = [(1, 0, "Integer")])]
struct SetForceSneak {}

/// Blocked 'GetPackageTarget' declaration for the ai subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x0e9, name = "GetPackageTarget", docs = "https://geckwiki.com/index.php/GetPackageTarget", owner, unimplemented, blocked = ai)]
struct GetPackageTarget {}

/// Blocked 'SetGhost' declaration for the ai subsystem. A value of 1 will make the NPC act as a 'ghost'.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x0ec, name = "SetGhost", description = "A value of 1 will make the NPC act as a 'ghost'.", docs = "https://geckwiki.com/index.php/SetGhost", owner, unimplemented, blocked = ai, parameters = [(1, 0, "Integer")])]
struct SetGhost {}

/// Blocked 'GetIsGhost' declaration for the ai subsystem. Returns 1 if the actor is acting as a 'ghost'.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x0ed, name = "GetIsGhost", description = "Returns 1 if the actor is acting as a 'ghost'.", docs = "https://geckwiki.com/index.php/GetIsGhost", owner, unimplemented, blocked = ai)]
struct GetIsGhost {}

/// Blocked 'SetClass' declaration for the ai subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x0f0, name = "SetClass", docs = "https://geckwiki.com/index.php/SetClass", owner, unimplemented, blocked = ai, parameters = [(16, 0, "Class")])]
struct SetClass {}

/// Blocked 'SetRestrained' declaration for the ai subsystem. A value of 1 will be restrained.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x0f3, name = "SetRestrained", description = "A value of 1 will be restrained.", docs = "https://geckwiki.com/index.php/SetRestrained", unimplemented, blocked = ai, parameters = [(1, 0, "Integer")])]
struct SetRestrained {}

/// Blocked 'GetRestrained' declaration for the ai subsystem. Returns 1 if is restrained.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x0f4, name = "GetRestrained", description = "Returns 1 if is restrained.", docs = "https://geckwiki.com/index.php/GetRestrained", owner, unimplemented, blocked = ai)]
struct GetRestrained {}

/// Blocked 'ForceFlee' declaration for the ai subsystem. Forces a actor to flee if destination or cell is passed in uses them
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x0f5, name = "ForceFlee", alias = "Flee", description = "Forces a actor to flee if destination or cell is passed in uses them", docs = "https://geckwiki.com/index.php/ForceFlee", owner, unimplemented, blocked = ai, parameters = [(9, 1, "Cell"), (4, 1, "ObjectReferenceID")])]
struct ForceFlee {}
