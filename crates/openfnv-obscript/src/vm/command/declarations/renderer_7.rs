//! Non-runnable `renderer` declarations (part 7).

use crate::ObscriptCommand;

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
