//! Non-runnable `combat` declarations (part 6).

use crate::ObscriptCommand;

/// Blocked 'IsGoreDisabled' declaration for the combat subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x226, name = "IsGoreDisabled", docs = "https://geckwiki.com/index.php/IsGoreDisabled", unimplemented, blocked = combat)]
struct IsGoreDisabled {}

/// Blocked 'GetSpellUsageNum' declaration for the combat subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x22b, name = "GetSpellUsageNum", docs = "https://geckwiki.com/index.php/GetSpellUsageNum", owner, unimplemented, blocked = combat, parameters = [(11, 0, "Magic Item")])]
struct GetSpellUsageNum {}

/// Blocked 'DisableAllMines' declaration for the combat subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x22f, name = "DisableAllMines", docs = "https://geckwiki.com/index.php/DisableAllMines", unimplemented, blocked = combat)]
struct DisableAllMines {}

/// Blocked 'DetonatePlacedExplosives' declaration for the combat subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x24d, name = "DetonatePlacedExplosives", alias = "dpe", docs = "https://geckwiki.com/index.php/DetonatePlacedExplosives", owner, unimplemented, blocked = combat)]
struct DetonatePlacedExplosives {}

/// Blocked 'GetForceHitReaction' declaration for the combat subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x259, name = "GetForceHitReaction", docs = "https://geckwiki.com/index.php/GetForceHitReaction", unimplemented, blocked = combat)]
struct GetForceHitReaction {}

/// Blocked 'IsNoHumanGoreExe' declaration for the combat subsystem. Is this exe build with no gore
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x274, name = "IsNoHumanGoreExe", description = "Is this exe build with no gore", docs = "https://geckwiki.com/index.php/IsNoHumanGoreExe", unimplemented, blocked = combat)]
struct IsNoHumanGoreExe {}
