//! Non-runnable `ai` declarations (part 7).

use crate::ObscriptCommand;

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
