//! Non-runnable `attachments` declarations (part 1).

use crate::ObscriptCommand;

/// Blocked 'Activate' declaration for the attachments subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x00d, name = "Activate", docs = "https://geckwiki.com/index.php/Activate", owner, unimplemented, blocked = attachments, parameters = [(4, 1, "ObjectReferenceID"), (1, 1, "Integer")])]
struct Activate {}

/// Blocked 'IsActionRef' declaration for the attachments subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x069, name = "IsActionRef", docs = "https://geckwiki.com/index.php/IsActionRef", owner, unimplemented, blocked = attachments, parameters = [(4, 0, "ObjectReferenceID")])]
struct IsActionRef {}

/// Blocked 'RemoveMe' declaration for the attachments subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x0a5, name = "RemoveMe", docs = "https://geckwiki.com/index.php/RemoveMe", owner, unimplemented, blocked = attachments, parameters = [(26, 1, "Container")])]
struct RemoveMe {}

/// Blocked 'DropMe' declaration for the attachments subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x0a6, name = "DropMe", docs = "https://geckwiki.com/index.php/DropMe", owner, unimplemented, blocked = attachments)]
struct DropMe {}

/// Blocked 'GetActionRef' declaration for the attachments subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x0cd, name = "GetActionRef", alias = "getAR", docs = "https://geckwiki.com/index.php/GetActionRef", owner, unimplemented, blocked = attachments)]
struct GetActionRef {}

/// Blocked 'GetLastPlayerAction' declaration for the attachments subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x16f, name = "GetLastPlayerAction", docs = "https://geckwiki.com/index.php/GetLastPlayerAction", unimplemented, blocked = attachments)]
struct GetLastPlayerAction {}

/// Blocked 'IsPlayerActionActive' declaration for the attachments subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x170, name = "IsPlayerActionActive", docs = "https://geckwiki.com/index.php/IsPlayerActionActive", unimplemented, blocked = attachments, parameters = [(1, 0, "Integer")])]
struct IsPlayerActionActive {}
