//! Blocked or non-runnable `quests` script declarations.

use crate::ObscriptCommand;

/// Blocked 'GetTalkedToPC' declaration for the quests subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x032, name = "GetTalkedToPC", docs = "https://geckwiki.com/index.php/GetTalkedToPC", owner, unimplemented, blocked = quests)]
struct GetTalkedToPC {}

/// Blocked 'GetScriptVariable' declaration for the quests subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x035, name = "GetScriptVariable", docs = "https://geckwiki.com/index.php/GetScriptVariable", unimplemented, blocked = quests, parameters = [(4, 0, "ObjectReferenceID"), (22, 0, "Variable Name")])]
struct GetScriptVariable {}

/// Blocked 'StartQuest' declaration for the quests subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x036, name = "StartQuest", docs = "https://geckwiki.com/index.php/StartQuest", unimplemented, blocked = quests, parameters = [(14, 0, "Quest")])]
struct StartQuest {}

/// Blocked 'StopQuest' declaration for the quests subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x037, name = "StopQuest", docs = "https://geckwiki.com/index.php/StopQuest", unimplemented, blocked = quests, parameters = [(14, 0, "Quest")])]
struct StopQuest {}

/// Blocked 'GetQuestRunning' declaration for the quests subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x038, name = "GetQuestRunning", alias = "GetQR", docs = "https://geckwiki.com/index.php/GetQuestRunning", unimplemented, blocked = quests, parameters = [(14, 0, "Quest")])]
struct GetQuestRunning {}

/// Blocked 'SetStage' declaration for the quests subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x039, name = "SetStage", docs = "https://geckwiki.com/index.php/SetStage", unimplemented, blocked = quests, parameters = [(14, 0, "Quest"), (23, 0, "Stage")])]
struct SetStage {}

/// Blocked 'GetStage' declaration for the quests subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x03a, name = "GetStage", docs = "https://geckwiki.com/index.php/GetStage", unimplemented, blocked = quests, parameters = [(14, 0, "Quest")])]
struct GetStage {}

/// Blocked 'GetStageDone' declaration for the quests subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x03b, name = "GetStageDone", docs = "https://geckwiki.com/index.php/GetStageDone", unimplemented, blocked = quests, parameters = [(14, 0, "Quest"), (23, 0, "Stage")])]
struct GetStageDone {}

/// Blocked 'GetQuestVariable' declaration for the quests subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x04f, name = "GetQuestVariable", docs = "https://geckwiki.com/index.php/GetQuestVariable", unimplemented, blocked = quests, parameters = [(14, 0, "Quest"), (22, 0, "Variable Name")])]
struct GetQuestVariable {}

/// Blocked 'AddTopic' declaration for the quests subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x058, name = "AddTopic", docs = "https://geckwiki.com/index.php/AddTopic", unimplemented, blocked = quests, parameters = [(13, 0, "Topic")])]
struct AddTopic {}

/// Blocked 'ShowMessage' declaration for the quests subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x059, name = "ShowMessage", docs = "https://geckwiki.com/index.php/ShowMessage", unimplemented, blocked = quests, parameters = [(49, 0, "Message")])]
struct ShowMessage {}

/// Blocked 'CompleteQuest' declaration for the quests subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x071, name = "CompleteQuest", docs = "https://geckwiki.com/index.php/CompleteQuest", unimplemented, blocked = quests, parameters = [(14, 0, "Quest")])]
struct CompleteQuest {}

/// Blocked 'IsGreetingPlayer' declaration for the quests subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x07b, name = "IsGreetingPlayer", docs = "https://geckwiki.com/index.php/IsGreetingPlayer", owner, unimplemented, blocked = quests)]
struct IsGreetingPlayer {}

/// Blocked 'GetTalkedToPCParam' declaration for the quests subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x0ac, name = "GetTalkedToPCParam", docs = "https://geckwiki.com/index.php/GetTalkedToPCParam", unimplemented, blocked = quests, parameters = [(6, 0, "Actor")])]
struct GetTalkedToPCParam {}

/// Blocked 'ScriptEffectElapsedSeconds' declaration for the quests subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x0ba, name = "ScriptEffectElapsedSeconds", docs = "https://geckwiki.com/index.php/ScriptEffectElapsedSeconds", unimplemented, blocked = quests)]
struct ScriptEffectElapsedSeconds {}

/// Blocked 'GetPersuasionNumber' declaration for the quests subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x0e1, name = "GetPersuasionNumber", docs = "https://geckwiki.com/index.php/GetPersuasionNumber", unimplemented, blocked = quests)]
struct GetPersuasionNumber {}

/// Blocked 'SetInChargen' declaration for the quests subsystem. A value of 1 will be in chargen.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x0e7, name = "SetInChargen", description = "A value of 1 will be in chargen.", docs = "https://geckwiki.com/index.php/SetInChargen", unimplemented, blocked = quests, parameters = [(1, 0, "Integer")])]
struct SetInChargen {}

/// Blocked 'GetOffersServicesNow' declaration for the quests subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x0ff, name = "GetOffersServicesNow", docs = "https://geckwiki.com/index.php/GetOffersServicesNow", owner, unimplemented, blocked = quests)]
struct GetOffersServicesNow {}

/// Blocked 'SetQuestObject' declaration for the quests subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x10d, name = "SetQuestObject", docs = "https://geckwiki.com/index.php/SetQuestObject", unimplemented, blocked = quests, parameters = [(21, 0, "Object"), (1, 0, "Integer")])]
struct SetQuestObject {}

/// Blocked 'ModPCMiscStat' declaration for the quests subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x137, name = "ModPCMiscStat", alias = "ModPCMS", docs = "https://geckwiki.com/index.php/ModPCMiscStat", unimplemented, blocked = quests, parameters = [(41, 0, "Miscellaneous Stat"), (1, 0, "Integer")])]
struct ModPCMiscStat {}

/// Blocked 'GetPCMiscStat' declaration for the quests subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x138, name = "GetPCMiscStat", alias = "GetPCMS", docs = "https://geckwiki.com/index.php/GetPCMiscStat", unimplemented, blocked = quests, parameters = [(41, 0, "Miscellaneous Stat")])]
struct GetPCMiscStat {}

/// Blocked 'GetTotalPersuasionNumber' declaration for the quests subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x13b, name = "GetTotalPersuasionNumber", docs = "https://geckwiki.com/index.php/GetTotalPersuasionNumber", unimplemented, blocked = quests)]
struct GetTotalPersuasionNumber {}

/// Blocked 'GetNoRumors' declaration for the quests subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x140, name = "GetNoRumors", docs = "https://geckwiki.com/index.php/GetNoRumors", owner, unimplemented, blocked = quests)]
struct GetNoRumors {}

/// Blocked 'SetNoRumors' declaration for the quests subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x141, name = "SetNoRumors", docs = "https://geckwiki.com/index.php/SetNoRumors", owner, unimplemented, blocked = quests, parameters = [(1, 0, "Integer")])]
struct SetNoRumors {}

/// Blocked 'AddAchievement' declaration for the quests subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x14a, name = "AddAchievement", docs = "https://geckwiki.com/index.php/AddAchievement", unimplemented, blocked = quests, parameters = [(1, 0, "Integer")])]
struct AddAchievement {}

/// Blocked 'SetShowQuestItems' declaration for the quests subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x14e, name = "SetShowQuestItems", docs = "https://geckwiki.com/index.php/SetShowQuestItems", unimplemented, blocked = quests, parameters = [(1, 0, "Integer")])]
struct SetShowQuestItems {}

/// Blocked 'SetTalkingActivatorActor' declaration for the quests subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x171, name = "SetTalkingActivatorActor", docs = "https://geckwiki.com/index.php/SetTalkingActivatorActor", owner, unimplemented, blocked = quests, parameters = [(6, 1, "Actor")])]
struct SetTalkingActivatorActor {}

/// Blocked 'IsTalkingActivatorActor' declaration for the quests subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x172, name = "IsTalkingActivatorActor", docs = "https://geckwiki.com/index.php/IsTalkingActivatorActor", owner, unimplemented, blocked = quests, parameters = [(6, 0, "Actor")])]
struct IsTalkingActivatorActor {}

/// Blocked 'AddNote' declaration for the quests subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x17c, name = "AddNote", alias = "AN", docs = "https://geckwiki.com/index.php/AddNote", unimplemented, blocked = quests, parameters = [(40, 0, "Note")])]
struct AddNote {}

/// Blocked 'RemoveNote' declaration for the quests subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x17d, name = "RemoveNote", alias = "RN", docs = "https://geckwiki.com/index.php/RemoveNote", unimplemented, blocked = quests, parameters = [(40, 0, "Note")])]
struct RemoveNote {}

/// Blocked 'GetHasNote' declaration for the quests subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x17e, name = "GetHasNote", alias = "GetN", docs = "https://geckwiki.com/index.php/GetHasNote", unimplemented, blocked = quests, parameters = [(40, 0, "Note")])]
struct GetHasNote {}

/// Blocked 'SetObjectiveCompleted' declaration for the quests subsystem. Set objective completion status: 0-Off, 1-On
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x1a2, name = "SetObjectiveCompleted", description = "Set objective completion status: 0-Off, 1-On", docs = "https://geckwiki.com/index.php/SetObjectiveCompleted", unimplemented, blocked = quests, parameters = [(14, 0, "Quest"), (1, 0, "ObjectiveIndex"), (1, 0, "State")])]
struct SetObjectiveCompleted {}

/// Blocked 'SetObjectiveDisplayed' declaration for the quests subsystem. Set objective displayed status: 0-Off, 1-On
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x1a3, name = "SetObjectiveDisplayed", description = "Set objective displayed status: 0-Off, 1-On", docs = "https://geckwiki.com/index.php/SetObjectiveDisplayed", unimplemented, blocked = quests, parameters = [(14, 0, "Quest"), (1, 0, "ObjectiveIndex"), (1, 0, "State")])]
struct SetObjectiveDisplayed {}

/// Blocked 'GetObjectiveCompleted' declaration for the quests subsystem. Get objective completion status: 0-Off, 1-On
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x1a4, name = "GetObjectiveCompleted", description = "Get objective completion status: 0-Off, 1-On", docs = "https://geckwiki.com/index.php/GetObjectiveCompleted", unimplemented, blocked = quests, parameters = [(14, 0, "Quest"), (1, 0, "ObjectiveIndex")])]
struct GetObjectiveCompleted {}

/// Blocked 'GetObjectiveDisplayed' declaration for the quests subsystem. Get objective displayed status: 0-Off, 1-On
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x1a5, name = "GetObjectiveDisplayed", description = "Get objective displayed status: 0-Off, 1-On", docs = "https://geckwiki.com/index.php/GetObjectiveDisplayed", unimplemented, blocked = quests, parameters = [(14, 0, "Quest"), (1, 0, "ObjectiveIndex")])]
struct GetObjectiveDisplayed {}

/// Blocked 'CompleteAllObjectives' declaration for the quests subsystem. Complete all of a quest's objectives
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x1ad, name = "CompleteAllObjectives", description = "Complete all of a quest's objectives", docs = "https://geckwiki.com/index.php/CompleteAllObjectives", unimplemented, blocked = quests, parameters = [(14, 0, "Quest")])]
struct CompleteAllObjectives {}

/// Blocked 'GetDialogueEmotion' declaration for the quests subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x1b3, name = "GetDialogueEmotion", docs = "https://geckwiki.com/index.php/GetDialogueEmotion", owner, unimplemented, blocked = quests)]
struct GetDialogueEmotion {}

/// Blocked 'GetDialogueEmotionValue' declaration for the quests subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x1b4, name = "GetDialogueEmotionValue", docs = "https://geckwiki.com/index.php/GetDialogueEmotionValue", owner, unimplemented, blocked = quests)]
struct GetDialogueEmotionValue {}

/// Blocked 'GetDestructionStage' declaration for the quests subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x1d7, name = "GetDestructionStage", docs = "https://geckwiki.com/index.php/GetDestructionStage", owner, unimplemented, blocked = quests)]
struct GetDestructionStage {}

/// Blocked 'ResetQuest' declaration for the quests subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x1db, name = "ResetQuest", docs = "https://geckwiki.com/index.php/ResetQuest", unimplemented, blocked = quests, parameters = [(14, 0, "Quest")])]
struct ResetQuest {}

/// Blocked 'ForceActiveQuest' declaration for the quests subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x1dd, name = "ForceActiveQuest", docs = "https://geckwiki.com/index.php/ForceActiveQuest", unimplemented, blocked = quests, parameters = [(14, 0, "Quest")])]
struct ForceActiveQuest {}

/// Blocked 'RewardKarma' declaration for the quests subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x204, name = "RewardKarma", docs = "https://geckwiki.com/index.php/RewardKarma", unimplemented, blocked = quests, parameters = [(1, 0, "Integer")])]
struct RewardKarma {}

/// Blocked 'SetSPECIALPoints' declaration for the quests subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x218, name = "SetSPECIALPoints", docs = "https://geckwiki.com/index.php/SetSPECIALPoints", unimplemented, blocked = quests, parameters = [(1, 0, "Integer")])]
struct SetSPECIALPoints {}

/// Blocked 'AddSPECIALPoints' declaration for the quests subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x219, name = "AddSPECIALPoints", docs = "https://geckwiki.com/index.php/AddSPECIALPoints", unimplemented, blocked = quests, parameters = [(1, 0, "Integer")])]
struct AddSPECIALPoints {}

/// Blocked 'SetTagSkills' declaration for the quests subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x21a, name = "SetTagSkills", docs = "https://geckwiki.com/index.php/SetTagSkills", unimplemented, blocked = quests, parameters = [(1, 0, "Integer"), (1, 1, "Integer")])]
struct SetTagSkills {}

/// Blocked 'AddTagSkills' declaration for the quests subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x21b, name = "AddTagSkills", docs = "https://geckwiki.com/index.php/AddTagSkills", unimplemented, blocked = quests, parameters = [(1, 0, "Integer")])]
struct AddTagSkills {}

/// Blocked 'GetQuestCompleted' declaration for the quests subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x222, name = "GetQuestCompleted", alias = "GetQC", docs = "https://geckwiki.com/index.php/GetQuestCompleted", unimplemented, blocked = quests, parameters = [(14, 0, "Quest")])]
struct GetQuestCompleted {}

/// Blocked 'AutoDisplayObjectives' declaration for the quests subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x225, name = "AutoDisplayObjectives", docs = "https://geckwiki.com/index.php/AutoDisplayObjectives", unimplemented, blocked = quests, parameters = [(1, 0, "Integer")])]
struct AutoDisplayObjectives {}

/// Blocked 'ShowQuestStages' declaration for the quests subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x22a, name = "ShowQuestStages", alias = "SQS", docs = "https://geckwiki.com/index.php/ShowQuestStages", unimplemented, blocked = quests, parameters = [(14, 0, "Quest")])]
struct ShowQuestStages {}

/// Blocked 'KillQuestUpdates' declaration for the quests subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x231, name = "KillQuestUpdates", alias = "KQU", docs = "https://geckwiki.com/index.php/KillQuestUpdates", unimplemented, blocked = quests)]
struct KillQuestUpdates {}

/// Blocked 'SetReputation' declaration for the quests subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x238, name = "SetReputation", docs = "https://geckwiki.com/index.php/SetReputation", unimplemented, blocked = quests, parameters = [(62, 0, "Reputation"), (1, 0, "Int"), (2, 0, "Float")])]
struct SetReputation {}

/// Blocked 'AddReputation' declaration for the quests subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x239, name = "AddReputation", docs = "https://geckwiki.com/index.php/AddReputation", unimplemented, blocked = quests, parameters = [(62, 0, "Reputation"), (1, 0, "Int"), (1, 0, "Int")])]
struct AddReputation {}

/// Blocked 'RemoveReputation' declaration for the quests subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x23a, name = "RemoveReputation", docs = "https://geckwiki.com/index.php/RemoveReputation", unimplemented, blocked = quests, parameters = [(62, 0, "Reputation"), (1, 0, "Int"), (1, 0, "Int")])]
struct RemoveReputation {}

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

/// Blocked 'GetInCharGen' declaration for the quests subsystem. A value of 1 will be in chargen.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x27f, name = "GetInCharGen", description = "A value of 1 will be in chargen.", docs = "https://geckwiki.com/index.php/GetInCharGen", unimplemented, blocked = quests)]
struct GetInCharGen {}
