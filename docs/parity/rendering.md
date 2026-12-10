# Rendering

Research ticket #174. A hypothesis map of the original rendering path: scene-graph semantics, NIF materials, the Direct3D 9 shader path, Bethesda shader features, image spaces, decals, particles, shadows, SpeedTree, FaceGen, water, sky, LOD, post-processing, and the tolerances a visual-parity claim needs.

The local decompilation is an information aid for finding how something was done, not authority. Its codebase cleanliness and structure can be inaccurate or assumed. This page uses it only to locate behaviours to probe; every lead must be confirmed against the retail oracle and public documentation. Its code, identifiers, comments, structure and assets are never copied. Nothing here is established original behaviour unless tagged `[documented]` or `[observed]`.

No retail runtime trace was made for this page. Ordering, constants and behaviours that came from the decompilation are hypotheses with a named probe. A documented default is a fact about the setting, not an observation of what the running game does with it.

Settled Phase 2 choices live in [ADR 0009](../adr/0009-engine-parity-contract.md); the open decisions below remain research gaps.

## Sources and tags

- `[documented]` — owned by GECK, fopdoc, the NIF schema, the FaceGen SDK, SpeedTree documentation, Microsoft Direct3D documentation, or a public engine reference.
- `[observed]` — reproduced in the retail game. This page adds no oracle captures, so the tag appears only where an existing observation is cited.
- `[decomp lead]` — a **hypothesis** from the local decompilation. The locator names a relative unit or function for a probe. It is never authority, evidence, copied code or a design requirement. Every `[decomp lead]` is also a `[hypothesis]`.
- `[hypothesis]` — unconfirmed and not tied to a decompilation lead.

Decompilation-lead shorthand used below. Keys locate a behaviour only; they are not names for product code.

| Key | Unit |
| --- | --- |
| `BM` | `bsshader/bsshadermanager.cpp` |
| `BA` | `bsshader/bsshaderaccumulator*.cpp`, `bsbatchrenderer.cpp` |
| `SH` | `bsshader/bs*shader*.cpp`, `shadowscenenode.cpp` |
| `R` | `fallout_shared/renderer.cpp` |
| `M` | `fallout/misc/main.cpp` |
| `IS` | `bsshader/imagespace*.cpp`, `imagespacemanager.cpp` |
| `DEC` | `fallout_shared/bgsdecalmanager.cpp`, `bgsdecalnode.cpp` |
| `WAT` | `fallout_shared/teswater.cpp`, `bgsplaceablewater.cpp`, `teswaterform.cpp` |
| `SKY` | `fallout_shared/sky/` |
| `TREE` | `fallout_shared/speedtree/` |
| `FG` | `fallout_shared/facegen/` |
| `C` | `fallout_shared/tesobjectcell.cpp` |
| `ECL` | `fallout_shared/exteriorcellloader.cpp` |
| `AW` | `fallout_shared/bgsautowater.cpp` |
| `TES` | `fallout_shared/tes.cpp` |
| `NIF` | `gamebryo2.2/corelibs/nimain/` |

## Scope and neighbours

This page owns the draw path and the rendering semantics of data that other pages already classify:

- [Runtime](runtime.md#render-and-present) owns the frame, the idle, the render/present boundary, and the phase in which transforms and scripts update.
- [World and streaming](world.md) owns water height and type selection, automatic water generation, weather selection and blending, image-space selection and transition, terrain LOD settings, canopy mask stamping, regions and imposters, and the save-visible world state.
- [Formats and DLC](formats-dlc.md) owns the asset inventory, NIF/KF/SPT/DDS/SDP/FaceGen formats, archive precedence and load order.
- [NIF geometry and material blocks](../formats/nif-geometry.md) owns NIF block layout, vertex data, shader property field order, shader flag bits and the static-mesh conversion contract.
- [DDS textures](../formats/dds-textures.md) owns texture formats, mip chains and cube maps.
- [Terrain heightmap data](../formats/terrain-land.md) owns `LAND` layout, quadrants, seams and terrain textures.
- [Acceptance](acceptance.md#images) owns the oracle protocol, image tiers, masks, comparators and the canonical tolerance tables.
- [ADR 0005](../adr/0005-nif-contract.md) fixes the NIF-to-engine contract. [ADR 0007](../adr/0007-render-baseline.md) records the slice's provisional renderer baseline and its known differences.

The ticket calls this the "BSSShader" path. No public NIF block has that name; this page reads it as the Bethesda `BSShader*` property family and the shader-manager features that consume it.

## Documented facts and implementation boundary

The most useful split is between what the data and public documents fix, and what a clean-room renderer must decide because the original does not publish it.

| Area | Documented or fixed by data | Implementation boundary |
| --- | --- | --- |
| Engine and device | Fallout: New Vegas uses Gamebryo 2.2 on Direct3D 9.0c, 32-bit, with SpeedTree as middleware. | A Rust/Bevy renderer is not that device. D3D9 state, shader model, precision and presentation must be translated or deliberately replaced. |
| NIF geometry | Block table, node tree, transforms, geometry data, UVs, normals, tangents, strips, properties and shader flags are documented and parsed by [NIF geometry](../formats/nif-geometry.md). | Bevy meshes and `StandardMaterial` cannot express the Gamebryo material model. A custom material and pass system is required. |
| Shading | The block family, texture slots, flag meanings and many data defaults are documented. Sixteen shader packages ship. | The package bytecode layout is unpublished, and the shader maths is not in the records. Reimplementation is a reconstruction; consuming retail bytecode is a compatibility path with its own contract. |
| Scene graph | `NiNode`, `NiLODNode`, `NiBillboardNode`, `BSFadeNode`, `BSMultiBoundNode`, `BSOrderedNode`, property inheritance and transform composition are documented. | The original's culling, accumulation and alpha-sort order are not public. A renderer must reproduce visible order, not merely the tree. |
| Records | `IMGS`, `IMAD`, `WATR`, `WTHR`, `TREE`, `EFSH`, `IPCT`, `TXST`, `LGTM` field layouts are public. | The runtime meaning of many fields is not. Record values are inputs, not an implementation. |
| SpeedTree | `.spt` is a procedural tree parameter set; `TREE` carries seeds, leaf data, shadow radius and billboard dimensions. | The `.spt` layout and the generation algorithm are not public. A substitute is a known difference, not parity. |
| FaceGen | `.tri`, `.egm`, `.egt` and `.ctl` are published by the FaceGen SDK; the GECK documents the head morph names. | Head assembly, skinning, LOD, texture morph timing and the skin shader are engine behaviour, not file format. |
| Post-processing | The `IMGS` and `IMAD` parameters and the INI toggles are documented. | The effect graph, blend maths, HDR buffer format and final transfer curve are not. |
| Presentation | Resolution, MSAA, vsync, gamma and screenshot settings are documented. | The exact gamma ramp, sRGB policy, half-texel convention and windowed/borderless behaviour need oracle checks. |

## The frame

### Scene-graph update and draw

[Runtime](runtime.md#render-and-present) owns the frame boundary. Two facts constrain rendering:

- The animation scene-graph update runs in the post-present phase, after `Main::Swap`. A frame therefore draws the transforms produced by the previous update unless the engine updates again before drawing. `[decomp lead: M/Main::Swap, Main::PostSwapProcess]` `[hypothesis]`
- `Main::Swap` locks the renderer, optionally draws a menu background, begins the renderer frame, draws the world or menu scene, draws the HUD, waits for render tasks, returns textures, handles screenshots, ends the frame, presents, rebinds the camera scene and unlocks. `[decomp lead: M/Main::Swap]` `[hypothesis]`

The order inside the world draw is a candidate, not an observed sequence. A useful probe is a scene with one opaque wall, one alpha plane, one decal, one particle emitter, one water plane, one sky object and one first-person model, captured with each feature toggled.

| Candidate order | Stage | Why it is plausible | Evidence |
| --- | --- | --- | --- |
| 1 | Clear colour and depth; set fog and camera constants | Every D3D9 frame needs a clear and a camera | `[decomp lead: R/Renderer_Init, M/Main::Swap]` `[hypothesis]` |
| 2 | Sky objects: atmosphere, sun glare, sky dome, clouds, stars, moon mask | Sky is drawn behind world geometry and usually writes no depth | `[decomp lead: SKY/Sky::Update, Sky::Render]` `[hypothesis]` |
| 3 | Terrain and distant terrain | Large opaque geometry with its own LOD and fog | `[decomp lead: SKY, NIF]` `[hypothesis]` |
| 4 | Opaque world geometry, including alpha-tested foliage | Alpha-tested surfaces can stay in the opaque pass | `[decomp lead: BA/BSBatchRenderer_RenderNextRenderPass]` `[hypothesis]` |
| 5 | Decals: projected impact decals and geometry decals | Decals need the opaque depth buffer but must not write depth | `[decomp lead: DEC/BGSDecalManager_AddEmitter]` `[hypothesis]` |
| 6 | Alpha-blended geometry, sorted back to front | Transparent surfaces need depth order | `[decomp lead: BA/AddSortedGroup, ComputeAlphaDepth]` `[hypothesis]` |
| 7 | Particles, beams, bolts, precipitation and blood splatter | Effect passes blend over the scene and often test depth without writing it | `[decomp lead: SH/ParticleShader, BeamShader, BoltShader, PrecipitationShader]` `[hypothesis]` |
| 8 | Water surface, reflection, refraction and underwater pass | Water reads the scene colour and depth and uses stencil/clip planes | `[decomp lead: WAT/DrawWater, EndWater]` `[hypothesis]` |
| 9 | First-person model and first-person shadows | The viewmodel uses a separate depth range and sometimes a separate pass | `[decomp lead: BM/BSSM_RENDER_FIRST_PERSON]` `[hypothesis]` |
| 10 | Image-space chain | HDR, bloom, blur, get-hit, depth of field, radial blur, colour grade, night eye | `[decomp lead: IS/ImageSpaceManager]` `[hypothesis]` |
| 11 | HUD and menus | Interface draws after the world and after most post effects | `[decomp lead: M/Main::Swap; BM/BSSM_RENDER_INTERFACE]` `[Runtime](runtime.md#render-and-present)` `[hypothesis]` |

The candidate order is the single largest risk on this page. A wrong order produces plausible frames with the wrong occlusion, fog, bloom or decal behaviour. Probe it before designing a pass scheduler.

### Device and presentation

- The game is built on Gamebryo 2.2 and requires Direct3D 9.0c. `[documented: Fallout Wiki, Gamebryo; PCGamingWiki, Fallout: New Vegas]`
- Rendering runs through shaders. The INI switch `bUse Shaders` defaults to 1, and setting it to 0 is documented to crash the game at startup. There is no supported fixed-function path. `[documented: GECK, INI Settings]`
- Packages are named `shaderpackageNNN.sdp`, and the retail install ships sixteen, numbered 002–019 with gaps. `[observed: Formats and DLC](formats-dlc.md#shader-packages)`
- The renderer selects one package. The selection is by GPU capability and vendor; the shader manager classifies the adapter by vendor and shader-model capability bytes. `[decomp lead: BM/DetectGpuVendor, shader package constructor]` `[hypothesis]`
- The "Lighting30" property is misleadingly named. The GECK states its actual shader model in vanilla is 2.0 because the 3.0 package is unobtainable. `[documented: GECK, NIF Shader Properties]`
- Device settings include adapter, resolution, fullscreen, present interval, MSAA, anisotropy, shadow mode and resolution, gamma and Eyefinity. `[documented: GECK, INI Settings]`

The package choice matters for acceptance: two retail machines with different GPUs can run different shader code. The oracle run record already requires GPU class and driver ([Acceptance](acceptance.md#oracle-run-record)); a rendering scenario must additionally record the selected package or prove the package does not change the observable.

## Scene-graph semantics

### Nodes and transforms

A NIF is a block table with a scene tree. `NiNode` and its Bethesda subclasses hold children; `NiTriShape` and `NiTriStrips` are leaves with geometry data. Every `NiAVObject` carries a translation, a 3×3 rotation and a uniform scale, composed parent to child. `[documented: NIF geometry](../formats/nif-geometry.md#scene-graph-and-transforms)`

| Block | Semantics that affect what is drawn | Evidence |
| --- | --- | --- |
| `NiNode` | Group with children and effects; effects are not part of the slice's static path | `[documented: nif.xml]` |
| `BSFadeNode` | Root node that fades geometry by distance unless the object has `No Fade` | `[documented: GECK, NIF Block Types; GECK, NIF Shader Properties]` |
| `BSMultiBoundNode` | Root node for cell LOD, with a multi-bound used for culling | `[documented: GECK, NIF Block Types]` |
| `BSOrderedNode` | Redefines the alpha bound of its children, used to control transparent sorting | `[documented: GECK, NIF Block Types]` |
| `NiBillboardNode` | Children face the camera in a configurable mode | `[documented: GECK, NIF Block Types]` |
| `NiLODNode` | Exactly one child is active; selection is by distance range or screen proportion | `[documented: GECK, NiLODNode]` |
| `NiSwitchNode` | Engine-only and not usable from FNV content; parse it but do not depend on it | `[documented: GECK, NIF Block Types]` |
| `NiSortAdjustNode` | Unused; the engine does not use Gamebryo's geometry sorters | `[documented: GECK, NIF Block Types; GECK, NIF NiAVObject Flags]` |
| `NiAlphaAccumulator` | Engine-only and unused | `[documented: GECK, NIF Block Types]` |

### Properties and inheritance

Properties live in each `NiAVObject` property list. Resolve them root to shape: a shape's own property of a type overrides every ancestor; otherwise the nearest ancestor wins. A whole subtree often inherits one shader from a `BSFadeNode` or `NiNode`. `[documented: NIF geometry](../formats/nif-geometry.md#materials-textures-and-properties)`

Public documentation contradicts the format page in two places that matter for parity:

- The GECK says `NiTexturingProperty` is ignored by the renderer and survives as a container for `NiSourceTexture` used by texture and particle animation. The format page treats it as a fallback. Treat the Bethesda shader texture set as the primary path and the legacy path as best-effort until an oracle frame proves a mesh uses it. `[documented: GECK, NIF Block Types; NIF geometry](../formats/nif-geometry.md#nitexturingproperty-and-nisourcetexture)`
- The GECK says `NiMaterialProperty` specular colour is unused in Fallout 3 and New Vegas; glossiness, emissive colour, alpha and emissive multiplier are used. Do not add a specular tint that the original does not. `[documented: GECK, NIF Block Types]`

`NiShadeProperty` is documented to turn geometry invisible if attached, and `NiSpecularProperty` is deprecated. Both are parse-and-ignore, not render hints. `[documented: GECK, NIF Block Types]`

### Visibility, culling and sorting

- `NiAVObject` flags include `APP_CULLED` (hidden), `ALWAYS_DRAW` (skip culling), `NO_DECALS`, `IGNORE_FADE`, `IMPOSTER_LOADED` and `ACTOR_NODE`. `NO_SHADOWS` is documented as broken. Several flags are set by the engine at runtime and are not authoring controls. `[documented: GECK, NIF NiAVObject Flags]`
- The engine does not use Gamebryo's geometry sorters. It accumulates render passes and sorts alpha groups itself. `[documented: GECK, NIF NiAVObject Flags; GECK, NIF Block Types]`
- `BSOrderedNode` redefines the alpha bound of its children, which is how content controls transparent sorting. `[documented: GECK, NIF Block Types]`
- The candidate sorter computes a depth for each alpha group and orders groups back to front; it renders passes in groups rather than one draw per object. `[decomp lead: BA/ComputeAlphaDepth, AddSortedGroup, BSBatchRenderer_RenderBatches]` `[hypothesis]`
- Transparent surfaces are the visible failure mode: a different sort order changes what shows through glass, foliage, decals and particles even when every mesh and material is correct.

### Skinning and morphing

Skinned geometry uses `NiSkinInstance`, `NiSkinData` and `NiSkinPartition`; actor dismemberment uses `BSDismemberSkinInstance`. The renderer needs the bone palette and per-vertex weights. `[documented: GECK, NIF Block Types]`

FaceGen adds morph targets on top of the skinned head. A Rust/Bevy implementation needs a morph path that can update positions, normals and tangents before skinning, or an equivalent GPU path. `[documented: FaceGen SDK, Mesh Integration; GECK, TRI Files]`

### What the renderer must preserve

1. Parent-to-child transform composition and the NIF-to-engine basis change fixed by [ADR 0005](../adr/0005-nif-contract.md).
2. The resolved property set per shape, including inheritance and the shape override.
3. The ordered child list, because draw order and alpha sorting depend on it.
4. The active child of every `NiLODNode`, and the camera-facing mode of every `NiBillboardNode`.
5. `BSFadeNode` distance fade and `No Fade`.
6. `BSMultiBoundNode` bounds and the original's culling result, including `ALWAYS_DRAW`.
7. The flags that remove an object from decals or picking, and the documented broken `NO_SHADOWS` flag.
8. The difference between an opaque, alpha-tested and alpha-blended surface; do not collapse them into one pipeline state.

## NIF materials and shader properties

### Block families

| Property | Role | Evidence |
| --- | --- | --- |
| `BSShaderPPLightingProperty` | Per-pixel lit surface; the normal static path | `[documented: GECK, NIF Shader Properties]` |
| `Lighting30ShaderProperty` | Variant of the per-pixel path used for decals, hair and complex combinations; actual shader model 2.0 in vanilla | `[documented: GECK, NIF Shader Properties]` |
| `BSShaderNoLightingProperty` | Unlit surface with angular falloff; used by effects, sky, some decals | `[documented: GECK, NIF Shader Properties]` |
| `SkyShaderProperty` | Sky object: texture, sunglare, sky, clouds, stars, moon/stars mask | `[documented: nif.xml, SkyObjectType]` |
| `WaterShaderProperty` | Placed water surface | `[documented: nif.xml; GECK, NIF Block Types]` |
| `TileShaderProperty` | HUD or tile geometry | `[documented: nif.xml]` |
| `DistantLODShaderProperty` | Distant object or terrain LOD | `[documented: nif.xml]` |
| `BSDistantTreeShaderProperty` | Distant tree billboard | `[documented: nif.xml]` |
| `TallGrassShaderProperty` | Shader grass, with vertex lighting, uniform scale, fit slope and billboard fade flags | `[documented: nif.xml; GECK, NIF Shader Properties]` |
| `NiMaterialProperty` | Legacy material constants: specular, emissive, glossiness, alpha, emissive multiplier | `[documented: NIF geometry](../formats/nif-geometry.md#nimaterialproperty)` |
| `NiTexturingProperty` + `NiSourceTexture` | Legacy texture container and animated texture source; not the primary lit path | `[documented: GECK, NIF Block Types]` |
| `NiAlphaProperty` | Blend/test mode, source/destination factors, threshold, no-sort | `[documented: NIF geometry](../formats/nif-geometry.md#alpha-stencil-culling-shade-depth)` |
| `NiStencilProperty` | Double-sided or winding override | `[documented: GECK, NIF Block Types]` |

Shared fields are shader type, shader flags 1 and 2, environment map scale and texture clamp mode. The shader type must match the property; the GECK documents a mismatch as a crash risk. `NoLighting` adds start and stop angle and opacity falloff. `PPLighting` adds the texture set, refraction strength, refraction fire period, parallax passes and parallax scale. `[documented: GECK, NIF Shader Properties]`

### Texture slots

`BSShaderTextureSet` has six standard slots: diffuse, normal/gloss, glow, height, environment and environment mask. [NIF geometry](../formats/nif-geometry.md#bethesda-shader-properties) owns the slot table. What each slot means depends on flags, not on the file name. `[documented: GECK, NIF Shader Properties]`

The slot decides sRGB or linear sampling. The project baseline uses sRGB for colour, glow and environment, and linear for normal, gloss, height and mask. `[documented: ADR 0007](../adr/0007-render-baseline.md)` The DDS file does not carry that decision. `[documented: DDS textures](../formats/dds-textures.md)`

### Shader flags that change the image

The two 32-bit words are documented in the NIF schema and described by the GECK. `[documented: nif.xml, BSShaderFlags and BSShaderFlags2; GECK, NIF Shader Properties]` The following classification is the parity-relevant subset. `1-0` means Shader Flags 1, bit 0; `2-0` means Shader Flags 2, bit 0.

| Flag | Bit | Effect | Parity class |
| --- | --- | --- | --- |
| `Specular` | 1-0 | Enables specular response | Implement |
| `Skinned` | 1-1 | Enables skinning; lighting breaks without it | Implement |
| `Vertex_Alpha` | 1-3 | Use vertex alpha | Implement |
| `Single_Pass` | 1-5 | Limit lighting to a single pass, about three lights | Implement |
| `Environment_Mapping` | 1-7 | Environment cube map | Implement |
| `Alpha_Texture` | 1-8 | Alpha comes from texture; still needs `NiAlphaProperty` | Implement |
| `FaceGen` | 1-10 | FaceGen skin path and fake subsurface scattering | Implement |
| `Parallax_Shader_Index_15` | 1-11 | Parallax mapping | Implement for visual parity; defer only as an owned gap |
| `Refraction` | 1-15 | Static refraction from the normal map | Implement |
| `Fire_Refraction` | 1-16 | Animated refraction | Implement |
| `Eye_Environment_Mapping` | 1-17 | Eye cube map, no env-map fade or scale | Implement |
| `Hair` | 1-18 | Hair shader; glow map becomes highlight | Implement |
| `Dynamic_Alpha` | 1-19 | Runtime alpha property; documented as non-functional | Preserve, do not rely on |
| `Localmap_Hide_Secret` | 1-20 | Exclude from local map | Implement if local map is in scope |
| `Window_Environment_Mapping` | 1-21 | Flips cube-map orientation; documented as broken | Reproduce the flip, do not "fix" it |
| `Tree_Billboard` | 1-22 | Engine-only tree LOD billboard | Implement for tree LOD |
| `Multiple_Textures` | 1-24 | Suppress textures from the shader set when a texture set is used | Implement |
| `Decal_Single_Pass` | 1-26 | Decal pass limit, earlier fade | Implement |
| `Parallax_Occlusion` | 1-28 | Parallax occlusion | Implement or own the gap |
| `External_Emittance` | 1-29 | Emittance from reference region and diffuse texture | Implement |
| `Shadow_Map` | 1-30 | Documented as doing nothing on statics | Do not make it cast shadows |
| `ZBuffer_Test` | 1-31 | Depth test for unlit shaders | Implement |
| `ZBuffer_Write` | 2-0 | Depth write for unlit shaders | Implement |
| `LOD_Landscape` | 2-1 | Landscape LOD shader | Implement for LOD |
| `LOD_Building` | 2-2 | Object LOD; affects draw order | Implement for LOD |
| `No_Fade` | 2-3 | Disable `BSFadeNode` fade | Implement |
| `Refraction_Tint` | 2-4 | Tint refraction | Implement |
| `Vertex_Colors` | 2-5 | Vertex colours; added automatically when present | Implement |
| `Vertex_Lighting` | 2-10 | Vertex-lit grass | Implement for grass |
| `Uniform_Scale` | 2-11 | Disable random grass size scaling | Implement for grass |
| `Fit_Slope` | 2-12 | Grass conforms to slope | Implement for grass |
| `Billboard_and_Envmap_Light_Fade` | 2-13 | Grass billboard and env-map fade | Implement for grass |
| `Envmap_Light_Fade` | 2-15 | Fade cube map by distance to nearest light | Implement |
| `Show_in_Local_Map` | 2-18 | Force local-map visibility | Implement if in scope |
| `Premult_Alpha` | 2-19 | Premultiply before blending | Implement |
| `Skip_Normal_Maps` | 2-20 | Do not sample normal maps | Implement |
| `Alpha_Decal` | 2-21 | Engine-managed alpha decal | Preserve |
| `No_Transparency_Multisampling` | 2-22 | Disable transparency MSAA | Implement if MSAA is on |

Flags not listed are unknown, unused or irrelevant to the shipped content. Preserve them in the material record; do not invent behaviour for them.

### Alpha, depth and culling

- `NiAlphaProperty` selects opaque, alpha test or blend. Bit 0 is blending, bits 1–4 source factor, bits 5–8 destination factor, bit 9 alpha test, bits 10–12 test function, bit 13 no-sort. `[documented: NIF geometry](../formats/nif-geometry.md#alpha-stencil-culling-shade-depth)`
- Alpha-tested foliage must use mask mode, not blend. Blending it breaks sorting and writes the wrong depth. `[documented: NIF geometry](../formats/nif-geometry.md#edge-cases)`
- `NiStencilProperty` draw-both is common for foliage, cloth and decals; it maps to no back-face culling. Clockwise mode flips the front-face winding. `[documented: NIF geometry](../formats/nif-geometry.md#alpha-stencil-culling-shade-depth)`
- Depth test and write come from the shader flags or a `NiZBufferProperty`. The GECK lists `NiZBufferProperty` among blocks the engine now manages internally, so treat the property as an override only when present and otherwise use the flags. `[documented: GECK, NIF Block Types; NIF geometry](../formats/nif-geometry.md#alpha-stencil-culling-shade-depth)`
- The original uses a Z prepass for some alpha combinations. The flag is documented; the selection rule is not. `[documented: GECK, NIF Shader Properties]` `[decomp lead: BA/BSBatchRenderer_RenderNextRenderPass]` `[hypothesis]`

### Material requirements

A clean-room renderer must keep the authored inputs and reproduce their effect:

1. Base colour from the diffuse texture; white when absent. `NiMaterialProperty` does not store ambient or diffuse at Fallout 3/New Vegas versions. `[documented: NIF geometry](../formats/nif-geometry.md#nimaterialproperty)`
2. Normal from slot 1, with gloss or specular in its alpha. The GECK documents glossiness and specular as driven by that alpha, not by a separate specular map. `[documented: GECK, NIF Shader Properties]`
3. Emissive colour times emissive multiplier, plus the glow texture. External emittance overrides the material colour and uses the reference's region and the diffuse texture. `[documented: GECK, NIF Shader Properties]`
4. Environment mapping with the environment scale, with the eye and window variants handled separately. `[documented: GECK, NIF Shader Properties]`
5. Vertex colour and vertex alpha when present.
6. Alpha mode, depth test, depth write and culling from the properties and flags.
7. Specular response only when the specular flag is set; otherwise the surface is diffuse plus ambient. `[documented: GECK, NIF Shader Properties]`

The current `StandardMaterial` mapping is an approximation and a known difference, not parity. `[documented: ADR 0007](../adr/0007-render-baseline.md)`

## The NiDX9 shader path

"NiDX9" is the Gamebryo Direct3D 9 renderer. The public documentation fixes the device and the data; the path below is a candidate reconstruction.

### Shader selection

A surface's shader is selected from:

- the shader property family (`BSShaderPPLightingProperty`, `Lighting30ShaderProperty`, `BSShaderNoLightingProperty`, sky, water, tile, distant LOD, distant tree, tall grass);
- the two shader-flag words;
- the number of lights that affect the surface;
- the material's alpha, depth and stencil state;
- the render mode (normal, single pass, depth map, constant alpha, local map, interface, frozen, first person, screen splatter, water depth, silhouette);
- whether the geometry is skinned, morphed, a billboard, or a first-person model.

The shader manager owns a shader per combination and creates them on demand. Its candidate render-mode enum includes the modes above. `[decomp lead: BM/BSShaderManager_GetShader, BSSM_RENDER_*]` `[hypothesis]`

The manager also compiles variants for light counts and a shadow-mode macro. `[decomp lead: SH/lighting30shader.cpp, cmaxlights2/8/20; shadowlightshader.cpp]` `[hypothesis]` This means an INI shadow-mode change can select different shader code, not merely a different runtime state.

### Package and draw submission

A shader package is a container of vertex and pixel shader records and their constant mappings. The renderer loads the selected package, obtains the shader for a property and flag combination, binds the constants and render states, and draws. The package layout is not public; [Formats and DLC](formats-dlc.md#shader-packages) owns the inventory.

Visible geometry is accumulated into passes. At draw time the batch renderer sets the shader, applies the constant map, sets the state the pass needs, and issues the draw. Some passes cannot be batched and run immediately. `[decomp lead: BA/BSBatchRenderer_RenderBatches, RenderPassImmediately, SetShaderPass]` `[hypothesis]` Render state is cached; the translation must reproduce the effective state, not the call sequence. `[decomp lead: bsshader/bsrenderstate.h]` `[hypothesis]`

### Passes

The candidate pass set is:

- **Ambient, diffuse and specular passes**, each gated by its INI switch. The GECK documents `bDoAmbientPass`, `bDoDiffusePass`, `bDoSpecularPass` and `bDoTexturePass`, all defaulting to 1. Disabling specular also disables environment mapping. `[documented: GECK, INI Settings]`
- **Single pass** for surfaces with few lights, capped around three; otherwise multiple additive passes. `[documented: GECK, NIF Shader Properties]`
- **Z prepass** for selected alpha combinations. `[documented: GECK, NIF Shader Properties]`
- **Depth-map pass** for actor shadows. `[decomp lead: BM/BSSM_RENDER_DEPTHMAP, SH/ShadowLightShader]` `[hypothesis]`
- **Constant-alpha pass** used for fading objects. `[decomp lead: BM/BSSM_RENDER_CONSTALPHA]` `[hypothesis]`
- **Local-map pass** for the Pip-Boy local map. `[decomp lead: BM/BSSM_RENDER_LOCALMAP]` `[hypothesis]`
- **Interface pass** for HUD and tiles. `[decomp lead: BM/BSSM_RENDER_INTERFACE]` `[hypothesis]`
- **First-person pass** with its own depth handling. `[decomp lead: BM/BSSM_RENDER_FIRST_PERSON]` `[hypothesis]`
- **Water-depth, silhouette and screen-splatter passes** for water clipping, actor silhouettes and blood on the screen. `[decomp lead: BM/BSSM_RENDER_WATER_DEPTH, BSSM_RENDER_SILHOUETTE, BSSM_RENDER_SCREEN_SPLATTER]` `[hypothesis]`

### Lighting and constants

The documented surface model is per-pixel lighting with a normal map, directional and point lights, ambient fill, specular from the normal-map alpha, environment mapping, emissive and glow. `[documented: GECK, NIF Shader Properties]`

A renderer must supply at least:

- world, view and projection matrices, including the basis change and the camera's near/far;
- per-object world transform and normal matrix;
- light position, direction, colour, intensity, attenuation and range for every light that passes the culling test;
- material diffuse, specular, gloss, emissive and alpha;
- fog colour, near, far and power;
- texture transforms and UV animation;
- time for refraction, water noise, clouds and particles;
- shadow matrices and per-actor or atlas data for the actor shadow pass;
- the current image-space parameters.

The original packs shader constants into a limited register set; the light count per pass is bounded by that budget. `[decomp lead: SH/lighting30shader.cpp]` `[hypothesis]` The exact register layout is not public.

### Render states

D3D9 state that changes the image and needs an explicit translation:

| D3D9 state | Effect | Translation requirement |
| --- | --- | --- |
| `ZENABLE`, `ZWRITEENABLE`, `ZFUNC` | Depth test and write | Pipeline depth state per material and pass |
| `ALPHATESTENABLE`, `ALPHAREF`, `ALPHAFUNC` | Alpha test | Fragment discard; the reference value is an integer in D3D9 |
| `ALPHABLENDENABLE`, `SRCBLEND`, `DESTBLEND` | Blend factors | Fixed-function blend state, including the saturating source-alpha case |
| `CULLMODE` | Back-face culling or none | Pipeline cull mode, with winding flips |
| `STENCILENABLE`, two-sided stencil | Water clipping, masks, decals | Separate front/back stencil state |
| `FOGENABLE`, `FOGCOLOR`, `FOGTABLEMODE` | Vertex or table fog | Fragment fog in the material; table fog needs a matching curve |
| `SEPARATEALPHABLENDENABLE` | Separate colour and alpha blend | Two blend states or a shader path |
| Alpha-to-coverage, where used | MSAA coverage | Alpha-to-coverage pipeline state |
| `SRGBWRITEENABLE` and sampler sRGB | Transfer curve | Correct sRGB view/sampler per slot |
| `MIPMAPLODBIAS`, `MAXANISOTROPY` | Texture filtering | Sampler state |
| `SCISSOR`, viewport, half-texel offset | Pixel alignment | Viewport and projection convention |

The D3D9 render-state set is documented by Microsoft. `[documented: Microsoft, D3DRENDERSTATETYPE]` The mapping to wgpu is an implementation boundary, not a documented equivalence.

### Presentation

- Gamma is a presentation setting. The GECK INI page lists `fGamma` with a default of 1; launcher presets in circulation write 0.6. The effective value depends on the launcher and prefs file and must be recorded per oracle run. `[documented: GECK, INI Settings]` `[hypothesis: launcher presets differ from the GECK table]`
- MSAA, transparency multisampling, water multisampling, anisotropy, mip bias and vsync all change the image. `[documented: GECK, INI Settings]`
- The original applies a gamma ramp through the renderer rather than only a shader transfer function. `[decomp lead: R/Renderer_SetGamma, GRApplyGamma, ApplyGammaRamp]` `[hypothesis]`
- Windowed, fullscreen and Eyefinity modes change the viewport and aspect handling. `[documented: GECK, INI Settings]`

## BSShader feature families

The ticket's "BSSShader" features map to the following families. Each family is a distinct shader permutation with its own constants; a renderer that treats them all as one PBR material will not match.

| Family | Used for | Required behaviour |
| --- | --- | --- |
| Default per-pixel | Most statics, architecture, clutter, weapons, armour | Diffuse, normal, specular/gloss, ambient, up to the pass light limit, fog |
| Skin | Actors, exposed skin | FaceGen fake subsurface scattering, skin dimmer, normal and gloss, no harsh specular |
| Hair | Hair and some fur | Glow map as a directional highlight, alpha |
| Eye environment | Eyes | Cube map with no distance fade or scale; specular disabled |
| Parallax | Detailed surfaces | Height map offset, max passes, scale |
| Refraction | Heat haze, glass, energy effects | Normal-map distortion, strength, optional fire period |
| Decal | Impact and geometry decals | Depth bias, fade distance, single-pass lighting limit |
| Sky | Atmosphere, sun glare, sky dome, clouds, stars, moon mask | Weather colours, time-of-day blend, cloud scroll, star rotation, phase |
| Water | Placed and automatic water | Reflection, refraction, fresnel, depth colour, noise, displacement, underwater fog |
| Tile | HUD and tile geometry | Unlit or simple lit texture, screen-space placement |
| Distant LOD | Object and terrain LOD | Simplified lighting, LOD landscape or building path |
| Distant tree | Tree billboards | Billboard orientation, BNAM size, mip bias, canopy shadow |
| Tall grass | Shader grass | Vertex lighting, wind, uniform scale, fit slope, billboard fade |
| Particle, beam, bolt, precipitation, blood splatter | Effects | Blend mode, depth test, colour/scale keys, wind |
| Shadow light | Actor shadow maps | Depth-only render, projection, filter, fade |
| Lighting30 | Decals, hair, complex combinations | Variant of per-pixel path; cube-map orientation differs |

## Image spaces and post-processing

### Base image space

`IMGS` carries the base post-process for a cell or worldspace. `[documented: fopdoc, IMGS; GECK, ImageSpace]` Which image space applies, and how it transitions, is owned by [World](world.md#weather-sky-and-image-space); this page consumes the parameters.

| Group | Fields | Effect |
| --- | --- | --- |
| HDR | Eye adapt speed, blur radius, blur passes, emissive multiplier, target luminance, upper luminance clamp, bright scale, bright clamp, luminance ramp, sunlight/grass/tree/skin dimmers | Eye adaptation, bloom and scene brightness |
| Bloom | Blur radius, interior alpha multiplier, exterior alpha multiplier | Bloom strength indoors and outdoors |
| Get hit | Blur radius, blur damping, damping constant | Damage flash and blur |
| Night eye | Tint colour, brightness | Night vision |
| Cinematic | Saturation, contrast, contrast average luminance, brightness tint colour and value | Colour grade and tint |
| Flags | Saturation, contrast, tint | Which cinematic terms apply |

The HDR tab of a weather record is documented as no longer used; image-space modifiers replace it. `[documented: GECK, Weather]`

### Image-space modifiers

`IMAD` is an animatable modifier. It has a duration, a flag word, multiply/add key tracks for the HDR and bloom parameters, and tracks for tint, blur, double vision, radial blur, depth of field and full-screen motion blur. `[documented: fopdoc, IMAD; GECK, ImageSpace Modifiers]`

A modifier can be attached to a weather, an explosion, a magic effect or a script. `[documented: GECK, ImageSpace Modifiers]` Weather attaches six: sunrise, day, sunset, night, high noon and midnight. `[documented: fopdoc, WTHR]` [World](world.md#weather-sky-and-image-space) owns the weather-to-modifier mapping.

### Effect families

The candidate effect set, from the decompilation's effect units:

- HDR and eye adaptation;
- bloom;
- blur;
- get-hit;
- night eye;
- depth of field;
- radial blur;
- double vision;
- full-screen motion blur;
- cinematic tint, saturation and contrast;
- refraction;
- sun beams;
- TV;
- VATS scan;
- volumetric fog;
- water displacement and water FFT;
- noise;
- menu-background blur and unpack.

`[decomp lead: IS/imagespaceeffect*.cpp, imagespaceshader*.cpp]` `[hypothesis]`

The order is not public. A plausible chain is HDR/eye adaptation, bloom, get-hit and blur, depth of field, radial and motion blur, cinematic grade, night eye, then the water and screen-space effects that need the final depth and colour. `[decomp lead: IS/ImageSpaceManager]` `[hypothesis]` Probe it with two modifiers that are individually distinguishable, such as a strong tint and a radial blur.

### INI and presentation

- `bDoHighDynamicRange` defaults to 1. `bUseBlurShader` is the SDR bloom path and defaults to 0; the GECK advises against enabling it with HDR. `[documented: GECK, INI Settings]`
- `bDoDepthOfField`, `bDoRadialBlur`, `bDoMotionBlur` and `iRadialBlurLevel` gate the camera effects. `[documented: GECK, INI Settings]`
- `fMenuBGBlurRadius` controls the menu background blur. `[documented: GECK, INI Settings]`
- The final image passes through a gamma ramp and the present path. A mismatch here shifts every pixel and invalidates a pixel-tier comparison. `[decomp lead: R/Renderer_SetGamma, ApplyGammaRamp]` `[hypothesis]`

### Requirements

1. Render to a high-precision colour buffer, not an 8-bit swap chain, when HDR is on.
2. Implement eye adaptation with the documented speed, target luminance and clamps.
3. Implement bloom with the documented radius, threshold, scale and interior/exterior multipliers.
4. Implement every `IMAD` track, including multiply/add composition and animation over duration.
5. Preserve modifier order and duration.
6. Apply the same gamma and sRGB policy to the world, particles, water, sky and UI.
7. Keep the post chain optional per INI setting; a disabled effect must disappear, not merely weaken.

## Decals

### Impact decals

An impact is selected by the impacted material through an `IPDS` set. The chosen `IPCT` carries the effect duration, orientation (surface normal, projectile vector or projectile reflection), angle threshold, placement radius, sound level, flags and optional decal data. `[documented: fopdoc, IPCT; GECK, ImpactData]`

`DODT` decal data carries minimum and maximum width and height, depth, shininess, parallax scale and passes, flags for parallax and alpha blending/testing, and a colour. `[documented: fopdoc, DODT; GECK, ImpactData]` If the impact has no own decal data, the texture set's decal data applies. `[documented: GECK, ImpactData; fopdoc, TXST]`

The documented limits are:

| Setting | Default | Effect |
| --- | --- | --- |
| `uMaxDecals` | 50 | Object decals before the oldest start to fade |
| `uMaxSkinDecals` | 24 | Total skinned decals |
| `uMaxSkinDecalPerActor` | 3 | Hard limit per actor |
| `iMaxDecalsPerFrame` | 10 | Decals created per frame |
| `iMaxSkinDecalsPerFrame` | 3 | Skinned decals created per frame |
| `fDecalLifetime` | 10 | Time before a spawned decal starts to fade |
| `fDecalLOD0` | 800 | Maximum distance a decal can be created |
| `fDecalLOD1` | 1000 | Distance where decals start to fade |
| `fDecalLOD2` | 1500 | Distance where decals are fully faded |
| `bDecalOcclusionQuery` | 1 | Occlusion query for decals |

`[documented: GECK, INI Settings]`

### Geometry decals

`BSDecalPlacementVectorExtraData` warps blood decals around melee weapons using point and normal vectors. `[documented: GECK, NIF Block Types]` The engine uses `Lighting30ShaderProperty` for some decals, and the `Decal Single Pass` and `Alpha Decal` flags change their pass and fade behaviour. `[documented: GECK, NIF Shader Properties]`

### What must match

1. Projection orientation, angle threshold and placement radius, so bullet holes sit on the surface rather than float or clip.
2. Depth bias and fade distance, so decals do not z-fight and disappear at the documented distance.
3. Alpha test versus blend, including the texture set's own decal data.
4. Decal count, per-actor limit and per-frame creation rate; these are visible under sustained fire.
5. Skinned decals following the actor's pose.
6. The interaction with `NO_DECALS`, and the documented broken `NO_SHADOWS` flag.

## Particles and effects

### NIF particle systems

FNV content uses `NiParticleSystem`, `NiParticles`, `BSStripParticleSystem`, `BSMasterParticleSystem`, mesh particle systems, emitters and modifiers. The blocks include age-death, colour, grow/fade, rotation, spawn, gravity, drag, air field, turbulence, vortex, collider and wind modifiers. `[documented: GECK, NIF Block Types; nif.xml]`

A particle system is a scene-graph node with its own local space, emitter shape, birth rate, lifetime, initial speed and velocity, acceleration, size and colour keys, texture, blend mode and Z-test function. `[documented: nif.xml; GECK, EffectShader]`

### Effect shaders

An `EFSH` record has two optional halves:

- a **membrane shader** applied to the target's mesh, with source/destination blend, blend operation, Z test, fill texture, colour, alpha fade-in/full/fade-out times, persistent alpha, pulse amplitude and frequency, texture animation speed, edge falloff and edge colour;
- a **particle shader** emitted from the target, with the same blend and Z-test controls plus birth ramp, full birth time, ramp down, full and persistent birth ratios, lifetime, lifetime variance, initial speed along the normal, acceleration along the normal, initial velocity, acceleration, colour keys and scale keys.

`[documented: fopdoc, EFSH; GECK, EffectShader]`

Flags control no membrane, no particle, inverse edge effect and skin-only membrane. `[documented: fopdoc, EFSH]`

### Update and draw

- Particle updates are queued and run after the present, in the post-swap phase, so a particle spawned by a script in the current frame is drawn in the next. `[decomp lead: M/Main::PostSwapProcess]` `[Runtime](runtime.md#render-and-present)` `[hypothesis]`
- The draw is camera-facing quads or strips, sorted with the other transparents, with depth test and optional depth write. `[decomp lead: SH/ParticleShader, BSStripParticleSystem]` `[hypothesis]`
- Wind modifiers read the current weather's wind. `[documented: GECK, NIF Block Types]`
- Soft particles need the scene depth; the original's soft-particle rule is not public. `[hypothesis]`

### What must match

1. Birth rate, lifetime and variance, so density and timing match.
2. Emitter shape and initial velocity, so the plume shape matches.
3. Colour and scale keys over lifetime.
4. Blend mode and Z-test; additive particles look wrong with alpha blending.
5. Sorting relative to water, decals and other transparents.
6. Weather wind and precipitation interaction.
7. The membrane shader on the target, including the skin-only flag.

Particle positions are RNG-dependent. Compare emission counts and envelopes statistically unless the generator state is fixed; see [Acceptance](acceptance.md#determinism-and-timing).

## Shadows

### Actor shadow maps

The shadow-map path is documented as actor shadows. `bDrawShadows` "enables rendering of actor shadows", and `iActorShadowCountInt` and `iActorShadowCountExt` cap the number of actor shadows indoors and outdoors. `[documented: GECK, INI Settings]`

| Setting | Default | Effect |
| --- | --- | --- |
| `bDrawShadows` | 1 | Enable actor shadows |
| `iShadowMode` | 3 | Shadow mode; also feeds a shader macro |
| `iShadowMapResolution` | 1024 | Actor shadow map resolution |
| `iShadowFilter` | 2 | Shadow filter quality |
| `iActorShadowCountInt` | 6 | Maximum actor shadows in interiors |
| `iActorShadowCountExt` | 6 | Maximum actor shadows in exteriors |
| `bActorSelfShadowing` | 0 | Actor self-shadowing |
| `bShadowsOnGrass` | 0 | Shadows on grass |
| `fShadowLODStartFade` | 220 in the GECK table | Shadow fade start; launcher presets may override it |
| `fShadowLODMinStartFade` | 100 | Minimum fade start |
| `fShadowLODMaxStartFade` | 1000 | Maximum fade start |
| `fShadowLODRange` | 200 | Fade range |
| `fShadowFadeTime` | 1 | Fade duration |

`[documented: GECK, INI Settings]`

The GECK's shadow settings describe actor shadows, not a general world-shadow system. World geometry is lit by the sun and ambient light but does not cast a dynamic shadow map. Treat that as the parity target until an oracle probe finds a counterexample. `[documented: GECK, INI Settings]` `[hypothesis: no world-geometry shadow maps in retail]`

The shadow mode feeds a shader macro, so changing it can change the shader permutation. `[decomp lead: SH/lighting30shader.cpp, shadowlightshader.cpp]` `[hypothesis]` The number of shadow maps and the projection/filter are not public. `[hypothesis]`

### Canopy shadow

Canopy shadow is a projected darkening texture, not a shadow map; the worldspace supplies the mask texture and skips the pass when it has none. `[documented: GECK, World Spaces]` The mask layout, tree stamp and grid composite are owned by [World](world.md#canopy) and are a decompilation lead. `[decomp lead: C/PlaceCanopyShadow, GC/RecreateCanopyShadowMaskTexture]` `[hypothesis]`

`bDoCanopyShadowPass` defaults to 1 and `iCanopyShadowScale` to 512. `[documented: GECK, INI Settings]` The `TREE` record's `CNAM` shadow radius supplies the stamp size. `[documented: fopdoc, TREE]`

### What must match

1. Actor shadow silhouette, projection and fade.
2. No shadow where the original has none; adding world shadows is a visual difference, not an improvement.
3. Shadow filter and resolution effects; a sharper shadow is not parity.
4. Canopy darkening position, radius and composite over the loaded grid.
5. Shadow interaction with alpha-tested foliage and first-person models.

## SpeedTree

### Data

`.spt` is the SpeedTree format. A SpeedTree tree is generated from a parameter set rather than shipped as a vertex mesh, and the `.spt` file is that parameter set. `[documented: SpeedTree Documentation; GECK, BSA Files]` The `TREE` record names the model, supplies leaf texture, seeds, leaf curvature and angles, branch and leaf dimming, shadow radius, rock and rustle speeds, and billboard width and height. `[documented: fopdoc, TREE]`

The retail install has ten `.spt` files under the mesh archive's tree directory. `[observed: Formats and DLC](formats-dlc.md#spt-trees)`

### Drawing

- The full tree is generated by the SpeedTree runtime from the parameter set, then drawn with branch, frond and leaf shaders. `[documented: SpeedTree Documentation; GECK, NIF Block Types]` The leaf path is two-sided and alpha-tested; the branch path is opaque. `[decomp lead: SH/SpeedTreeLeafShader, SpeedTreeFrondShader, SpeedTreeBranchShader]` `[hypothesis]`
- The tree billboard path uses the `BNAM` dimensions and the `Tree Billboard` flag. `[documented: fopdoc, TREE; nif.xml, BSShaderFlags]`
- Distant trees are object LOD in Fallout: New Vegas; TreeLOD was not used to build the shipped LOD. `[documented: GECK, World Spaces]`
- Tree distance rings and the `f*TreeLoadDistance` settings are owned by [World](world.md#distant-terrain-and-lod). The renderer must draw the correct ring and billboard at the chosen distance. `[documented: GECK, INI Settings]`
- `bForceFullLOD`, `fLODTreeMipMapLODBias` (-0.75) and `fLocalTreeMipMapLODBias` (-0.25) affect distant and local tree sampling. `[documented: GECK, INI Settings]`
- Wind bends branches and leaves; the record carries rock and rustle speeds. `[documented: fopdoc, TREE]`

### Implementation boundary

No public specification of the `.spt` field layout or the tree generation algorithm was found. `[hypothesis: the layout is proprietary]` [Formats and DLC](formats-dlc.md#spt-trees) records the project's position on the format. A substitute tree generator can look plausible, but it cannot be pixel parity. It is a known difference with an owner and an expiry, not a completed tree path. Full parity needs a compatible SpeedTree runtime or a reconstruction that passes the same perceptual checks on the shipped trees.

## FaceGen

### Data and assembly

Head meshes are assembled at runtime from a base head NIF, the race and NPC FaceGen coefficients, and `.tri`, `.egm` and `.egt` data. `[documented: FaceGen SDK, File Formats; GECK, TRI Files]` [Formats and DLC](formats-dlc.md#facegen) records the asset inventory. The `TRI` file holds the base mesh, UVs and morph targets; `EGM` holds shape modes; `EGT` holds texture modes; `CTL` holds controls and densities; `FIM` holds a UV remap for a detail texture. `[documented: FaceGen SDK, File Formats; GECK, TRI Files]`

The head morph names include the visemes, expressions, blinks, squints and look directions documented by the GECK. `[documented: GECK, TRI Files]` The FaceGen coefficients are the standard 50 symmetric shape, 30 asymmetric shape and 50 texture values. `[documented: FaceGen SDK, File Formats]`

### Shading

- The `FaceGen` shader flag enables the FaceGen path and fake subsurface scattering; without it the skin uses the ordinary lit path. `[documented: GECK, NIF Shader Properties]`
- Eye environment mapping uses a fixed eye cube map with no distance fade or scale and disables specular. `[documented: GECK, NIF Shader Properties]`
- `bUseEyeEnvMapping` defaults to 1, `bFaceMipMaps` to 1, `bFaceGenTexturing` to 1, `bFixFaceNormals` to 0 and `uiEGTClampSize` to 30. `[documented: GECK, INI Settings]`
- `bLoadFaceGenHeadEGTFiles` defaults to 0. A head that relies on EGT texture morphs will not show them unless the setting is on; the oracle must record it. `[documented: GECK, INI Settings]` `[hypothesis: the setting gates EGT texture morphs]`
- The head, hair, eyes and head parts are separate models attached to the head node. `[decomp lead: FG/BSFaceGenManager_AttachHairToHead, CreateEyeGeometry, BuildCharacterParts]` `[hypothesis]`
- Face morphs update over time, not instantly; `ModifyFaceGen` is documented as taking a second or two. `[documented: GECK, ModifyFaceGen]`

### What must match

1. Head silhouette and feature placement after applying the shape modes.
2. Skin tone after applying the texture modes.
3. Eye, teeth and hair placement and materials.
4. Subsurface scattering and the skin dimmer.
5. Normal correction; `bFixFaceNormals` changes the result.
6. Lip-sync visemes and expression blends at the same times.
7. The EGT loading default and the texture clamp size.

The file formats are public, but the runtime assembly, skinning and morph update are not. A clean-room FaceGen path has to reproduce the observable head, not just parse the files.

## Grass

Shader grass is a separate scatter path from SpeedTree. It uses `TallGrassShaderProperty`, with vertex lighting, uniform scale, fit slope and billboard or env-map fade flags. `[documented: GECK, NIF Shader Properties]`

The documented controls are `bDrawShaderGrass` 1, `b30GrassVS` 0, `fGrassStartFadeDistance` 3733.33, `iMinGrassSize` 80, `fGrassWindMagnitudeMin` 5 and `fGrassWindMagnitudeMax` 125. `[documented: GECK, INI Settings]`

Grass placement is generated from the landscape and region data. [World](world.md#regions) owns the region side. The renderer must match density, slope fit, wind, fade and alpha test; a denser or taller grass field is a visual difference, not an improvement. `[hypothesis: placement uses landscape texture and region data]`

## Water

### Draw path

The water surface is a mesh with a water material. Placed water uses `WaterShaderProperty`. `[documented: nif.xml; GECK, NIF Block Types]` Automatic water is generated from the terrain and treated as placeable water. `[decomp lead: ECL/LoadCellData, AW/GeneratePlaceableWater]` `[World](world.md#water)` `[hypothesis]`

Water rendering needs:

- a reflection source: a mirrored planar pass or a screen-space sample;
- a refraction source: a scene colour sample or a planar refraction pass;
- a depth or thickness term for shallow-to-deep colour and underwater fog;
- a noise normal map with two or more scrolling layers;
- fresnel, reflectivity, distortion, sun power, shininess, light radius and brightness from the water type;
- a stencil or clip plane so the surface does not draw above the waterline;
- a separate underwater path when the camera is submerged;
- a wading-water quad path with its own texture resolution and quad size;
- LOD water at the worldspace's LOD water height and type.

`[documented: GECK, WaterType; fopdoc, WATR]` [World](world.md#water) owns height, type selection and automatic-water generation.

Reflection and refraction thresholds, surface counts, reflection target size and the group height range are owned by [World](world.md#water). The draw path adds the blur and displacement controls: `iWaterBlurAmount` 4, `bUseWaterReflectionBlur` 1, `bUseWaterDisplacements` 1, `fSurfaceTileSize` 2048, `fRefractionWaterPlaneBias` 3 and `iWaterNoiseResolution` 256. `[documented: GECK, INI Settings]`

Draw-path constraints:

- A missing water noise texture is documented to crash the game; validate it at load. `[documented: GECK, World Spaces]` [World](world.md#water) records the same failure mode.
- The original draws water with stencil work and a water-depth pass. `[decomp lead: WAT/DrawWater, EndWater, BSRenderState_SetStencilFunc; BM/BSSM_RENDER_WATER_DEPTH]` `[hypothesis]`
- Reflection and refraction may be planar or screen-space. The original's exact method is not public; the settings imply render targets and a blur. `[hypothesis]`

### What must match

1. Waterline against the terrain, with the documented automatic-water failure mode when the default height is too low.
2. Reflection content, orientation and blur.
3. Refraction distortion and depth-based colour.
4. Fresnel and reflectivity at grazing angles.
5. Noise layer scale, direction and speed.
6. Underwater fog and the underwater colour grade.
7. LOD water seam and the `No LOD Water` flags.
8. Grouping of surfaces by plane and water form, using the height band owned by [World](world.md#water).

## Sky

### Sky objects

The sky is built from NIF objects with `SkyShaderProperty`. The documented object types are sky texture, sun glare, sky, clouds, stars and moon/stars mask. `[documented: nif.xml, SkyObjectType]`

A weather record supplies six time-of-day colour sets and the fog, cloud, wind, sun, precipitation and thunder parameters. [World](world.md#weather-sky-and-image-space) owns the field list and the selection and blending rules. The renderer consumes the four cloud layers, the sun colour and glare size, the star colour, and the precipitation fade points. `[documented: fopdoc, WTHR; GECK, Weather]`

**Current slice.** The gradient dome is a per-pixel shader. The original builds the sky from `Meshes\Sky\Atmosphere.nif` plus a `SkyShader` sky quad; `Sky::UpdateColors` fills the ten `SkyColor` slots, `Atmosphere::Update` copies three of them into the shader's `Color0`, `Color1` and `Color2` vertex constants, and the shader also receives the eye position. The original therefore blends three weather colours across the atmosphere mesh's vertices. This slice uses the same three-colour structure (upper, horizon, lower) but evaluates the blend per fragment from the view ray, so a low-poly dome cannot show faceted colour edges. The background clear colour is the weather fog colour, matching `Renderer::SetBackgroundColor(SkyColor[1])`. NIF sky objects, clouds, stars, the sun disc, moons and precipitation are deferred. `[decomp: SKY/Sky::UpdateColors, WAT/Atmosphere::SetAtmosphere, WAT/Atmosphere::Update, SKY/SkyShader::SetupGeometryConstants, SKY/SkyShader::CreateConstantMaps]`

### Drawing

- The sky is drawn behind the world, usually without depth write. The atmosphere, sun glare, sky dome, clouds, stars and moon mask are separate objects with their own shaders. `[decomp lead: SKY/Sky::Update, Sky::Render, skyobject.cpp]` `[hypothesis]`
- Cloud layers scroll at the weather's layer speeds and blend between weathers. `[documented: GECK, Weather]` `[decomp lead: SKY/clouds.cpp]` `[hypothesis]`
- Stars rotate with the sky and fade with weather and time of day. `[decomp lead: SKY/stars.cpp]` `[hypothesis]`
- The sun disc and glare use the weather's sun colour and `fSunGlareSize` (800) and `fSunBaseSize` (750). `[documented: GECK, INI Settings; GECK, Weather]`
- Two moons use the climate's phase lengths and weather colours; the moon texture changes with phase. `[documented: fopdoc, CLMT]` [World](world.md#weather-sky-and-image-space) owns the phase and clock rules. `[decomp lead: SKY/moon.cpp]` `[hypothesis]`
- Precipitation is a weather-driven particle or shader effect with fade-in and fade-out points. `[documented: GECK, Weather]` `[decomp lead: SKY/precipitation.cpp]` `[hypothesis]`

### What must match

1. Horizon, lower-sky, upper-sky and fog gradients at the same time of day.
2. Sun position, colour, disc size and glare.
3. Cloud layer count, texture, scroll speed, blend and weather transition.
4. Star field rotation and brightness.
5. Moon position, phase and texture.
6. Precipitation type, density and fade.
7. Sky colour contribution to fog, water reflections and ambient light.
8. Interior, fake-exterior and full sky modes; the mode changes what updates. `[decomp lead: TES/UpdateSkyModeForCell]` [World](world.md#sky-mode) `[hypothesis]`

## LOD

### Per-NIF LOD

`NiLODNode` selects exactly one child. The selection is either a distance range (`NiRangeLODData`) or a screen proportion (`NiScreenLODData`). The range data has a LOD centre, a level count and a min/max range per child; the screen data has a bound and a proportion per child. `[documented: GECK, NiLODNode]`

`BSFadeNode` fades a whole object by distance unless `No Fade` is set. `[documented: GECK, NIF Block Types; GECK, NIF Shader Properties]` The documented fade settings are `iFadeNodeMinNearDistance` 500, `fFadeOutTime` 2, `fFadeInTime` 44593, `fDistanceMultiplier` 1 and `fLODBoundRadiusMult` 10. `[documented: GECK, INI Settings]` The unit and meaning of `fFadeInTime` are not established; the value is not a plausible duration in seconds. `[hypothesis]`

### World LOD

Object LOD, terrain LOD, tree LOD, LOD water and imposters are owned by [World](world.md#distant-terrain-and-lod). The render-side requirements are:

- draw the correct LOD block for the distance or screen proportion;
- cross-fade or pop at the same boundary;
- keep object and terrain LOD aligned at cell seams;
- use `DistantLODShaderProperty` and `BSDistantTreeShaderProperty` for their families;
- respect `bUseDistantTrees`, `bUseDistantObjectBlocks`, `bKeepLowDetailTerrain` and the tree distance rings;
- draw tree billboards with `BNAM` width and height and the tree billboard shader;
- keep imposters at full detail until the region edge, with the documented freeze and border failure modes.

`[documented: GECK, World Spaces]` [World](world.md#distant-terrain-and-lod) owns the distance settings and transition rules.

### Texture LOD

`iTexMipMapSkip`, `iTexMipMapMinimum`, `iMaxAnisotropy`, `fLODTreeMipMapLODBias` and `fLocalTreeMipMapLODBias` change texture sampling independently of geometry LOD. `[documented: GECK, INI Settings]` A parity check that fixes geometry LOD but not texture LOD can still fail on distant surfaces.

### What must match

1. The selected LOD child at a fixed camera pose.
2. The transition distance or screen proportion.
3. The fade curve and duration.
4. Object, terrain and tree LOD alignment.
5. Billboard size and orientation.
6. Texture mip and anisotropy.
7. Imposter lifetime and region edge.
8. No missing or doubled object at a transition.

## Visual-parity tolerances

[Acceptance](acceptance.md#images) owns the image tiers and the canonical tolerance table. This section adds the renderer-specific observables and the controls a render comparison needs.

### Data is exact before pixels

A render check starts with a draw inventory at a frozen pose and fixed time. The inventory is exact:

- every visible shape, its mesh, material and shader family;
- the resolved texture slot for every map;
- the shader flags that change the image;
- the render pass and sort group;
- the active LOD child and fade alpha;
- the light list per object;
- the shadow casters and receivers;
- the decals and their projection;
- the particle emitters and their birth state;
- the image-space stack and its parameters;
- the camera, viewport, FOV convention, near and far;
- the selected shader package.

If the inventory differs, an image comparison is not actionable.

### Feature observables

Starter values for calibration. They are not accepted until oracle-to-oracle spread is measured under [Acceptance](acceptance.md#tolerances).

| Feature | Observable | Provisional tolerance |
| --- | --- | --- |
| Geometry and silhouette | Coverage mask at a fixed pose | IoU at least 0.98; edge alignment within 2 px |
| Opaque material | Flat-lit patch colour | Perceptual colour difference at most 2 ΔE2000 in the patch |
| Alpha and foliage | Coverage and sort order | Coverage IoU at least 0.98; no order inversion on the control scene |
| Actor shadow | Silhouette and penumbra | IoU at least 0.97; penumbra profile correlation at least 0.95 |
| Canopy shadow | Darkening mask over one cell | IoU at least 0.95; centroid within 2 px |
| Decal | Position, extent and orientation | Centroid within 1 px; extent within 5 percent |
| Particle | Emission count, lifetime and coverage | Count and lifetime within 5 percent; coverage IoU at least 0.95 |
| Water | Shoreline, reflection offset and colour | Shoreline within 2 px; reflection within 2 px; colour at most 3 ΔE2000 |
| Sky | Gradient, cloud mask, sun and moon | Gradient at most 2 ΔE2000; cloud IoU at least 0.95; centroid within 2 px |
| FaceGen | Head silhouette, features and skin | Silhouette IoU at least 0.98; eye and mouth landmarks within 2 px; skin at most 3 ΔE2000 |
| LOD | Selected child and transition distance | Exact at a fixed pose; transition distance within 5 percent |
| Post-process | Whole frame and bloom profile | SSIM at least 0.98; luminance histogram within 2 percent; bloom profile correlation at least 0.95 |
| Whole frame | Acceptance image tier | The `pixel`, `perceptual` or `structural` tier in [Acceptance](acceptance.md#images) |

The `structural` tier is not render parity. A release that claims visual parity must pass `perceptual`, and a deterministic same-pipeline fixture should pass `pixel`.

### Controls

Fix and record:

- resolution, window mode and present interval;
- FOV convention and aspect;
- camera pose and free-camera state;
- game time, weather, climate and region;
- image-space stack and modifier durations;
- shadow mode, resolution, filter and actor counts;
- water reflections, refractions, blur and displacement;
- particle density, precipitation and wind;
- LOD distances and texture mip bias;
- MSAA, transparency multisampling, anisotropy and gamma;
- the selected shader package and GPU vendor.

A check that cannot fix these cannot be `pixel`. It can still be `perceptual` or `structural` if the scenario declares the variation.

### Known differences

- The slice's `StandardMaterial`, AcesFitted tonemap, flat sky and fixed light are known differences from [ADR 0007](../adr/0007-render-baseline.md). They are not evidence about the original.
- A reimplemented shader is a known difference until it passes the perceptual tier on the reference scenes.
- A SpeedTree substitute is a known difference unless it uses a compatible runtime.
- A FaceGen substitute that bakes or approximates morphs is a known difference.
- No world-geometry shadow map is parity, not a known difference, if the actor-only reading is confirmed.
- Higher resolution, sharper shadows, extra anti-aliasing, added ambient occlusion and modern tonemapping are not parity. They must be off in a parity comparison or declared as a difference with an owner.

## Candidate checks before design

Each probe is small and produces one expected value.

1. **Actor-only shadows.** Capture a scene with a building, a tree and an actor, with `bDrawShadows` on and off. Confirms that only the actor's shadow disappears.
2. **Shader package.** Run the same scene on two GPU vendors or force two packages, and compare. Confirms whether package choice changes the image and which package the oracle used.
3. **Alpha order.** Place two overlapping alpha planes and one `BSOrderedNode` at a fixed pose. Confirms the sort order and the effect of the ordered bound.
4. **Z prepass.** Capture alpha-tested foliage with and without the documented alpha combination. Confirms when the prepass is selected.
5. **Material path.** Capture the same mesh with `BSShaderPPLightingProperty` and with `NiTexturingProperty` only. Confirms whether the legacy path renders in retail.
6. **Specular colour.** Compare a mesh with a non-zero `NiMaterialProperty` specular colour against one with zero. Confirms the GECK's statement that it is unused.
7. **Decal depth.** Fire at a wall at a grazing angle. Confirms depth bias, fade distance and whether the decal clips.
8. **Decal limit.** Sustained fire on one actor and one wall. Confirms `uMaxSkinDecalPerActor`, `iMaxDecalsPerFrame` and the fade order.
9. **Particle order.** Place two emitters with different blend modes at a fixed time. Confirms sort order and depth interaction.
10. **Water reflection.** Put a bright object beside a water plane and capture the reflection. Confirms planar versus screen-space, orientation and blur.
11. **Water depth.** Walk into water and capture the surface, underwater view and shoreline. Confirms the stencil/clip rule and underwater fog.
12. **Sky transition.** Force two weathers and capture the blend at fixed game hours. Confirms cloud, colour and fog interpolation.
13. **Image-space stack.** Apply a tint modifier and a radial blur modifier together. Confirms effect order and duration.
14. **LOD transition.** Walk toward a `NiLODNode` object and record the distance where the child changes. Confirms range versus screen-proportion selection.
15. **Tree billboard.** Compare a SpeedTree tree at full detail and at the billboard distance. Confirms `BNAM` sizing, orientation and mip bias.
16. **FaceGen morph.** Change one shape coefficient and one texture coefficient, and capture the head. Confirms morph application, normal correction and skin tone.
17. **Gamma.** Capture the same scene at `fGamma` 0.6 and 1.0. Confirms the default and whether the ramp is applied in the renderer or the shader.
18. **Canopy shadow.** Remove one tree and compare one cell's darkening. The mask model is owned by [World](world.md#canopy); this probe confirms the render-side composite.
19. **Grass.** Toggle `bDrawShaderGrass` and `b30GrassVS` at a fixed pose. Confirms density, slope fit, wind and fade distance.

## Open questions

- Which GPU vendor and shader package is canonical for the oracle? Does the package change the image enough to be a scenario dimension?
- Is the world draw order in this page correct? Which pass owns terrain, decals and water?
- Does retail use one shadow map atlas or one map per actor? What projection and filter does `iShadowMode` select?
- Is the actor-only shadow reading correct, or does any world geometry cast a shadow map?
- What is the exact alpha-sort key and tie-break? Can a different stable order be visually equivalent?
- Which NIF blocks are actually rendered in retail: is `NiTexturingProperty` ignored, and is `NiMaterialProperty` specular colour really unused?
- Are all lit surfaces per-pixel, or do some fall back to vertex lighting?
- What is the exact HDR and bloom chain, and where is the final gamma ramp applied?
- How do `IMAD` multiply/add tracks compose when several modifiers are active?
- Is water reflection planar or screen-space? What are the reflection/refraction target formats and pass order?
- What geometry and shader does the sky dome use, and how many cloud layers are actually drawn?
- What are the units of `fFadeInTime` and the LOD fade curve?
- Does `iShadowMode` change the shader permutation, and which modes ship in the vanilla packages?
- Is SpeedTree a licensed runtime path, a substitute, or out of scope until a known difference is accepted?
- Is FaceGen assembled and morphed at runtime, or can a baked head pass the perceptual tier?
- Are particles CPU-simulated with a fixed step, and can their RNG be fixed for an `exact` lane?
- What is the decal depth-bias rule, and how does it interact with the Z prepass?
- How is first-person geometry separated from the world depth range, and does it receive shadows?
- Is grass a NIF mesh path, a shader grass path, or both, and how does `b30GrassVS` change the result?
- Which render settings are canonical when the GECK page and the launcher presets disagree, such as `fGamma` and `fShadowLODStartFade`?

## Sources

### Public documentation

- [GECK: NIF Shader Properties](https://geckwiki.com/index.php?title=NIF_Shader_Properties) — property families, texture slots, flag descriptions, Lighting30 shader model.
- [GECK: NIF Block Types](https://geckwiki.com/index.php?title=NIF_Block_Types) — node and property roles, `NiTexturingProperty`, `NiMaterialProperty`, `NiShadeProperty`, `NiSpecularProperty`, particles, sky and water properties.
- [GECK: BSA Files](https://geckwiki.com/index.php?title=BSA_Files) — `.spt`, FaceGen and other asset types carried by the archives.
- [GECK: NIF NiAVObject Flags](https://geckwiki.com/index.php?title=NIF_NiAVObject_Flags) — visibility, culling, fade, decal and shadow flags; the engine does not use Gamebryo's sorters.
- [GECK: NiLODNode](https://geckwiki.com/index.php?title=NiLODNode) — range and screen LOD data.
- [GECK: ImageSpace](https://geckwiki.com/index.php?title=ImageSpace) — HDR, bloom, get-hit, night-eye and cinematic parameters.
- [GECK: ImageSpace Modifiers](https://geckwiki.com/index.php?title=ImageSpace_Modifiers) — animatable modifiers, blur, double vision, radial blur, depth of field.
- [GECK: EffectShader](https://geckwiki.com/index.php?title=EffectShader) — membrane and particle shader fields.
- [GECK: ImpactData](https://geckwiki.com/index.php?title=ImpactData) and [ImpactDataSet](https://geckwiki.com/index.php?title=ImpactDataSet) — decal fields, placement, limits.
- [GECK: WaterType](https://geckwiki.com/index.php?title=WaterType) — colour, displacement, noise, reflectivity, distortion, fresnel, sun power and shininess.
- [GECK: Weather](https://geckwiki.com/index.php?title=Weather) — colour sets, fog, clouds, precipitation, thunder and the retired HDR tab.
- [GECK: World Spaces](https://geckwiki.com/index.php?title=World_Spaces) — object LOD, tree LOD, LOD water, auto-water failure modes.
- [GECK: TRI Files](https://geckwiki.com/index.php?title=TRI_Files) — head mesh and morph names.
- [GECK: ModifyFaceGen](https://geckwiki.com/index.php?title=ModifyFaceGen) — expression, phoneme and modifier IDs; update delay.
- [GECK: INI Settings](https://geckwiki.com/index.php?title=INI_Settings) — rendering defaults, shadow, decal, water, LOD, grass and FaceGen settings.
- [Fallout Wiki: Gamebryo](https://fallout.wiki/wiki/Gamebryo) — Gamebryo 2.2 in Fallout 3 and New Vegas.
- [PCGamingWiki: Fallout: New Vegas](https://www.pcgamingwiki.com/wiki/Fallout%3A_New_Vegas) — Direct3D 9.0c, 32-bit, SpeedTree middleware.
- [NIF File Format Library](https://www.niftools.org/nifxml/) — `BSShaderFlags`, `BSShaderFlags2`, `SkyObjectType`, `SkyShaderProperty`, `WaterShaderProperty`, `DistantLODShaderProperty`, `BSDistantTreeShaderProperty`, `TallGrassShaderProperty`, `TileShaderProperty`, particle blocks.
- [fopdoc: Fallout: New Vegas records](https://tes5edit.github.io/fopdoc/FalloutNV/Records.html) — [IMGS](https://tes5edit.github.io/fopdoc/FalloutNV/Records/IMGS.html), [IMAD](https://tes5edit.github.io/fopdoc/FalloutNV/Records/IMAD.html), [WATR](https://tes5edit.github.io/fopdoc/FalloutNV/Records/WATR.html), [WTHR](https://tes5edit.github.io/fopdoc/FalloutNV/Records/WTHR.html), [TREE](https://tes5edit.github.io/fopdoc/FalloutNV/Records/TREE.html), [EFSH](https://tes5edit.github.io/fopdoc/FalloutNV/Records/EFSH.html), [IPCT](https://tes5edit.github.io/fopdoc/FalloutNV/Records/IPCT.html), [DODT](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/DODT.html), [TXST](https://tes5edit.github.io/fopdoc/FalloutNV/Records/TXST.html), [LGTM](https://tes5edit.github.io/fopdoc/FalloutNV/Records/LGTM.html), [CLMT](https://tes5edit.github.io/fopdoc/FalloutNV/Records/CLMT.html).
- [FaceGen SDK: File Formats](https://facegen.com/dl/sdk/doc/manual/fileformats.html) — CTL, EGM, EGT, TRI and FG layouts.
- [FaceGen SDK: Mesh Integration](https://facegen.com/dl/sdk/doc/manual/meshintegration.html) — statistical shape and colour models, morph targets.
- [SpeedTree Documentation](https://docs.speedtree.com/) — tree and billboard concepts.
- [Microsoft: D3DRENDERSTATETYPE](https://learn.microsoft.com/en-us/windows-hardware/drivers/ddi/d3d9types/ne-d3d9types-_d3drenderstatetype) — Direct3D 9 render states.

### Repository pages

- [NIF geometry and material blocks](../formats/nif-geometry.md) — block layout, shader flags, conversion contract.
- [DDS textures](../formats/dds-textures.md) — formats, mips and cube maps.
- [Terrain heightmap data](../formats/terrain-land.md) — land layout, seams and textures.
- [Runtime](runtime.md) — frame, render/present phase and post-swap work.
- [World](world.md) — water, weather, sky, image-space selection, LOD, canopy and regions.
- [Formats and DLC](formats-dlc.md) — asset inventory and archive rules.
- [Acceptance](acceptance.md) — oracle, image tiers, tolerances and known differences.
- [ADR 0005](../adr/0005-nif-contract.md) and [ADR 0007](../adr/0007-render-baseline.md) — NIF contract and current render baseline.

### Decompilation leads

Paths are relative to the decompilation root. They locate behaviours only; none is a name to copy into product code, and none establishes a fact without an oracle or public-documentation check.

- `bsshader/bsshadermanager.cpp` — shader selection, GPU vendor classification, shader package naming, render modes, shadow-map count.
- `bsshader/bsshaderaccumulator*.cpp`, `bsshader/bsbatchrenderer.cpp` — pass accumulation, alpha depth, sorted groups, immediate passes, state changes.
- `bsshader/bs*shader*.cpp`, `bsshader/shadowscenenode.cpp` — per-family shaders, shadow light shader, lighting30 variants.
- `bsshader/renderer.cpp` — renderer initialisation, gamma, device settings, Eyefinity.
- `bsshader/imagespacemanager.cpp`, `bsshader/imagespaceeffect*.cpp` — post-effect families and management.
- `fallout_shared/bgsdecalmanager.cpp`, `fallout_shared/bgsdecalnode.cpp` — decal emitters, validity, fade and LOD.
- `fallout_shared/teswater.cpp`, `fallout_shared/bgsplaceablewater.cpp`, `fallout_shared/teswaterform.cpp` — water draw, stencil, reflection/refraction and depth.
- `fallout_shared/sky/` — sky, atmosphere, clouds, stars, sun, moons, precipitation and texture management.
- `fallout_shared/speedtree/` — tree manager, model, node and SpeedTree runtime calls.
- `fallout_shared/facegen/` — head assembly, hair, eyes, character parts, morphs and normals.
- `gamebryo2.2/corelibs/nimain/` — scene graph, properties, geometry data and NIF stream.
