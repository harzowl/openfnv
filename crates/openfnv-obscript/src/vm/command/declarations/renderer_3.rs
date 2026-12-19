//! Non-runnable `renderer` declarations (part 3).

use crate::ObscriptCommand;

/// Blocked 'FreezeRenderAccumulation' declaration for the renderer subsystem. only re-render geometry visible during this frame
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 347, name = "FreezeRenderAccumulation", alias = "fra", description = "only re-render geometry visible during this frame", docs = "https://geckwiki.com/index.php?search=FreezeRenderAccumulation", unimplemented, blocked = renderer)]
struct FreezeRenderAccumulation {}

/// Blocked 'ToggleOcclusion' declaration for the renderer subsystem. toggle occlusion query for geometry
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 348, name = "ToggleOcclusion", alias = "tocc", description = "toggle occlusion query for geometry", docs = "https://geckwiki.com/index.php?search=ToggleOcclusion", unimplemented, blocked = renderer)]
struct ToggleOcclusion {}

/// Blocked 'SetTargetRefraction' declaration for the renderer subsystem. Sets the refractive value of the target
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 352, name = "SetTargetRefraction", alias = "str", description = "Sets the refractive value of the target", docs = "https://geckwiki.com/index.php?search=SetTargetRefraction", unimplemented, blocked = renderer, parameters = [(2, 0, "Float")])]
struct SetTargetRefraction {}

/// Blocked 'SetTargetRefractionFire' declaration for the renderer subsystem. Sets the refractive fire value of the target
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 353, name = "SetTargetRefractionFire", alias = "strf", description = "Sets the refractive fire value of the target", docs = "https://geckwiki.com/index.php?search=SetTargetRefractionFire", unimplemented, blocked = renderer, parameters = [(2, 0, "Float"), (1, 0, "Int")])]
struct SetTargetRefractionFire {}

/// Blocked 'ToggleRefractionDebug' declaration for the renderer subsystem. Toggles refraction debug render texture
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 354, name = "ToggleRefractionDebug", alias = "trd", description = "Toggles refraction debug render texture", docs = "https://geckwiki.com/index.php?search=ToggleRefractionDebug", unimplemented, blocked = renderer)]
struct ToggleRefractionDebug {}

/// Blocked 'ShowHeadTrackTarget' declaration for the renderer subsystem. Show the head track target if set from look function
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 356, name = "ShowHeadTrackTarget", alias = "SHeadT", description = "Show the head track target if set from look function", docs = "https://geckwiki.com/index.php?search=ShowHeadTrackTarget", owner, unimplemented, blocked = renderer)]
struct ShowHeadTrackTarget {}

/// Blocked 'SetSkyParam' declaration for the renderer subsystem. Sets various values for the sky
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 357, name = "SetSkyParam", alias = "SSP", description = "Sets various values for the sky", docs = "https://geckwiki.com/index.php?search=SetSkyParam", unimplemented, blocked = renderer, parameters = [(2, 0, "Float"), (2, 0, "Float")])]
struct SetSkyParam {}

/// Blocked 'SetHDRParam' declaration for the renderer subsystem. Sets various values for the HDR shader
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 358, name = "SetHDRParam", alias = "SHP", description = "Sets various values for the HDR shader", docs = "https://geckwiki.com/index.php?search=SetHDRParam", unimplemented, blocked = renderer, parameters = [(2, 0, "Float"), (2, 0, "Float"), (2, 0, "Float"), (2, 0, "Float"), (2, 0, "Float"), (2, 0, "Float")])]
struct SetHDRParam {}

/// Blocked 'ShowPivot' declaration for the renderer subsystem. Puts a temporary yellow plus at the pivot point of the selected reference.
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 359, name = "ShowPivot", alias = "SP", description = "Puts a temporary yellow plus at the pivot point of the selected reference.", docs = "https://geckwiki.com/index.php?search=ShowPivot", owner, unimplemented, blocked = renderer)]
struct ShowPivot {}

/// Blocked 'PrintHDRParam' declaration for the renderer subsystem. Prints current HDR settings.
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 360, name = "PrintHDRParam", alias = "PHP", description = "Prints current HDR settings.", docs = "https://geckwiki.com/index.php?search=PrintHDRParam", unimplemented, blocked = renderer)]
struct PrintHDRParam {}

/// Blocked 'ToggleHDRDebug' declaration for the renderer subsystem. Toggles HDR debug textures.
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 361, name = "ToggleHDRDebug", alias = "THD", description = "Toggles HDR debug textures.", docs = "https://geckwiki.com/index.php?search=ToggleHDRDebug", unimplemented, blocked = renderer)]
struct ToggleHDRDebug {}

/// Blocked 'SetDebugText' declaration for the renderer subsystem. Sets which debug text is shown.
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 366, name = "SetDebugText", alias = "sdt", description = "Sets which debug text is shown.", docs = "https://geckwiki.com/index.php?search=SetDebugText", unimplemented, blocked = renderer, parameters = [(0, 1, "String"), (1, 1, "Integer")])]
struct SetDebugText {}

/// Blocked 'ToggleLiteBrite' declaration for the renderer subsystem. Toggles lite brite render mode.
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 367, name = "ToggleLiteBrite", alias = "tlb", description = "Toggles lite brite render mode.", docs = "https://geckwiki.com/index.php?search=ToggleLiteBrite", unimplemented, blocked = renderer)]
struct ToggleLiteBrite {}

/// Blocked 'ToggleWaterSystem' declaration for the renderer subsystem. Toggles the water system
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 370, name = "ToggleWaterSystem", alias = "TWS", description = "Toggles the water system", docs = "https://geckwiki.com/index.php?search=ToggleWaterSystem", unimplemented, blocked = renderer)]
struct ToggleWaterSystem {}

/// Blocked 'ToggleWaterRadius' declaration for the renderer subsystem. Toggle water radius rendering.
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 371, name = "ToggleWaterRadius", alias = "TWR", description = "Toggle water radius rendering.", docs = "https://geckwiki.com/index.php?search=ToggleWaterRadius", unimplemented, blocked = renderer)]
struct ToggleWaterRadius {}

/// Blocked 'ModWaterShader' declaration for the renderer subsystem. Modifies water shader settings
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 375, name = "ModWaterShader", alias = "mws", description = "Modifies water shader settings", docs = "https://geckwiki.com/index.php?search=ModWaterShader", unimplemented, blocked = renderer, parameters = [(0, 0, "String"), (2, 1, "Float")])]
struct ModWaterShader {}
