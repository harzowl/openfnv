//! Non-runnable `progression` declarations (part 1).

use crate::ObscriptCommand;

/// Blocked 'AdvancePCLevel' declaration for the progression subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x0d5, name = "AdvancePCLevel", alias = "AdvLevel", docs = "https://geckwiki.com/index.php/AdvancePCLevel", unimplemented, blocked = progression)]
struct AdvancePCLevel {}

/// Blocked 'RewardXP' declaration for the progression subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x177, name = "RewardXP", docs = "https://geckwiki.com/index.php/RewardXP", unimplemented, blocked = progression, parameters = [(1, 0, "Integer")])]
struct RewardXP {}

/// Blocked 'SetPlayerTagSkill' declaration for the progression subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x1cd, name = "SetPlayerTagSkill", docs = "https://geckwiki.com/index.php/SetPlayerTagSkill", unimplemented, blocked = progression, parameters = [(5, 0, "Actor Value"), (1, 0, "Amount")])]
struct SetPlayerTagSkill {}

/// Blocked 'IsPlayerTagSkill' declaration for the progression subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x1ce, name = "IsPlayerTagSkill", docs = "https://geckwiki.com/index.php/IsPlayerTagSkill", unimplemented, blocked = progression, parameters = [(5, 0, "Actor Value")])]
struct IsPlayerTagSkill {}

/// Blocked 'GetXPForNextLevel' declaration for the progression subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x215, name = "GetXPForNextLevel", docs = "https://geckwiki.com/index.php/GetXPForNextLevel", unimplemented, blocked = progression)]
struct GetXPForNextLevel {}

/// Blocked 'IsHardcore' declaration for the progression subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x24a, name = "IsHardcore", docs = "https://geckwiki.com/index.php/IsHardcore", owner, unimplemented, blocked = progression)]
struct IsHardcore {}

/// Blocked 'SetHardcore' declaration for the progression subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x24b, name = "SetHardcore", docs = "https://geckwiki.com/index.php/SetHardcore", owner, unimplemented, blocked = progression, parameters = [(1, 0, "Integer")])]
struct SetHardcore {}

/// Blocked 'DisableHardcoreTracking' declaration for the progression subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x26a, name = "DisableHardcoreTracking", alias = "babby", docs = "https://geckwiki.com/index.php/DisableHardcoreTracking", unimplemented, blocked = progression)]
struct DisableHardcoreTracking {}

/// Blocked 'IsAlwaysHardcore' declaration for the progression subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x26b, name = "IsAlwaysHardcore", alias = "behemoth", docs = "https://geckwiki.com/index.php/IsAlwaysHardcore", owner, unimplemented, blocked = progression)]
struct IsAlwaysHardcore {}

/// Blocked 'ResetXP' declaration for the progression subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x26d, name = "ResetXP", alias = "resetxp", docs = "https://geckwiki.com/index.php/ResetXP", owner, unimplemented, blocked = progression)]
struct ResetXP {}
