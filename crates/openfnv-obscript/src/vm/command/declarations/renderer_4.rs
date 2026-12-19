//! Non-runnable `renderer` declarations (part 4).

use crate::ObscriptCommand;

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
