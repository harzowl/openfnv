//! Non-runnable `renderer` declarations (part 8).

use crate::ObscriptCommand;

/// Blocked 'MatchRace' declaration for the renderer subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x1e5, name = "MatchRace", docs = "https://geckwiki.com/index.php/MatchRace", owner, unimplemented, blocked = renderer, parameters = [(6, 0, "Actor")])]
struct MatchRace {}

/// Blocked 'SetPCYoung' declaration for the renderer subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x1e6, name = "SetPCYoung", docs = "https://geckwiki.com/index.php/SetPCYoung", unimplemented, blocked = renderer, parameters = [(1, 0, "Integer")])]
struct SetPCYoung {}

/// Blocked 'SexChange' declaration for the renderer subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x1e7, name = "SexChange", docs = "https://geckwiki.com/index.php/SexChange", unimplemented, blocked = renderer, parameters = [(18, 1, "Sex"), (1, 1, "Integer")])]
struct SexChange {}

/// Blocked 'TriggerLODApocalypse' declaration for the renderer subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x1f3, name = "TriggerLODApocalypse", docs = "https://geckwiki.com/index.php/TriggerLODApocalypse", unimplemented, blocked = renderer)]
struct TriggerLODApocalypse {}

/// Blocked 'SetPCToddler' declaration for the renderer subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x202, name = "SetPCToddler", docs = "https://geckwiki.com/index.php/SetPCToddler", unimplemented, blocked = renderer, parameters = [(1, 0, "Integer")])]
struct SetPCToddler {}

/// Blocked 'HasLoaded3D' declaration for the renderer subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x22e, name = "HasLoaded3D", docs = "https://geckwiki.com/index.php/HasLoaded3D", unimplemented, blocked = renderer)]
struct HasLoaded3D {}

/// Blocked 'IsImageSpaceActive' declaration for the renderer subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x232, name = "IsImageSpaceActive", docs = "https://geckwiki.com/index.php/IsImageSpaceActive", unimplemented, blocked = renderer, parameters = [(42, 0, "Imagespace Modifier ID")])]
struct IsImageSpaceActive {}

/// Blocked 'TriggerScreenSplatter' declaration for the renderer subsystem. Trigger screen splatter
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x240, name = "TriggerScreenSplatter", alias = "tssp", description = "Trigger screen splatter", docs = "https://geckwiki.com/index.php/TriggerScreenSplatter", unimplemented, blocked = renderer, parameters = [(1, 0, "Integer"), (2, 0, "Float"), (2, 0, "Float"), (2, 0, "Float")])]
struct TriggerScreenSplatter {}

/// Blocked 'ClearScreenSplatter' declaration for the renderer subsystem. Clear screen splatter
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x241, name = "ClearScreenSplatter", alias = "cssp", description = "Clear screen splatter", docs = "https://geckwiki.com/index.php/ClearScreenSplatter", unimplemented, blocked = renderer)]
struct ClearScreenSplatter {}

/// Blocked 'SetScreenSplatterTexture' declaration for the renderer subsystem. Set screen splatter texture
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x242, name = "SetScreenSplatterTexture", alias = "sspt", description = "Set screen splatter texture", docs = "https://geckwiki.com/index.php/SetScreenSplatterTexture", unimplemented, blocked = renderer, parameters = [(0, 0, "String"), (1, 0, "Int")])]
struct SetScreenSplatterTexture {}

/// Blocked 'SetScreenSplatterFade' declaration for the renderer subsystem. Set screen splatter fade time
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x243, name = "SetScreenSplatterFade", alias = "sspf", description = "Set screen splatter fade time", docs = "https://geckwiki.com/index.php/SetScreenSplatterFade", unimplemented, blocked = renderer, parameters = [(2, 0, "Float"), (1, 0, "Int")])]
struct SetScreenSplatterFade {}

/// Blocked 'SetCameraFOV' declaration for the renderer subsystem. Change the camera's field of view (in deg): default 75
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x246, name = "SetCameraFOV", alias = "FOV", description = "Change the camera's field of view (in deg): default 75", docs = "https://geckwiki.com/index.php/SetCameraFOV", unimplemented, blocked = renderer, parameters = [(2, 1, "Float"), (2, 1, "Float")])]
struct SetCameraFOV {}

/// Blocked 'SetSecuritronExpression' declaration for the renderer subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x248, name = "SetSecuritronExpression", alias = "setsecexp", docs = "https://geckwiki.com/index.php/SetSecuritronExpression", unimplemented, blocked = renderer, parameters = [(4, 0, "ObjectReferenceID"), (0, 0, "String"), (0, 0, "String")])]
struct SetSecuritronExpression {}

/// Blocked 'MoveToMarkerWithFade' declaration for the renderer subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x24f, name = "MoveToMarkerWithFade", alias = "MoveToFade", docs = "https://geckwiki.com/index.php/MoveToMarkerWithFade", owner, unimplemented, blocked = renderer, parameters = [(4, 0, "ObjectReferenceID"), (2, 1, "Float"), (2, 1, "Float"), (2, 1, "Float")])]
struct MoveToMarkerWithFade {}

/// Blocked 'SwapTextureOnRef' declaration for the renderer subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x269, name = "SwapTextureOnRef", alias = "SwapTexture", docs = "https://geckwiki.com/index.php/SwapTextureOnRef", unimplemented, blocked = renderer, parameters = [(4, 0, "ObjectReferenceID"), (0, 0, "String"), (0, 0, "String")])]
struct SwapTextureOnRef {}
