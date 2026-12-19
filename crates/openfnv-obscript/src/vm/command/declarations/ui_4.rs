//! Non-runnable `ui` declarations (part 4).

use crate::ObscriptCommand;

/// Blocked 'ExitGame' declaration for the ui subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x1b5, name = "ExitGame", alias = "exit", docs = "https://geckwiki.com/index.php/ExitGame", unimplemented, blocked = ui)]
struct ExitGame {}

/// Blocked 'ShowWarning' declaration for the ui subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x1b9, name = "ShowWarning", docs = "https://geckwiki.com/index.php/ShowWarning", unimplemented, blocked = ui, parameters = [(0, 0, "String")])]
struct ShowWarning {}

/// Blocked 'OpenTeammateContainer' declaration for the ui subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x1c8, name = "OpenTeammateContainer", docs = "https://geckwiki.com/index.php/OpenTeammateContainer", owner, unimplemented, blocked = ui, parameters = [(1, 1, "Integer")])]
struct OpenTeammateContainer {}

/// Blocked 'ShowLockpickMenu' declaration for the ui subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x1d3, name = "ShowLockpickMenu", alias = "slpm", docs = "https://geckwiki.com/index.php/ShowLockpickMenu", unimplemented, blocked = ui, parameters = [(1, 1, "Integer")])]
struct ShowLockpickMenu {}

/// Blocked 'ShowTutorialMenu' declaration for the ui subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x1e3, name = "ShowTutorialMenu", docs = "https://geckwiki.com/index.php/ShowTutorialMenu", unimplemented, blocked = ui, parameters = [(49, 1, "Message")])]
struct ShowTutorialMenu {}

/// Blocked 'ShowSPECIALBookMenu' declaration for the ui subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x1e8, name = "ShowSPECIALBookMenu", alias = "ssbm", docs = "https://geckwiki.com/index.php/ShowSPECIALBookMenu", unimplemented, blocked = ui)]
struct ShowSPECIALBookMenu {}

/// Blocked 'GetMapMarkerVisible' declaration for the ui subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x1ec, name = "GetMapMarkerVisible", docs = "https://geckwiki.com/index.php/GetMapMarkerVisible", owner, unimplemented, blocked = ui)]
struct GetMapMarkerVisible {}

/// Blocked 'ShowSPECIALBookMenuParams' declaration for the ui subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x1ee, name = "ShowSPECIALBookMenuParams", alias = "ssbmp", docs = "https://geckwiki.com/index.php/ShowSPECIALBookMenuParams", unimplemented, blocked = ui, parameters = [(1, 0, "Integer")])]
struct ShowSPECIALBookMenuParams {}

/// Blocked 'ShowBarberMenu' declaration for the ui subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x1f1, name = "ShowBarberMenu", docs = "https://geckwiki.com/index.php/ShowBarberMenu", unimplemented, blocked = ui)]
struct ShowBarberMenu {}

/// Blocked 'ShowPlasticSurgeonMenu' declaration for the ui subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x1f2, name = "ShowPlasticSurgeonMenu", docs = "https://geckwiki.com/index.php/ShowPlasticSurgeonMenu", unimplemented, blocked = ui)]
struct ShowPlasticSurgeonMenu {}

/// Blocked 'ShowAllMapMarkers' declaration for the ui subsystem. Shows/hides map markers (1 shows, 0 hides)(1 travel(default), 0 no travel)(1 all, 0 all but hidden(default)).
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x1f8, name = "ShowAllMapMarkers", alias = "tmm", description = "Shows/hides map markers (1 shows, 0 hides)(1 travel(default), 0 no travel)(1 all, 0 all but hidden(default)).", docs = "https://geckwiki.com/index.php/ShowAllMapMarkers", unimplemented, blocked = ui, parameters = [(1, 0, "Integer"), (1, 1, "Integer"), (1, 1, "Integer")])]
struct ShowAllMapMarkers {}

/// Blocked 'ShowChargenMenuModValues' declaration for the ui subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x1f9, name = "ShowChargenMenuModValues", alias = "scgmod", docs = "https://geckwiki.com/index.php/ShowChargenMenuModValues", unimplemented, blocked = ui, parameters = [(1, 0, "Integer"), (1, 0, "Integer"), (1, 0, "Integer")])]
struct ShowChargenMenuModValues {}

/// Blocked 'SetLocationSpecificLoadScreensOnly' declaration for the ui subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x200, name = "SetLocationSpecificLoadScreensOnly", docs = "https://geckwiki.com/index.php/SetLocationSpecificLoadScreensOnly", unimplemented, blocked = ui, parameters = [(1, 0, "Integer")])]
struct SetLocationSpecificLoadScreensOnly {}

/// Blocked 'ResetPipboyManager' declaration for the ui subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x201, name = "ResetPipboyManager", docs = "https://geckwiki.com/index.php/ResetPipboyManager", unimplemented, blocked = ui)]
struct ResetPipboyManager {}

/// Blocked 'ForceSave' declaration for the ui subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x217, name = "ForceSave", docs = "https://geckwiki.com/index.php/ForceSave", unimplemented, blocked = ui)]
struct ForceSave {}

/// Blocked 'ForceTerminalBack' declaration for the ui subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x223, name = "ForceTerminalBack", docs = "https://geckwiki.com/index.php/ForceTerminalBack", unimplemented, blocked = ui)]
struct ForceTerminalBack {}
