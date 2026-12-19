//! Blocked or non-runnable `renderer` console declarations.

use crate::ObscriptCommand;

/// Blocked 'ToggleCollisionGeometry' declaration for the renderer subsystem. Show collision geometry.
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 263, name = "ToggleCollisionGeometry", alias = "TCG", description = "Show collision geometry.", docs = "https://geckwiki.com/index.php?search=ToggleCollisionGeometry", unimplemented, blocked = renderer)]
struct ToggleCollisionGeometry {}

/// Blocked 'ToggleMaterialGeometry' declaration for the renderer subsystem. Show material geometry.
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 264, name = "ToggleMaterialGeometry", alias = "TMG", description = "Show material geometry.", docs = "https://geckwiki.com/index.php?search=ToggleMaterialGeometry", unimplemented, blocked = renderer)]
struct ToggleMaterialGeometry {}

/// Blocked 'ToggleBorders' declaration for the renderer subsystem. Show border lines for each cell.
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 265, name = "ToggleBorders", alias = "TB", description = "Show border lines for each cell.", docs = "https://geckwiki.com/index.php?search=ToggleBorders", unimplemented, blocked = renderer)]
struct ToggleBorders {}

/// Blocked 'ToggleSky' declaration for the renderer subsystem. Toggle sky rendering.
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 266, name = "ToggleSky", alias = "TS", description = "Toggle sky rendering.", docs = "https://geckwiki.com/index.php?search=ToggleSky", unimplemented, blocked = renderer)]
struct ToggleSky {}

/// Blocked 'ToggleLeaves' declaration for the renderer subsystem. Toggle leaf rendering.
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 267, name = "ToggleLeaves", alias = "TLV", description = "Toggle leaf rendering.", docs = "https://geckwiki.com/index.php?search=ToggleLeaves", unimplemented, blocked = renderer)]
struct ToggleLeaves {}

/// Blocked 'ToggleWireframe' declaration for the renderer subsystem. Show the world as wireframe.
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 268, name = "ToggleWireframe", alias = "TWF", description = "Show the world as wireframe.", docs = "https://geckwiki.com/index.php?search=ToggleWireframe", unimplemented, blocked = renderer)]
struct ToggleWireframe {}

/// Blocked 'ToggleDebugText' declaration for the renderer subsystem. Show debug numbers on the screen.
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 270, name = "ToggleDebugText", alias = "TDT", description = "Show debug numbers on the screen.", docs = "https://geckwiki.com/index.php?search=ToggleDebugText", unimplemented, blocked = renderer)]
struct ToggleDebugText {}

/// Blocked 'TogglePrimitives' declaration for the renderer subsystem. Toggle primitive rendering.
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 272, name = "TogglePrimitives", alias = "TPR", description = "Toggle primitive rendering.", docs = "https://geckwiki.com/index.php?search=TogglePrimitives", unimplemented, blocked = renderer)]
struct TogglePrimitives {}

/// Blocked 'ShowScenegraph' declaration for the renderer subsystem. Create a window with the full game scene graph or the scene graph of the selected reference.
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 273, name = "ShowScenegraph", alias = "SSG", description = "Create a window with the full game scene graph or the scene graph of the selected reference.", docs = "https://geckwiki.com/index.php?search=ShowScenegraph", unimplemented, blocked = renderer)]
struct ShowScenegraph {}

/// Blocked 'ShowScenegraph' declaration for the renderer subsystem. Create a window with the full game scene graph, open to the node corresponding to the selected reference (if any).
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 274, name = "ShowScenegraph", alias = "SFSG", description = "Create a window with the full game scene graph, open to the node corresponding to the selected reference (if any).", docs = "https://geckwiki.com/index.php?search=ShowScenegraph", unimplemented, blocked = renderer)]
struct ShowScenegraphSFSG {}

/// Blocked 'ToggleMagicStats' declaration for the renderer subsystem. Toggle magic stats display.
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 275, name = "ToggleMagicStats", alias = "TMS", description = "Toggle magic stats display.", docs = "https://geckwiki.com/index.php?search=ToggleMagicStats", unimplemented, blocked = renderer)]
struct ToggleMagicStats {}

/// Blocked 'ShowAnim' declaration for the renderer subsystem. Show Animation and Actor status.
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 276, name = "ShowAnim", alias = "SA", description = "Show Animation and Actor status.", docs = "https://geckwiki.com/index.php?search=ShowAnim", owner, unimplemented, blocked = renderer)]
struct ShowAnim {}

/// Blocked 'SetLightingPasses' declaration for the renderer subsystem. 4 (0/1) values. amb|diff|tex|spec ex: 1010
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 282, name = "SetLightingPasses", alias = "SLP", description = "4 (0/1) values. amb|diff|tex|spec ex: 1010", docs = "https://geckwiki.com/index.php?search=SetLightingPasses", unimplemented, blocked = renderer, parameters = [(0, 0, "String")])]
struct SetLightingPasses {}

/// Blocked 'ToggleLODLand' declaration for the renderer subsystem. Toggle distant LOD terrain.
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 283, name = "ToggleLODLand", alias = "TLL", description = "Toggle distant LOD terrain.", docs = "https://geckwiki.com/index.php?search=ToggleLODLand", unimplemented, blocked = renderer, parameters = [(0, 1, "String")])]
struct ToggleLODLand {}

/// Blocked 'SetLODObjectDistance' declaration for the renderer subsystem. Set object LOD distance.
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 284, name = "SetLODObjectDistance", alias = "SLOD", description = "Set object LOD distance.", docs = "https://geckwiki.com/index.php?search=SetLODObjectDistance", unimplemented, blocked = renderer, parameters = [(2, 0, "Float"), (2, 0, "Float")])]
struct SetLODObjectDistance {}

/// Blocked 'ToggleGrassUpdate' declaration for the renderer subsystem. Toggle grass updates.
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 290, name = "ToggleGrassUpdate", alias = "TGU", description = "Toggle grass updates.", docs = "https://geckwiki.com/index.php?search=ToggleGrassUpdate", unimplemented, blocked = renderer)]
struct ToggleGrassUpdate {}

/// Blocked 'SetFog' declaration for the renderer subsystem. 2 floats, start and end depths
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 298, name = "SetFog", description = "2 floats, start and end depths", docs = "https://geckwiki.com/index.php?search=SetFog", unimplemented, blocked = renderer, parameters = [(1, 0, "Integer"), (1, 0, "Integer")])]
struct SetFog {}

/// Blocked 'SetClipDist' declaration for the renderer subsystem. float, new clip distance
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 299, name = "SetClipDist", description = "float, new clip distance", docs = "https://geckwiki.com/index.php?search=SetClipDist", unimplemented, blocked = renderer, parameters = [(2, 0, "Float")])]
struct SetClipDist {}

/// Blocked 'ToggleShadowVolumes' declaration for the renderer subsystem. Toggle shadow volumes.
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 300, name = "ToggleShadowVolumes", alias = "TSV", description = "Toggle shadow volumes.", docs = "https://geckwiki.com/index.php?search=ToggleShadowVolumes", unimplemented, blocked = renderer)]
struct ToggleShadowVolumes {}

/// Blocked 'SetImageSpaceGlow' declaration for the renderer subsystem. Set image space glow parameters.
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 301, name = "SetImageSpaceGlow", alias = "SISG", description = "Set image space glow parameters.", docs = "https://geckwiki.com/index.php?search=SetImageSpaceGlow", unimplemented, blocked = renderer, parameters = [(1, 0, "Integer"), (2, 0, "Float"), (2, 0, "Float"), (2, 0, "Float")])]
struct SetImageSpaceGlow {}

/// Blocked 'ToggleCellNode' declaration for the renderer subsystem. Toggle 3D for a Cell child node: 0-Actor, 1-Marker, 2-Land, 3-Water, 4-Static, 5-Active
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 310, name = "ToggleCellNode", alias = "TCN", description = "Toggle 3D for a Cell child node: 0-Actor, 1-Marker, 2-Land, 3-Water, 4-Static, 5-Active", docs = "https://geckwiki.com/index.php?search=ToggleCellNode", unimplemented, blocked = renderer, parameters = [(1, 0, "Integer")])]
struct ToggleCellNode {}

/// Blocked 'ToggleTrees' declaration for the renderer subsystem. Turn trees on/off
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 311, name = "ToggleTrees", alias = "TT", description = "Turn trees on/off", docs = "https://geckwiki.com/index.php?search=ToggleTrees", unimplemented, blocked = renderer)]
struct ToggleTrees {}

/// Blocked 'RefreshShaders' declaration for the renderer subsystem. Reload HLSL shaders from disk
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 314, name = "RefreshShaders", alias = "RS", description = "Reload HLSL shaders from disk", docs = "https://geckwiki.com/index.php?search=RefreshShaders", unimplemented, blocked = renderer)]
struct RefreshShaders {}

/// Blocked 'DumpTexturePalette' declaration for the renderer subsystem. Dump texture palette contents to file param is sort type f-filename, s-size, c-count)
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 320, name = "DumpTexturePalette", alias = "DTP", description = "Dump texture palette contents to file\n param is sort type   f-filename, s-size, c-count)", docs = "https://geckwiki.com/index.php?search=DumpTexturePalette", unimplemented, blocked = renderer, parameters = [(0, 1, "String")])]
struct DumpTexturePalette {}

/// Blocked 'ToggleGrass' declaration for the renderer subsystem. Toggle grass display.
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 323, name = "ToggleGrass", alias = "TG", description = "Toggle grass display.", docs = "https://geckwiki.com/index.php?search=ToggleGrass", unimplemented, blocked = renderer)]
struct ToggleGrass {}

/// Blocked 'AddFaceAnimNote' declaration for the renderer subsystem. Add a face animation note.
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 324, name = "AddFaceAnimNote", alias = "AFAN", description = "Add a face animation note.", docs = "https://geckwiki.com/index.php?search=AddFaceAnimNote", owner, unimplemented, blocked = renderer, parameters = [(0, 0, "String")])]
struct AddFaceAnimNote {}

/// Blocked 'ToggleEmotions' declaration for the renderer subsystem. Toggle NPC facial emotions.
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 326, name = "ToggleEmotions", alias = "temo", description = "Toggle NPC facial emotions.", docs = "https://geckwiki.com/index.php?search=ToggleEmotions", unimplemented, blocked = renderer)]
struct ToggleEmotions {}

/// Blocked 'AddDecal' declaration for the renderer subsystem. Add a decal.
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 327, name = "AddDecal", description = "Add a decal.", docs = "https://geckwiki.com/index.php?search=AddDecal", unimplemented, blocked = renderer)]
struct AddDecal {}

/// Blocked 'HairTint' declaration for the renderer subsystem. 3 ints, RGB
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 332, name = "HairTint", description = "3 ints, RGB", docs = "https://geckwiki.com/index.php?search=HairTint", unimplemented, blocked = renderer, parameters = [(1, 0, "Integer"), (1, 0, "Integer"), (1, 0, "Integer")])]
struct HairTint {}

/// Blocked 'ReloadCurrentClimate' declaration for the renderer subsystem. Reloads values from the current climate
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 339, name = "ReloadCurrentClimate", alias = "rcc", description = "Reloads values from the current climate", docs = "https://geckwiki.com/index.php?search=ReloadCurrentClimate", unimplemented, blocked = renderer)]
struct ReloadCurrentClimate {}

/// Blocked 'ReloadCurrentWeather' declaration for the renderer subsystem. Reloads values from the current weather
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 340, name = "ReloadCurrentWeather", alias = "rcw", description = "Reloads values from the current weather", docs = "https://geckwiki.com/index.php?search=ReloadCurrentWeather", unimplemented, blocked = renderer)]
struct ReloadCurrentWeather {}

/// Blocked 'ShowRenderPasses' declaration for the renderer subsystem. display render passes for the next frame
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 346, name = "ShowRenderPasses", alias = "srp", description = "display render passes for the next frame", docs = "https://geckwiki.com/index.php?search=ShowRenderPasses", unimplemented, blocked = renderer)]
struct ShowRenderPasses {}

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

/// Blocked 'WaterShallowColor' declaration for the renderer subsystem. Modifies water shallow color
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 376, name = "WaterShallowColor", alias = "shallow", description = "Modifies water shallow color", docs = "https://geckwiki.com/index.php?search=WaterShallowColor", unimplemented, blocked = renderer, parameters = [(1, 0, "Integer"), (1, 0, "Integer"), (1, 0, "Integer")])]
struct WaterShallowColor {}

/// Blocked 'WaterDeepColor' declaration for the renderer subsystem. Modifies water deep color
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 377, name = "WaterDeepColor", alias = "deep", description = "Modifies water deep color", docs = "https://geckwiki.com/index.php?search=WaterDeepColor", unimplemented, blocked = renderer, parameters = [(1, 0, "Integer"), (1, 0, "Integer"), (1, 0, "Integer")])]
struct WaterDeepColor {}

/// Blocked 'WaterReflectionColor' declaration for the renderer subsystem. Modifies water reflection color
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 378, name = "WaterReflectionColor", alias = "refl", description = "Modifies water reflection color", docs = "https://geckwiki.com/index.php?search=WaterReflectionColor", unimplemented, blocked = renderer, parameters = [(1, 0, "Integer"), (1, 0, "Integer"), (1, 0, "Integer")])]
struct WaterReflectionColor {}

/// Blocked 'SetGamma' declaration for the renderer subsystem. Sets new gamma ramp.
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 386, name = "SetGamma", alias = "sg", description = "Sets new gamma ramp.", docs = "https://geckwiki.com/index.php?search=SetGamma", unimplemented, blocked = renderer, parameters = [(2, 0, "Float")])]
struct SetGamma {}

/// Blocked 'ClearAdaptedLight' declaration for the renderer subsystem. Clears the HDR adapted light texture
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 388, name = "ClearAdaptedLight", alias = "cal", description = "Clears the HDR adapted light texture", docs = "https://geckwiki.com/index.php?search=ClearAdaptedLight", unimplemented, blocked = renderer)]
struct ClearAdaptedLight {}

/// Blocked 'ToggleCastShadows' declaration for the renderer subsystem. Toggle shadow casting.
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 389, name = "ToggleCastShadows", alias = "tsh", description = "Toggle shadow casting.", docs = "https://geckwiki.com/index.php?search=ToggleCastShadows", unimplemented, blocked = renderer, parameters = [(1, 0, "Integer")])]
struct ToggleCastShadows {}

/// Blocked 'SetTreeMipmapBias' declaration for the renderer subsystem. Set mipmap LOD bias values for tree billboards.
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 392, name = "SetTreeMipmapBias", alias = "stmb", description = "Set mipmap LOD bias values for tree billboards.", docs = "https://geckwiki.com/index.php?search=SetTreeMipmapBias", unimplemented, blocked = renderer, parameters = [(2, 1, "Float"), (2, 1, "Float")])]
struct SetTreeMipmapBias {}

/// Blocked 'SetMaxAniso' declaration for the renderer subsystem. Sets Depth of Field focal distance
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 399, name = "SetMaxAniso", description = "Sets Depth of Field focal distance", docs = "https://geckwiki.com/index.php?search=SetMaxAniso", unimplemented, blocked = renderer, parameters = [(2, 0, "Float")])]
struct SetMaxAniso {}

/// Blocked 'SetDepthOfFieldRange' declaration for the renderer subsystem. Sets Depth of Field range
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 400, name = "SetDepthOfFieldRange", alias = "sdofr", description = "Sets Depth of Field range", docs = "https://geckwiki.com/index.php?search=SetDepthOfFieldRange", unimplemented, blocked = renderer, parameters = [(2, 0, "Float")])]
struct SetDepthOfFieldRange {}

/// Blocked 'SetTargetDOF' declaration for the renderer subsystem. Sets the depth of field based on the target
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 401, name = "SetTargetDOF", alias = "stdof", description = "Sets the depth of field based on the target", docs = "https://geckwiki.com/index.php?search=SetTargetDOF", unimplemented, blocked = renderer)]
struct SetTargetDOF {}

/// Blocked 'ToggleFullScreenMotionBlur' declaration for the renderer subsystem. Toggles Full screen motion blur
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 402, name = "ToggleFullScreenMotionBlur", alias = "tfsmb", description = "Toggles Full screen motion blur", docs = "https://geckwiki.com/index.php?search=ToggleFullScreenMotionBlur", unimplemented, blocked = renderer)]
struct ToggleFullScreenMotionBlur {}

/// Blocked 'SetMotionBlur' declaration for the renderer subsystem. Set the motion blur params
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 403, name = "SetMotionBlur", alias = "smb", description = "Set the motion blur params", docs = "https://geckwiki.com/index.php?search=SetMotionBlur", unimplemented, blocked = renderer, parameters = [(2, 0, "Float")])]
struct SetMotionBlur {}

/// Blocked 'ToggleDebugDecal' declaration for the renderer subsystem. Toggle debug displays for decal creation : 0-Wireframe, 1-Solid, 2-Occlusion Query, 3-Transform
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 413, name = "ToggleDebugDecal", alias = "TDD", description = "Toggle debug displays for decal creation : 0-Wireframe, 1-Solid, 2-Occlusion Query, 3-Transform", docs = "https://geckwiki.com/index.php?search=ToggleDebugDecal", unimplemented, blocked = renderer, parameters = [(1, 0, "Integer")])]
struct ToggleDebugDecal {}

/// Blocked 'ToggleDecalRendering' declaration for the renderer subsystem. Toggle decal rendering
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 414, name = "ToggleDecalRendering", alias = "TDR", description = "Toggle decal rendering", docs = "https://geckwiki.com/index.php?search=ToggleDecalRendering", unimplemented, blocked = renderer)]
struct ToggleDecalRendering {}

/// Blocked 'SetImageSpaceModifiersEnable' declaration for the renderer subsystem. Set imagespace modifiers enable: 0-Off, 1-On
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 415, name = "SetImageSpaceModifiersEnable", alias = "sisme", description = "Set imagespace modifiers enable: 0-Off, 1-On", docs = "https://geckwiki.com/index.php?search=SetImageSpaceModifiersEnable", unimplemented, blocked = renderer, parameters = [(1, 0, "Integer")])]
struct SetImageSpaceModifiersEnable {}

/// Blocked 'ToggleTestLight' declaration for the renderer subsystem. Toggle test light (radius, magnitude).
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 418, name = "ToggleTestLight", alias = "TTL", description = "Toggle test light (radius, magnitude).", docs = "https://geckwiki.com/index.php?search=ToggleTestLight", unimplemented, blocked = renderer, parameters = [(2, 1, "Float"), (2, 1, "Float")])]
struct ToggleTestLight {}

/// Blocked 'PlaceLocationMarker' declaration for the renderer subsystem. PlaceLocationMarker x y z (optional name) (optional color )
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 419, name = "PlaceLocationMarker", alias = "plm", description = "PlaceLocationMarker x y z (optional name) (optional color )", docs = "https://geckwiki.com/index.php?search=PlaceLocationMarker", unimplemented, blocked = renderer, parameters = [(2, 0, "X"), (2, 0, "Y"), (2, 0, "Z"), (0, 1, "Name"), (1, 1, "Color")])]
struct PlaceLocationMarker {}

/// Blocked 'ClearLocationMarkers' declaration for the renderer subsystem. Clear location markers.
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 420, name = "ClearLocationMarkers", alias = "clm", description = "Clear location markers.", docs = "https://geckwiki.com/index.php?search=ClearLocationMarkers", unimplemented, blocked = renderer)]
struct ClearLocationMarkers {}

/// Blocked 'ToggleMultiboundCheck' declaration for the renderer subsystem. Toggle all Multibound check functionality
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 421, name = "ToggleMultiboundCheck", alias = "mbc", description = "Toggle all Multibound check functionality", docs = "https://geckwiki.com/index.php?search=ToggleMultiboundCheck", unimplemented, blocked = renderer)]
struct ToggleMultiboundCheck {}

/// Blocked 'AddOcclusionPlane' declaration for the renderer subsystem. Add Occlusion plane (x size, y size).
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 425, name = "AddOcclusionPlane", alias = "AOP", description = "Add Occlusion plane (x size, y size).", docs = "https://geckwiki.com/index.php?search=AddOcclusionPlane", unimplemented, blocked = renderer, parameters = [(2, 1, "Float"), (2, 1, "Float")])]
struct AddOcclusionPlane {}

/// Blocked 'SetGlobalRadialBlur' declaration for the renderer subsystem. Set parameters for the global radial blur
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 426, name = "SetGlobalRadialBlur", alias = "sgrb", description = "Set parameters for the global radial blur", docs = "https://geckwiki.com/index.php?search=SetGlobalRadialBlur", unimplemented, blocked = renderer, parameters = [(2, 0, "Float"), (2, 0, "Float"), (2, 0, "Float"), (2, 0, "Float"), (2, 0, "Float")])]
struct SetGlobalRadialBlur {}

/// Blocked 'ClearScreenBlood' declaration for the renderer subsystem. Clear screen blood
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 429, name = "ClearScreenBlood", alias = "csb", description = "Clear screen blood", docs = "https://geckwiki.com/index.php?search=ClearScreenBlood", unimplemented, blocked = renderer)]
struct ClearScreenBlood {}

/// Blocked 'ScreenBloodTest' declaration for the renderer subsystem. Toggle screen blood debugging
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 430, name = "ScreenBloodTest", alias = "tsbTEST", description = "Toggle screen blood debugging", docs = "https://geckwiki.com/index.php?search=ScreenBloodTest", unimplemented, blocked = renderer)]
struct ScreenBloodTest {}

/// Blocked 'ToggleBoundVisGeom' declaration for the renderer subsystem. Toggles bound visualization for a ref
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 435, name = "ToggleBoundVisGeom", alias = "tbvg", description = "Toggles bound visualization for a ref", docs = "https://geckwiki.com/index.php?search=ToggleBoundVisGeom", unimplemented, blocked = renderer)]
struct ToggleBoundVisGeom {}

/// Blocked 'SetTargetFalloff' declaration for the renderer subsystem. Sets the falloff of the target
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 441, name = "SetTargetFalloff", alias = "stfo", description = "Sets the falloff of the target", docs = "https://geckwiki.com/index.php?search=SetTargetFalloff", unimplemented, blocked = renderer, parameters = [(2, 1, "Float"), (2, 1, "Float"), (2, 1, "Float"), (2, 1, "Float")])]
struct SetTargetFalloff {}

/// Blocked 'DrawSkeleton' declaration for the renderer subsystem. Enables skeleton drawing
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 444, name = "DrawSkeleton", alias = "das", description = "Enables skeleton drawing", docs = "https://geckwiki.com/index.php?search=DrawSkeleton", unimplemented, blocked = renderer, parameters = [(1, 0, "Integer"), (1, 0, "Integer"), (1, 0, "Integer")])]
struct DrawSkeleton {}

/// Blocked 'ToggleEOFImageSpace' declaration for the renderer subsystem. Toggles end of frame imagespace effects
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 445, name = "ToggleEOFImageSpace", alias = "teofis", description = "Toggles end of frame imagespace effects", docs = "https://geckwiki.com/index.php?search=ToggleEOFImageSpace", unimplemented, blocked = renderer)]
struct ToggleEOFImageSpace {}

/// Blocked 'ToggleDepthBias' declaration for the renderer subsystem. toggles depth bias for decals on or off
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 449, name = "ToggleDepthBias", alias = "tdb", description = "toggles depth bias for decals on or off", docs = "https://geckwiki.com/index.php?search=ToggleDepthBias", unimplemented, blocked = renderer)]
struct ToggleDepthBias {}

/// Blocked 'ModifyFaceGen' declaration for the renderer subsystem. Modify FaceGen Functionality
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 452, name = "ModifyFaceGen", alias = "mfg", description = "Modify FaceGen Functionality", docs = "https://geckwiki.com/index.php?search=ModifyFaceGen", unimplemented, blocked = renderer, parameters = [(0, 0, "String"), (1, 1, "Integer"), (1, 1, "Integer")])]
struct ModifyFaceGen {}

/// Blocked 'SetEmitterParticleMax' declaration for the renderer subsystem. Sets the maximum number of particles emitted by a non-master particle system emitter
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 454, name = "SetEmitterParticleMax", description = "Sets the maximum number of particles emitted by a non-master particle system emitter", docs = "https://geckwiki.com/index.php?search=SetEmitterParticleMax", unimplemented, blocked = renderer, parameters = [(1, 0, "Integer")])]
struct SetEmitterParticleMax {}

/// Blocked 'SetMPSParticleMax' declaration for the renderer subsystem. Sets the maximum number of particles emitted by master particle system emitter set
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 455, name = "SetMPSParticleMax", description = "Sets the maximum number of particles emitted by master particle system emitter set", docs = "https://geckwiki.com/index.php?search=SetMPSParticleMax", unimplemented, blocked = renderer, parameters = [(1, 0, "Integer")])]
struct SetMPSParticleMax {}

/// Blocked 'EvalActorTextures' declaration for the renderer subsystem. Evaluate actor textures.
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 458, name = "EvalActorTextures", alias = "EAT", description = "Evaluate actor textures.", docs = "https://geckwiki.com/index.php?search=EvalActorTextures", unimplemented, blocked = renderer)]
struct EvalActorTextures {}
