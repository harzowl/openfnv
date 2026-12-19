//! Non-runnable `quests` declarations (part 5).

use crate::ObscriptCommand;

/// Blocked 'AddReputationExact' declaration for the quests subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x23b, name = "AddReputationExact", docs = "https://geckwiki.com/index.php/AddReputationExact", unimplemented, blocked = quests, parameters = [(62, 0, "Reputation"), (1, 0, "Int"), (2, 0, "Float")])]
struct AddReputationExact {}

/// Blocked 'RemoveReputationExact' declaration for the quests subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x23c, name = "RemoveReputationExact", docs = "https://geckwiki.com/index.php/RemoveReputationExact", unimplemented, blocked = quests, parameters = [(62, 0, "Reputation"), (1, 0, "Int"), (2, 0, "Float")])]
struct RemoveReputationExact {}

/// Blocked 'GetReputation' declaration for the quests subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x23d, name = "GetReputation", docs = "https://geckwiki.com/index.php/GetReputation", unimplemented, blocked = quests, parameters = [(62, 0, "Reputation"), (1, 0, "Int")])]
struct GetReputation {}

/// Blocked 'GetReputationPct' declaration for the quests subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x23e, name = "GetReputationPct", docs = "https://geckwiki.com/index.php/GetReputationPct", unimplemented, blocked = quests, parameters = [(62, 0, "Reputation"), (1, 0, "Int")])]
struct GetReputationPct {}

/// Blocked 'GetReputationThreshold' declaration for the quests subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x23f, name = "GetReputationThreshold", docs = "https://geckwiki.com/index.php/GetReputationThreshold", unimplemented, blocked = quests, parameters = [(62, 0, "Reputation"), (1, 0, "Int")])]
struct GetReputationThreshold {}

/// Blocked 'IsCodeRedeemed' declaration for the quests subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x257, name = "IsCodeRedeemed", docs = "https://geckwiki.com/index.php/IsCodeRedeemed", unimplemented, blocked = quests, parameters = [(0, 0, "String")])]
struct IsCodeRedeemed {}

/// Blocked 'RedeemCode' declaration for the quests subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x258, name = "RedeemCode", docs = "https://geckwiki.com/index.php/RedeemCode", unimplemented, blocked = quests, parameters = [(0, 0, "String")])]
struct RedeemCode {}

/// Blocked 'UnlockChallenge' declaration for the quests subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x25e, name = "UnlockChallenge", docs = "https://geckwiki.com/index.php/UnlockChallenge", unimplemented, blocked = quests, parameters = [(65, 0, "Challenge")])]
struct UnlockChallenge {}

/// Blocked 'ChallengeLocked' declaration for the quests subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x25f, name = "ChallengeLocked", docs = "https://geckwiki.com/index.php/ChallengeLocked", unimplemented, blocked = quests, parameters = [(65, 0, "Challenge")])]
struct ChallengeLocked {}

/// Blocked 'GetCasinoWinningStage' declaration for the quests subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x262, name = "GetCasinoWinningStage", docs = "https://geckwiki.com/index.php/GetCasinoWinningStage", unimplemented, blocked = quests, parameters = [(63, 0, "Casino")])]
struct GetCasinoWinningStage {}

/// Blocked 'GetChallengeCompleted' declaration for the quests subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x266, name = "GetChallengeCompleted", docs = "https://geckwiki.com/index.php/GetChallengeCompleted", unimplemented, blocked = quests, parameters = [(65, 0, "Challenge")])]
struct GetChallengeCompleted {}

/// Blocked 'RevokeCode' declaration for the quests subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x267, name = "RevokeCode", docs = "https://geckwiki.com/index.php/RevokeCode", unimplemented, blocked = quests, parameters = [(0, 0, "String")])]
struct RevokeCode {}

/// Blocked 'RemoveRecurringFromChallenge' declaration for the quests subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x26c, name = "RemoveRecurringFromChallenge", alias = "rrfc", docs = "https://geckwiki.com/index.php/RemoveRecurringFromChallenge", unimplemented, blocked = quests, parameters = [(65, 0, "Challenge")])]
struct RemoveRecurringFromChallenge {}

/// Blocked 'GetDLCCount' declaration for the quests subsystem. Returns how many DLC packages are installed.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x26e, name = "GetDLCCount", alias = "dlccount", description = "Returns how many DLC packages are installed.", docs = "https://geckwiki.com/index.php/GetDLCCount", unimplemented, blocked = quests)]
struct GetDLCCount {}

/// Blocked 'IsDLCInstalled' declaration for the quests subsystem. Query if a particular DLC package is installed by file name or friendly display name. Takes one string as a parameter.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x26f, name = "IsDLCInstalled", alias = "hasdlc", description = "Query if a particular DLC package is installed by file name or friendly display name.  Takes one string as a parameter.", docs = "https://geckwiki.com/index.php/IsDLCInstalled", unimplemented, blocked = quests, parameters = [(0, 0, "String")])]
struct IsDLCInstalled {}

/// Blocked 'IncrementScriptedChallenge' declaration for the quests subsystem. Increment a scripted challenge
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x275, name = "IncrementScriptedChallenge", description = "Increment a scripted challenge", docs = "https://geckwiki.com/index.php/IncrementScriptedChallenge", unimplemented, blocked = quests, parameters = [(65, 0, "Challenge")])]
struct IncrementScriptedChallenge {}
