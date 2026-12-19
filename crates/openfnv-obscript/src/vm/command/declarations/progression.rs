//! Non-runnable `progression` declarations.

use crate::ObscriptCommand;

/// Blocked 'AdvancePCLevel' declaration for the progression subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x0d5, name = "AdvancePCLevel", alias = "AdvLevel", docs = "https://geckwiki.com/index.php/AdvancePCLevel", unimplemented, blocked = progression)]
struct AdvancePCLevel {}

/// Blocked 'RewardXP' declaration for the progression subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x177, name = "RewardXP", docs = "https://geckwiki.com/index.php/RewardXP", unimplemented, blocked = progression, parameters = [(1, 0, "Integer")])]
struct RewardXP {}

/// Blocked 'GetXPForNextLevel' declaration for the progression subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x215, name = "GetXPForNextLevel", docs = "https://geckwiki.com/index.php/GetXPForNextLevel", unimplemented, blocked = progression)]
struct GetXPForNextLevel {}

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
