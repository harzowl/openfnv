//! Blocked or non-runnable `renderer` script declarations.

use crate::ObscriptCommand;

/// Blocked 'PlayGroup' declaration for the renderer subsystem. IE: PlayGroup SEQNAME 1
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x013, name = "PlayGroup", description = "IE: PlayGroup SEQNAME 1", docs = "https://geckwiki.com/index.php/PlayGroup", owner, unimplemented, blocked = renderer, parameters = [(10, 0, "Animation Group"), (1, 0, "Flags")])]
struct PlayGroup {}

/// Blocked 'LoopGroup' declaration for the renderer subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x014, name = "LoopGroup", docs = "https://geckwiki.com/index.php/LoopGroup", owner, unimplemented, blocked = renderer, parameters = [(10, 0, "Animation Group"), (1, 0, "Integer"), (1, 0, "Flags")])]
struct LoopGroup {}

/// Blocked 'SkipAnim' declaration for the renderer subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x015, name = "SkipAnim", docs = "https://geckwiki.com/index.php/SkipAnim", owner, unimplemented, blocked = renderer)]
struct SkipAnim {}

/// Blocked 'IsTorchOut' declaration for the renderer subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x066, name = "IsTorchOut", docs = "https://geckwiki.com/index.php/IsTorchOut", owner, unimplemented, blocked = renderer)]
struct IsTorchOut {}

/// Blocked 'IsShieldOut' declaration for the renderer subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x067, name = "IsShieldOut", docs = "https://geckwiki.com/index.php/IsShieldOut", owner, unimplemented, blocked = renderer)]
struct IsShieldOut {}

/// Blocked 'IsFacingUp' declaration for the renderer subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x06a, name = "IsFacingUp", docs = "https://geckwiki.com/index.php/IsFacingUp", owner, unimplemented, blocked = renderer)]
struct IsFacingUp {}

/// Blocked 'GetWindSpeed' declaration for the renderer subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x093, name = "GetWindSpeed", docs = "https://geckwiki.com/index.php/GetWindSpeed", unimplemented, blocked = renderer)]
struct GetWindSpeed {}

/// Blocked 'CanHaveFlames' declaration for the renderer subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x099, name = "CanHaveFlames", docs = "https://geckwiki.com/index.php/CanHaveFlames", owner, unimplemented, blocked = renderer)]
struct CanHaveFlames {}

/// Blocked 'HasFlames' declaration for the renderer subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x09a, name = "HasFlames", docs = "https://geckwiki.com/index.php/HasFlames", owner, unimplemented, blocked = renderer)]
struct HasFlames {}

/// Blocked 'AddFlames' declaration for the renderer subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x09b, name = "AddFlames", docs = "https://geckwiki.com/index.php/AddFlames", owner, unimplemented, blocked = renderer)]
struct AddFlames {}

/// Blocked 'RemoveFlames' declaration for the renderer subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x09c, name = "RemoveFlames", docs = "https://geckwiki.com/index.php/RemoveFlames", owner, unimplemented, blocked = renderer)]
struct RemoveFlames {}

/// Blocked 'GetAnimAction' declaration for the renderer subsystem. Return the actors current anim action.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x0db, name = "GetAnimAction", description = "Return the actors current anim action.", docs = "https://geckwiki.com/index.php/GetAnimAction", owner, unimplemented, blocked = renderer)]
struct GetAnimAction {}

/// Blocked 'IsTimePassing' declaration for the renderer subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x109, name = "IsTimePassing", docs = "https://geckwiki.com/index.php/IsTimePassing", unimplemented, blocked = renderer)]
struct IsTimePassing {}

/// Blocked 'IsPleasant' declaration for the renderer subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x10a, name = "IsPleasant", docs = "https://geckwiki.com/index.php/IsPleasant", unimplemented, blocked = renderer)]
struct IsPleasant {}

/// Blocked 'IsCloudy' declaration for the renderer subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x10b, name = "IsCloudy", docs = "https://geckwiki.com/index.php/IsCloudy", unimplemented, blocked = renderer)]
struct IsCloudy {}

/// Blocked 'PlayBink' declaration for the renderer subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x114, name = "PlayBink", docs = "https://geckwiki.com/index.php/PlayBink", unimplemented, blocked = renderer, parameters = [(0, 0, "String"), (1, 1, "Integer"), (1, 1, "Integer"), (1, 1, "Integer"), (1, 1, "Integer")])]
struct PlayBink {}

/// Blocked 'IsLeftUp' declaration for the renderer subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x11d, name = "IsLeftUp", docs = "https://geckwiki.com/index.php/IsLeftUp", owner, unimplemented, blocked = renderer)]
struct IsLeftUp {}

/// Blocked 'ResetInterior' declaration for the renderer subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x127, name = "ResetInterior", docs = "https://geckwiki.com/index.php/ResetInterior", unimplemented, blocked = renderer, parameters = [(9, 0, "Cell")])]
struct ResetInterior {}

/// Blocked 'IsAnimPlaying' declaration for the renderer subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x128, name = "IsAnimPlaying", docs = "https://geckwiki.com/index.php/IsAnimPlaying", owner, unimplemented, blocked = renderer, parameters = [(10, 1, "Animation Group")])]
struct IsAnimPlaying {}

/// Blocked 'SetActorAlpha' declaration for the renderer subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x129, name = "SetActorAlpha", alias = "SAA", docs = "https://geckwiki.com/index.php/SetActorAlpha", owner, unimplemented, blocked = renderer, parameters = [(2, 0, "Float")])]
struct SetActorAlpha {}

/// Blocked 'IsActorUsingATorch' declaration for the renderer subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x132, name = "IsActorUsingATorch", docs = "https://geckwiki.com/index.php/IsActorUsingATorch", owner, unimplemented, blocked = renderer)]
struct IsActorUsingATorch {}

/// Blocked 'TriggerHitShader' declaration for the renderer subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x144, name = "TriggerHitShader", alias = "ths", docs = "https://geckwiki.com/index.php/TriggerHitShader", unimplemented, blocked = renderer, parameters = [(2, 1, "Float")])]
struct TriggerHitShader {}

/// Blocked 'Reset3DState' declaration for the renderer subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x146, name = "Reset3DState", docs = "https://geckwiki.com/index.php/Reset3DState", unimplemented, blocked = renderer)]
struct Reset3DState {}

/// Blocked 'SetActorRefraction' declaration for the renderer subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x154, name = "SetActorRefraction", alias = "sar", docs = "https://geckwiki.com/index.php/SetActorRefraction", owner, unimplemented, blocked = renderer, parameters = [(2, 0, "Float")])]
struct SetActorRefraction {}

/// Blocked 'PurgeCellBuffers' declaration for the renderer subsystem. Forcibly unloads all unattached cells in cell buffers.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x189, name = "PurgeCellBuffers", alias = "pcb", description = "Forcibly unloads all unattached cells in cell buffers.", docs = "https://geckwiki.com/index.php/PurgeCellBuffers", unimplemented, blocked = renderer)]
struct PurgeCellBuffers {}

/// Blocked 'ApplyImageSpaceModifier' declaration for the renderer subsystem. Adds an imagespace modifier to the active list
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x191, name = "ApplyImageSpaceModifier", alias = "imod", description = "Adds an imagespace modifier to the active list", docs = "https://geckwiki.com/index.php/ApplyImageSpaceModifier", unimplemented, blocked = renderer, parameters = [(42, 0, "Imagespace Modifier ID"), (2, 1, "Float")])]
struct ApplyImageSpaceModifier {}

/// Blocked 'RemoveImageSpaceModifier' declaration for the renderer subsystem. Removes an imagespace modifier from the active list
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x192, name = "RemoveImageSpaceModifier", alias = "rimod", description = "Removes an imagespace modifier from the active list", docs = "https://geckwiki.com/index.php/RemoveImageSpaceModifier", unimplemented, blocked = renderer, parameters = [(42, 0, "Imagespace Modifier ID"), (2, 1, "Float")])]
struct RemoveImageSpaceModifier {}

/// Blocked 'SetCellImageSpace' declaration for the renderer subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x196, name = "SetCellImageSpace", docs = "https://geckwiki.com/index.php/SetCellImageSpace", unimplemented, blocked = renderer, parameters = [(9, 0, "Cell"), (43, 0, "ImageSpace")])]
struct SetCellImageSpace {}

/// Blocked 'ToggleMotionBlur' declaration for the renderer subsystem. Toggle Motion Blur for the selected reference
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x19e, name = "ToggleMotionBlur", alias = "tmb", description = "Toggle Motion Blur for the selected reference", docs = "https://geckwiki.com/index.php/ToggleMotionBlur", unimplemented, blocked = renderer)]
struct ToggleMotionBlur {}

/// Blocked 'SetImageSpace' declaration for the renderer subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x1a6, name = "SetImageSpace", docs = "https://geckwiki.com/index.php/SetImageSpace", unimplemented, blocked = renderer, parameters = [(43, 1, "ImageSpace")])]
struct SetImageSpace {}

/// Blocked 'MatchFaceGeometry' declaration for the renderer subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x1df, name = "MatchFaceGeometry", docs = "https://geckwiki.com/index.php/MatchFaceGeometry", owner, unimplemented, blocked = renderer, parameters = [(6, 0, "Actor"), (1, 0, "Value")])]
struct MatchFaceGeometry {}

/// Blocked 'AgeRace' declaration for the renderer subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x1e4, name = "AgeRace", docs = "https://geckwiki.com/index.php/AgeRace", owner, unimplemented, blocked = renderer, parameters = [(1, 0, "Integer")])]
struct AgeRace {}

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
