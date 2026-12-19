//! Non-runnable `ai` declarations (part 3).

use crate::ObscriptCommand;

/// Blocked 'GetCurrentAIPackage' declaration for the ai subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x06e, name = "GetCurrentAIPackage", docs = "https://geckwiki.com/index.php/GetCurrentAIPackage", owner, unimplemented, blocked = ai)]
struct GetCurrentAIPackage {}

/// Blocked 'IsWaiting' declaration for the ai subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x06f, name = "IsWaiting", docs = "https://geckwiki.com/index.php/IsWaiting", owner, unimplemented, blocked = ai)]
struct IsWaiting {}

/// Blocked 'IsIdlePlaying' declaration for the ai subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x070, name = "IsIdlePlaying", docs = "https://geckwiki.com/index.php/IsIdlePlaying", owner, unimplemented, blocked = ai)]
struct IsIdlePlaying {}

/// Blocked 'GetActorAggroRadiusViolated' declaration for the ai subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x076, name = "GetActorAggroRadiusViolated", docs = "https://geckwiki.com/index.php/GetActorAggroRadiusViolated", owner, unimplemented, blocked = ai)]
struct GetActorAggroRadiusViolated {}

/// Blocked 'IsGuard' declaration for the ai subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x07d, name = "IsGuard", docs = "https://geckwiki.com/index.php/IsGuard", owner, unimplemented, blocked = ai)]
struct IsGuard {}

/// Blocked 'IsTalking' declaration for the ai subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x08d, name = "IsTalking", docs = "https://geckwiki.com/index.php/IsTalking", owner, unimplemented, blocked = ai)]
struct IsTalking {}

/// Blocked 'GetCurrentAIProcedure' declaration for the ai subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x08f, name = "GetCurrentAIProcedure", docs = "https://geckwiki.com/index.php/GetCurrentAIProcedure", owner, unimplemented, blocked = ai)]
struct GetCurrentAIProcedure {}

/// Blocked 'GetTrespassWarningLevel' declaration for the ai subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x090, name = "GetTrespassWarningLevel", docs = "https://geckwiki.com/index.php/GetTrespassWarningLevel", owner, unimplemented, blocked = ai)]
struct GetTrespassWarningLevel {}

/// Blocked 'IsTrespassing' declaration for the ai subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x091, name = "IsTrespassing", docs = "https://geckwiki.com/index.php/IsTrespassing", owner, unimplemented, blocked = ai)]
struct IsTrespassing {}

/// Blocked 'IsContinuingPackagePCNear' declaration for the ai subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x096, name = "IsContinuingPackagePCNear", docs = "https://geckwiki.com/index.php/IsContinuingPackagePCNear", owner, unimplemented, blocked = ai)]
struct IsContinuingPackagePCNear {}

/// Blocked 'AddScriptPackage' declaration for the ai subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x097, name = "AddScriptPackage", docs = "https://geckwiki.com/index.php/AddScriptPackage", owner, unimplemented, blocked = ai, parameters = [(29, 0, "Package")])]
struct AddScriptPackage {}

/// Blocked 'RemoveScriptPackage' declaration for the ai subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x098, name = "RemoveScriptPackage", docs = "https://geckwiki.com/index.php/RemoveScriptPackage", owner, unimplemented, blocked = ai)]
struct RemoveScriptPackage {}

/// Blocked 'GetSitting' declaration for the ai subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x09f, name = "GetSitting", docs = "https://geckwiki.com/index.php/GetSitting", owner, unimplemented, blocked = ai)]
struct GetSitting {}

/// Blocked 'GetFurnitureMarkerID' declaration for the ai subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x0a0, name = "GetFurnitureMarkerID", docs = "https://geckwiki.com/index.php/GetFurnitureMarkerID", owner, unimplemented, blocked = ai)]
struct GetFurnitureMarkerID {}

/// Blocked 'GetIsCurrentPackage' declaration for the ai subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x0a1, name = "GetIsCurrentPackage", docs = "https://geckwiki.com/index.php/GetIsCurrentPackage", owner, unimplemented, blocked = ai, parameters = [(29, 0, "Package")])]
struct GetIsCurrentPackage {}

/// Blocked 'IsCurrentFurnitureRef' declaration for the ai subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x0a2, name = "IsCurrentFurnitureRef", docs = "https://geckwiki.com/index.php/IsCurrentFurnitureRef", owner, unimplemented, blocked = ai, parameters = [(4, 0, "ObjectReferenceID")])]
struct IsCurrentFurnitureRef {}
