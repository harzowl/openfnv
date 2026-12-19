//! Blocked or non-runnable `ai` script declarations.

use crate::ObscriptCommand;

/// Blocked 'GetDetected' declaration for the ai subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x02d, name = "GetDetected", docs = "https://geckwiki.com/index.php/GetDetected", owner, unimplemented, blocked = ai, parameters = [(6, 0, "Actor")])]
struct GetDetected {}

/// Blocked 'GetSleeping' declaration for the ai subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x031, name = "GetSleeping", docs = "https://geckwiki.com/index.php/GetSleeping", owner, unimplemented, blocked = ai)]
struct GetSleeping {}

/// Blocked 'Say' declaration for the ai subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x033, name = "Say", docs = "https://geckwiki.com/index.php/Say", owner, unimplemented, blocked = ai, parameters = [(13, 0, "Topic"), (1, 1, "Integer"), (25, 1, "Actor Base"), (1, 1, "Integer"), (1, 1, "Integer")])]
struct Say {}

/// Blocked 'SayTo' declaration for the ai subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x034, name = "SayTo", docs = "https://geckwiki.com/index.php/SayTo", owner, unimplemented, blocked = ai, parameters = [(6, 0, "Actor"), (13, 0, "Topic"), (1, 1, "Integer"), (1, 1, "Integer")])]
struct SayTo {}

/// Blocked 'GetAlarmed' declaration for the ai subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x03d, name = "GetAlarmed", docs = "https://geckwiki.com/index.php/GetAlarmed", owner, unimplemented, blocked = ai)]
struct GetAlarmed {}

/// Blocked 'GetShouldAttack' declaration for the ai subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x042, name = "GetShouldAttack", docs = "https://geckwiki.com/index.php/GetShouldAttack", owner, unimplemented, blocked = ai, parameters = [(6, 0, "Actor")])]
struct GetShouldAttack {}

/// Blocked 'StartConversation' declaration for the ai subsystem. Start a conversation [Bob.StartConversation Joe, SecretTopic]
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x056, name = "StartConversation", description = "Start a conversation [Bob.StartConversation Joe, SecretTopic]", docs = "https://geckwiki.com/index.php/StartConversation", owner, unimplemented, blocked = ai, parameters = [(4, 0, "TESObjectREFR"), (13, 1, "Topic"), (4, 1, "TESObjectREFR"), (4, 1, "TESObjectREFR"), (1, 1, "Integer"), (1, 1, "Integer")])]
struct StartConversation {}

/// Blocked 'SetAlert' declaration for the ai subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x05a, name = "SetAlert", docs = "https://geckwiki.com/index.php/SetAlert", owner, unimplemented, blocked = ai, parameters = [(1, 0, "Integer")])]
struct SetAlert {}

/// Blocked 'GetIsAlerted' declaration for the ai subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x05b, name = "GetIsAlerted", docs = "https://geckwiki.com/index.php/GetIsAlerted", owner, unimplemented, blocked = ai)]
struct GetIsAlerted {}

/// Blocked 'Look' declaration for the ai subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x05c, name = "Look", docs = "https://geckwiki.com/index.php/Look", owner, unimplemented, blocked = ai, parameters = [(4, 0, "ObjectReferenceID"), (1, 1, "Integer")])]
struct Look {}

/// Blocked 'StopLook' declaration for the ai subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x05d, name = "StopLook", docs = "https://geckwiki.com/index.php/StopLook", owner, unimplemented, blocked = ai)]
struct StopLook {}

/// Blocked 'EvaluatePackage' declaration for the ai subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x05e, name = "EvaluatePackage", alias = "evp", docs = "https://geckwiki.com/index.php/EvaluatePackage", owner, unimplemented, blocked = ai)]
struct EvaluatePackage {}

/// Blocked 'SendAssaultAlarm' declaration for the ai subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x05f, name = "SendAssaultAlarm", docs = "https://geckwiki.com/index.php/SendAssaultAlarm", unimplemented, blocked = ai, parameters = [(6, 1, "Actor"), (17, 1, "Faction")])]
struct SendAssaultAlarm {}

/// Blocked 'PickIdle' declaration for the ai subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x064, name = "PickIdle", docs = "https://geckwiki.com/index.php/PickIdle", owner, unimplemented, blocked = ai)]
struct PickIdle {}

/// Blocked 'CreateDetectionEvent' declaration for the ai subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x068, name = "CreateDetectionEvent", docs = "https://geckwiki.com/index.php/CreateDetectionEvent", owner, unimplemented, blocked = ai, parameters = [(4, 0, "TESObjectREFR"), (1, 0, "Integer"), (1, 1, "Integer")])]
struct CreateDetectionEvent {}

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

/// Blocked 'SendTrespassAlarm' declaration for the ai subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x15c, name = "SendTrespassAlarm", docs = "https://geckwiki.com/index.php/SendTrespassAlarm", owner, unimplemented, blocked = ai, parameters = [(6, 0, "Actor")])]
struct SendTrespassAlarm {}

/// Blocked 'SetSceneIsComplex' declaration for the ai subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x15d, name = "SetSceneIsComplex", docs = "https://geckwiki.com/index.php/SetSceneIsComplex", unimplemented, blocked = ai, parameters = [(1, 0, "Integer")])]
struct SetSceneIsComplex {}

/// Blocked 'SetActorsAI' declaration for the ai subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x18b, name = "SetActorsAI", docs = "https://geckwiki.com/index.php/SetActorsAI", owner, unimplemented, blocked = ai, parameters = [(1, 0, "Integer")])]
struct SetActorsAI {}

/// Blocked 'PlayIdle' declaration for the ai subsystem. Play this idle on the current actor.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x190, name = "PlayIdle", description = "Play this idle on the current actor.", docs = "https://geckwiki.com/index.php/PlayIdle", owner, unimplemented, blocked = ai, parameters = [(0, 0, "String")])]
struct PlayIdle {}

/// Blocked 'GetGroupMemberCount' declaration for the ai subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x1a0, name = "GetGroupMemberCount", docs = "https://geckwiki.com/index.php/GetGroupMemberCount", owner, unimplemented, blocked = ai)]
struct GetGroupMemberCount {}

/// Blocked 'GetGroupTargetCount' declaration for the ai subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x1a1, name = "GetGroupTargetCount", docs = "https://geckwiki.com/index.php/GetGroupTargetCount", owner, unimplemented, blocked = ai)]
struct GetGroupTargetCount {}

/// Blocked 'DisableAllActors' declaration for the ai subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x1a9, name = "DisableAllActors", alias = "DisAA", docs = "https://geckwiki.com/index.php/DisableAllActors", owner, unimplemented, blocked = ai)]
struct DisableAllActors {}

/// Blocked 'IsActorTalkingThroughActivator' declaration for the ai subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x1ae, name = "IsActorTalkingThroughActivator", docs = "https://geckwiki.com/index.php/IsActorTalkingThroughActivator", owner, unimplemented, blocked = ai)]
struct IsActorTalkingThroughActivator {}

/// Blocked 'EnterTrigger' declaration for the ai subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x1ba, name = "EnterTrigger", docs = "https://geckwiki.com/index.php/EnterTrigger", owner, unimplemented, blocked = ai, parameters = [(4, 0, "ObjectReferenceID")])]
struct EnterTrigger {}

/// Blocked 'GetInZone' declaration for the ai subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x1be, name = "GetInZone", docs = "https://geckwiki.com/index.php/GetInZone", owner, unimplemented, blocked = ai, parameters = [(47, 0, "EncounterZone")])]
struct GetInZone {}

/// Blocked 'DisableNavMesh' declaration for the ai subsystem. Disable navmesh by FormID
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x1bf, name = "DisableNavMesh", description = "Disable navmesh by FormID", docs = "https://geckwiki.com/index.php/DisableNavMesh", unimplemented, blocked = ai, parameters = [(0, 0, "String")])]
struct DisableNavMesh {}

/// Blocked 'EnableNavMesh' declaration for the ai subsystem. Enable navmesh by FormID
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x1c0, name = "EnableNavMesh", description = "Enable navmesh by FormID", docs = "https://geckwiki.com/index.php/EnableNavMesh", unimplemented, blocked = ai, parameters = [(0, 0, "String")])]
struct EnableNavMesh {}

/// Blocked 'IsLastIdlePlayed' declaration for the ai subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x1c3, name = "IsLastIdlePlayed", docs = "https://geckwiki.com/index.php/IsLastIdlePlayed", owner, unimplemented, blocked = ai, parameters = [(48, 0, "Idle Form")])]
struct IsLastIdlePlayed {}

/// Blocked 'GetThreatRatio' declaration for the ai subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x1de, name = "GetThreatRatio", docs = "https://geckwiki.com/index.php/GetThreatRatio", owner, unimplemented, blocked = ai, parameters = [(6, 0, "Actor")])]
struct GetThreatRatio {}

/// Blocked 'GetIsUsedItemEquipType' declaration for the ai subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x1e0, name = "GetIsUsedItemEquipType", docs = "https://geckwiki.com/index.php/GetIsUsedItemEquipType", owner, unimplemented, blocked = ai, parameters = [(52, 0, "EquipType")])]
struct GetIsUsedItemEquipType {}

/// Blocked 'SetZoneRespawns' declaration for the ai subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x1ea, name = "SetZoneRespawns", docs = "https://geckwiki.com/index.php/SetZoneRespawns", unimplemented, blocked = ai, parameters = [(47, 0, "EncounterZone"), (1, 0, "Integer")])]
struct SetZoneRespawns {}

/// Blocked 'ResetAI' declaration for the ai subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x1fa, name = "ResetAI", docs = "https://geckwiki.com/index.php/ResetAI", owner, unimplemented, blocked = ai)]
struct ResetAI {}

/// Blocked 'GetActorsInHigh' declaration for the ai subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x22d, name = "GetActorsInHigh", docs = "https://geckwiki.com/index.php/GetActorsInHigh", unimplemented, blocked = ai)]
struct GetActorsInHigh {}

/// Blocked 'GetOwnerLastTarget' declaration for the ai subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x24e, name = "GetOwnerLastTarget", alias = "golt", docs = "https://geckwiki.com/index.php/GetOwnerLastTarget", owner, unimplemented, blocked = ai)]
struct GetOwnerLastTarget {}
