//! Non-runnable `quests` declarations (part 2).

use crate::ObscriptCommand;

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
