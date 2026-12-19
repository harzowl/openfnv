//! Non-runnable `ai` declarations (part 2).

use crate::ObscriptCommand;

/// Blocked 'ForceGroupStrategy' declaration for the ai subsystem. Forces a combat group strategy
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 409, name = "ForceGroupStrategy", alias = "fgs", description = "Forces a combat group strategy", docs = "https://geckwiki.com/index.php?search=ForceGroupStrategy", owner, unimplemented, blocked = ai, parameters = [(0, 1, "String")])]
struct ForceGroupStrategy {}

/// Blocked 'GetDetected' declaration for the ai subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x02d, name = "GetDetected", docs = "https://geckwiki.com/index.php/GetDetected", owner, unimplemented, blocked = ai, parameters = [(6, 0, "Actor")])]
struct GetDetected {}

/// Blocked 'GetSleeping' declaration for the ai subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x031, name = "GetSleeping", docs = "https://geckwiki.com/index.php/GetSleeping", owner, unimplemented, blocked = ai)]
struct GetSleeping {}

/// Blocked 'Say' declaration for the ai subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x033, name = "Say", docs = "https://geckwiki.com/index.php/Say", owner, unimplemented, blocked = ai, parameters = [(13, 0, "Topic"), (1, 1, "Integer"), (25, 1, "Actor Base"), (1, 1, "Integer"), (1, 1, "Integer")])]
struct Say {}

/// Blocked 'SayTo' declaration for the ai subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x034, name = "SayTo", docs = "https://geckwiki.com/index.php/SayTo", owner, unimplemented, blocked = ai, parameters = [(6, 0, "Actor"), (13, 0, "Topic"), (1, 1, "Integer"), (1, 1, "Integer")])]
struct SayTo {}

/// Blocked 'GetAlarmed' declaration for the ai subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x03d, name = "GetAlarmed", docs = "https://geckwiki.com/index.php/GetAlarmed", owner, unimplemented, blocked = ai)]
struct GetAlarmed {}

/// Blocked 'GetShouldAttack' declaration for the ai subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x042, name = "GetShouldAttack", docs = "https://geckwiki.com/index.php/GetShouldAttack", owner, unimplemented, blocked = ai, parameters = [(6, 0, "Actor")])]
struct GetShouldAttack {}

/// Blocked 'StartConversation' declaration for the ai subsystem. Start a conversation [Bob.StartConversation Joe, SecretTopic]
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x056, name = "StartConversation", description = "Start a conversation [Bob.StartConversation Joe, SecretTopic]", docs = "https://geckwiki.com/index.php/StartConversation", owner, unimplemented, blocked = ai, parameters = [(4, 0, "TESObjectREFR"), (13, 1, "Topic"), (4, 1, "TESObjectREFR"), (4, 1, "TESObjectREFR"), (1, 1, "Integer"), (1, 1, "Integer")])]
struct StartConversation {}

/// Blocked 'SetAlert' declaration for the ai subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x05a, name = "SetAlert", docs = "https://geckwiki.com/index.php/SetAlert", owner, unimplemented, blocked = ai, parameters = [(1, 0, "Integer")])]
struct SetAlert {}

/// Blocked 'GetIsAlerted' declaration for the ai subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x05b, name = "GetIsAlerted", docs = "https://geckwiki.com/index.php/GetIsAlerted", owner, unimplemented, blocked = ai)]
struct GetIsAlerted {}

/// Blocked 'Look' declaration for the ai subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x05c, name = "Look", docs = "https://geckwiki.com/index.php/Look", owner, unimplemented, blocked = ai, parameters = [(4, 0, "ObjectReferenceID"), (1, 1, "Integer")])]
struct Look {}

/// Blocked 'StopLook' declaration for the ai subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x05d, name = "StopLook", docs = "https://geckwiki.com/index.php/StopLook", owner, unimplemented, blocked = ai)]
struct StopLook {}

/// Blocked 'EvaluatePackage' declaration for the ai subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x05e, name = "EvaluatePackage", alias = "evp", docs = "https://geckwiki.com/index.php/EvaluatePackage", owner, unimplemented, blocked = ai)]
struct EvaluatePackage {}

/// Blocked 'SendAssaultAlarm' declaration for the ai subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x05f, name = "SendAssaultAlarm", docs = "https://geckwiki.com/index.php/SendAssaultAlarm", unimplemented, blocked = ai, parameters = [(6, 1, "Actor"), (17, 1, "Faction")])]
struct SendAssaultAlarm {}

/// Blocked 'PickIdle' declaration for the ai subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x064, name = "PickIdle", docs = "https://geckwiki.com/index.php/PickIdle", owner, unimplemented, blocked = ai)]
struct PickIdle {}

/// Blocked 'CreateDetectionEvent' declaration for the ai subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x068, name = "CreateDetectionEvent", docs = "https://geckwiki.com/index.php/CreateDetectionEvent", owner, unimplemented, blocked = ai, parameters = [(4, 0, "TESObjectREFR"), (1, 0, "Integer"), (1, 1, "Integer")])]
struct CreateDetectionEvent {}
