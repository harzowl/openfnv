//! Non-runnable `quests` declarations (part 3).

use crate::ObscriptCommand;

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
