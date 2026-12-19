//! Non-runnable `renderer` declarations (part 5).

use crate::ObscriptCommand;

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
