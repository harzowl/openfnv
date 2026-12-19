//! Non-runnable `quests` declarations (part 4).

use crate::ObscriptCommand;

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
