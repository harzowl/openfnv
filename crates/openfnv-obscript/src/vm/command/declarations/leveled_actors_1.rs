//! Non-runnable `leveled_actors` declarations (part 1).

use crate::ObscriptCommand;

/// Blocked 'GetIsClassDefault' declaration for the leveled_actors subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x0e4, name = "GetIsClassDefault", docs = "https://geckwiki.com/index.php/GetIsClassDefault", unimplemented, blocked = leveled_actors, parameters = [(16, 0, "Class")])]
struct GetIsClassDefault {}

/// Blocked 'GetClassDefaultMatch' declaration for the leveled_actors subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x0e5, name = "GetClassDefaultMatch", docs = "https://geckwiki.com/index.php/GetClassDefaultMatch", unimplemented, blocked = leveled_actors)]
struct GetClassDefaultMatch {}

/// Blocked 'SetActorFullName' declaration for the leveled_actors subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x11c, name = "SetActorFullName", docs = "https://geckwiki.com/index.php/SetActorFullName", owner, unimplemented, blocked = leveled_actors, parameters = [(49, 0, "Message")])]
struct SetActorFullName {}

/// Blocked 'PlaceLeveledActorAtMe' declaration for the leveled_actors subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x1d1, name = "PlaceLeveledActorAtMe", docs = "https://geckwiki.com/index.php/PlaceLeveledActorAtMe", unimplemented, blocked = leveled_actors, parameters = [(21, 0, "ObjectID"), (1, 1, "LevelModifier"), (47, 1, "ForcedZone")])]
struct PlaceLeveledActorAtMe {}

/// Blocked 'GetPlayerName' declaration for the leveled_actors subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x1e1, name = "GetPlayerName", docs = "https://geckwiki.com/index.php/GetPlayerName", unimplemented, blocked = leveled_actors)]
struct GetPlayerName {}

/// Blocked 'AddNPCToLeveledList' declaration for the leveled_actors subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x234, name = "AddNPCToLeveledList", docs = "https://geckwiki.com/index.php/AddNPCToLeveledList", unimplemented, blocked = leveled_actors, parameters = [(58, 0, "Leveled Character"), (56, 0, "NPC or Leveled Character"), (1, 0, "Level")])]
struct AddNPCToLeveledList {}

/// Blocked 'AddCreatureToLeveledList' declaration for the leveled_actors subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x235, name = "AddCreatureToLeveledList", docs = "https://geckwiki.com/index.php/AddCreatureToLeveledList", unimplemented, blocked = leveled_actors, parameters = [(59, 0, "Leveled Creature"), (57, 0, "Creature or Leveled Creature"), (1, 0, "Level")])]
struct AddCreatureToLeveledList {}
