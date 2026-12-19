//! Non-runnable `renderer` declarations (part 1).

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
