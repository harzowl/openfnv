//! Non-runnable `renderer` declarations (part 2).

use crate::ObscriptCommand;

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
