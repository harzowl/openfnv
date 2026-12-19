//! Non-runnable `crime` declarations (part 1).

use crate::ObscriptCommand;

/// Blocked 'GetCrimeKnown' declaration for the crime subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x077, name = "GetCrimeKnown", docs = "https://geckwiki.com/index.php/GetCrimeKnown", owner, unimplemented, blocked = crime, parameters = [(28, 0, "Crime Type"), (6, 0, "Criminal"), (6, 0, "Victim")])]
struct GetCrimeKnown {}

/// Blocked 'GetCrime' declaration for the crime subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x07a, name = "GetCrime", docs = "https://geckwiki.com/index.php/GetCrime", owner, unimplemented, blocked = crime, parameters = [(6, 0, "Actor"), (28, 1, "Crime Type")])]
struct GetCrime {}

/// Blocked 'IsPCAMurderer' declaration for the crime subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x0b0, name = "IsPCAMurderer", docs = "https://geckwiki.com/index.php/IsPCAMurderer", unimplemented, blocked = crime)]
struct IsPCAMurderer {}

/// Blocked 'ClearActorsFactionsPlayerEnemyFlag' declaration for the crime subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x1ca, name = "ClearActorsFactionsPlayerEnemyFlag", docs = "https://geckwiki.com/index.php/ClearActorsFactionsPlayerEnemyFlag", owner, unimplemented, blocked = crime)]
struct ClearActorsFactionsPlayerEnemyFlag {}

/// Blocked 'GetActorCrimePlayerEnemy' declaration for the crime subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x1cb, name = "GetActorCrimePlayerEnemy", docs = "https://geckwiki.com/index.php/GetActorCrimePlayerEnemy", owner, unimplemented, blocked = crime)]
struct GetActorCrimePlayerEnemy {}

/// Blocked 'GetActorFactionPlayerEnemy' declaration for the crime subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x1cc, name = "GetActorFactionPlayerEnemy", docs = "https://geckwiki.com/index.php/GetActorFactionPlayerEnemy", owner, unimplemented, blocked = crime)]
struct GetActorFactionPlayerEnemy {}
