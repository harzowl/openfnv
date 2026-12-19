//! Non-runnable `ai` declarations (part 6).

use crate::ObscriptCommand;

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
