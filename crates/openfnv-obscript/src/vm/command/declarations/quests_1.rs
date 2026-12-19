//! Non-runnable `quests` declarations (part 1).

use crate::ObscriptCommand;

/// Blocked 'ShowQuestVars' declaration for the quests subsystem. Show quest variables. [svq QuestID]
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 258, name = "ShowQuestVars", alias = "SQV", description = "Show quest variables. [svq QuestID]", docs = "https://geckwiki.com/index.php?search=ShowQuestVars", unimplemented, blocked = quests, parameters = [(14, 0, "Quest")])]
struct ShowQuestVars {}

/// Blocked 'ShowQuests' declaration for the quests subsystem. List quests.
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 259, name = "ShowQuests", alias = "SQ", description = "List quests.", docs = "https://geckwiki.com/index.php?search=ShowQuests", unimplemented, blocked = quests)]
struct ShowQuests {}

/// Blocked 'ToggleConversations' declaration for the quests subsystem. Toggle conversation stats
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 316, name = "ToggleConversations", alias = "TCONV", description = "Toggle conversation stats", docs = "https://geckwiki.com/index.php?search=ToggleConversations", unimplemented, blocked = quests)]
struct ToggleConversations {}

/// Blocked 'ShowQuestLog' declaration for the quests subsystem. Show Quest Log
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 318, name = "ShowQuestLog", alias = "SQL", description = "Show Quest Log", docs = "https://geckwiki.com/index.php?search=ShowQuestLog", unimplemented, blocked = quests, parameters = [(1, 1, "Integer")])]
struct ShowQuestLog {}

/// Blocked 'ShowFullQuestLog' declaration for the quests subsystem. Show all log entries for a single quest
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 319, name = "ShowFullQuestLog", alias = "SFQL", description = "Show all log entries for a single quest", docs = "https://geckwiki.com/index.php?search=ShowFullQuestLog", unimplemented, blocked = quests, parameters = [(14, 0, "Quest")])]
struct ShowFullQuestLog {}

/// Blocked 'ShowQuestTargets' declaration for the quests subsystem. Show current quest targets
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 331, name = "ShowQuestTargets", alias = "SQT", description = "Show current quest targets", docs = "https://geckwiki.com/index.php?search=ShowQuestTargets", unimplemented, blocked = quests)]
struct ShowQuestTargets {}

/// Blocked 'MoveToQuestTarget' declaration for the quests subsystem. Move player to current quest target (optional param: target number).
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 343, name = "MoveToQuestTarget", alias = "movetoqt", description = "Move player to current quest target (optional param: target number).", docs = "https://geckwiki.com/index.php?search=MoveToQuestTarget", unimplemented, blocked = quests, parameters = [(1, 1, "Integer")])]
struct MoveToQuestTarget {}

/// Blocked 'PrintNPCDialog' declaration for the quests subsystem. Prints NPC dialog
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 344, name = "PrintNPCDialog", alias = "pdialog", description = "Prints NPC dialog", docs = "https://geckwiki.com/index.php?search=PrintNPCDialog", unimplemented, blocked = quests)]
struct PrintNPCDialog {}

/// Blocked 'StartAllQuests' declaration for the quests subsystem. Starts all quests
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 381, name = "StartAllQuests", alias = "saq", description = "Starts all quests", docs = "https://geckwiki.com/index.php?search=StartAllQuests", unimplemented, blocked = quests)]
struct StartAllQuests {}

/// Blocked 'CompleteAllQuestStages' declaration for the quests subsystem. Sets all quest stages
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 382, name = "CompleteAllQuestStages", alias = "caqs", description = "Sets all quest stages", docs = "https://geckwiki.com/index.php?search=CompleteAllQuestStages", unimplemented, blocked = quests)]
struct CompleteAllQuestStages {}

/// Blocked 'ResetDialogueFlags' declaration for the quests subsystem. Debug resets SayOnce, TalkedToPc, etc.
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 431, name = "ResetDialogueFlags", alias = "rdf", description = "Debug resets SayOnce, TalkedToPc, etc.", docs = "https://geckwiki.com/index.php?search=ResetDialogueFlags", unimplemented, blocked = quests)]
struct ResetDialogueFlags {}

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
