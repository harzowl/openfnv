//! Non-runnable `quests` declarations (part 6).

use crate::ObscriptCommand;

/// Blocked 'GetInCharGen' declaration for the quests subsystem. A value of 1 will be in chargen.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x27f, name = "GetInCharGen", description = "A value of 1 will be in chargen.", docs = "https://geckwiki.com/index.php/GetInCharGen", unimplemented, blocked = quests)]
struct GetInCharGen {}
