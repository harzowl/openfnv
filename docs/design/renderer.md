# Renderer

This design follows [ADR 0014](../adr/0014-bevy-first-renderer.md), which supersedes the custom wgpu phase in [ADR 0011](../adr/0011-renderer-parity-contract.md). The retail path is a D3D9 Gamebryo renderer; OpenFNV uses Bevy's renderer.

## Seams

- `openfnv-render` is the Bevy renderer. It extracts the scene, turns it into Bevy `Mesh`, `Image`, `WorldMaterial` and `TerrainMaterial` assets and entities, and owns the camera, lights, sky dome and render plugin.
- `openfnv-host` is the app host: window, input, schedules and the session plugin. It depends on `openfnv-render`.
- Bevy owns the wgpu device, surface, pipelines and draw order. Raw wgpu is used only where Bevy has no equivalent, with the reason recorded at the call site.

## Material state

`openfnv-render` maps a NIF material to `RenderMaterial`: shader model, blend factors, alpha test, depth state, cull mode, texture paths and the `No_Transparency_Multisampling` shader flag. `WorldMaterial` wraps `StandardMaterial`, keeping its bind group and texture state, and applies the NIF alpha rules in its fragment shader.

A material with both alpha test and blending discards fragments that fail the comparison and blends the survivors by their alpha, as the retail renderer does for vulture and foliage models. Blending becomes the Bevy `AlphaMode::Blend` pipeline, an unblended alpha test keeps `AlphaMode::Mask`, unlit becomes `unlit`, and cull mode becomes the Bevy face setting. The mesh carries a diffuse texture index and vertex colours.

## Anti-aliasing

The camera uses multisample anti-aliasing selected by `graphics.antialiasing`: off, 2x, 4x or 8x, matching the retail `iMultiSample` choices. The renderer does not add temporal or post-process anti-aliasing; parity stays with MSAA.

Transparency multisampling is enabled automatically for any MSAA setting above off. Alpha-tested world materials use MSAA coverage instead of a hard alpha test while keeping their NIF blending. Coverage follows the retail Direct3D 9 behavior: the alpha-test threshold is not used.

Comparisons `Always`, `Greater`, `NotEqual` and `GreaterEqual` draw coverage directly from the fragment alpha, while `Less`, `Equal`, `LessEqual` and `Never` draw nothing. A material whose NIF shader sets `No_Transparency_Multisampling` keeps its alpha test.

`WorldMaterial` keeps the standard material bind group and selects the coverage pipeline. Its fragment shader writes a deterministic sample mask from fragment alpha or discards, without Bevy's sharpened alpha-to-coverage ramp or driver coverage dithering.

`WorldMaterial` also supplies a vertex shader matching Bevy's standard mesh vertex output, with its perspective attributes marked `centroid`. Subpixel-thin world triangles, such as the cart's board edge faces, otherwise extrapolate UVs and vertex colours far outside the primitive when MSAA shades a partially covered pixel at its centre, producing black and bright speckles along seams.

The in-game Graphics settings page can change the sample count live; the camera and world materials update without rebuilding the cell. `display.vsync` selects vsync or unsynchronized presentation and updates the primary window present mode live. `RenderSettings` wraps the loaded settings tree, and the renderer derives MSAA, coverage and present mode from the declared fields.

## Terrain

Landscape quadrants become four flat-index meshes: 17 by 17 vertices per quadrant, counter-clockwise triangles, world-space positions from the cell grid and 128-unit sample spacing, normals from `VNML` with an up fallback and cell-tiled UVs. A texture repeats every 256 units, 16 times across a cell, matching the original `4 / fLandTextureTilingMult` with the default multiplier of 2. `terrain_meshes` returns no meshes when the landscape has no heights.

Each quadrant starts from its `BTXT` base texture and applies up to six `ATXT` alpha layers with their sparse `VTXT` weights. A quadrant without a `BTXT` base and an alpha layer whose texture form ID is zero both use the engine default `Landscape\DirtWasteland01.dds` path before merging. Duplicate texture paths merge their weights case-insensitively, alpha layers that duplicate the base are dropped, and the base weight is `clamp(1 - sum(alpha), 0, 1)`. When the alpha sum exceeds one the alpha weights are normalized to sum to one. The compacted palette is ordered base first, then the surviving alpha slots.

Shared quadrant and cell vertices use the south-west tile as their canonical owner: the owner tile for a world grid vertex is `((x - 1).div_euclid(16), (y - 1).div_euclid(16))`, so the vertex takes that owner quadrant's merged layer weights. This keeps both meeting meshes identical across quadrant and cell boundaries. The scene chunk cache key includes a digest of the cell's terrain layers and west/south boundary owners, so a cell rebuilds when a boundary neighbour changes.

`TerrainMaterial` blends up to sixteen diffuse layers with per-vertex weights carried as four `Float32x4` vertex attributes. It uses the mesh normal, vertex colour, active weather ambient and sunlight, and the cell or exterior fog formula, and draws opaque with no depth bias. The largest path union across the base game is fifteen layers; a modded quadrant above sixteen drops its least-used layers and logs a warning.

Terrain LOD loads the worldspace's `LODSettings\<name>.DLODSettings` file from `Fallout - Misc.bsa`. The file supplies the minimum, maximum and root LOD levels, the root cell bounds and the object-block level.

A quadtree rooted at the minimum cell and root level selects leaf nodes in south-west, north-west, south-east, north-east order. A node stops at the minimum level; otherwise it splits while it is above the maximum level, touches the loaded `uGridsToLoad` cell square, or has a flat distance to its square below its corner radius times `lod.split_distance_multiplier` (`fSplitDistanceMult`, 1.5 in the retail VeryHigh profile used by the oracle). Child worldspaces inherit the parent terrain manager when the parent LOD-use flag is set. `lod.display_lod_land` (`bDisplayLODLand`, default enabled) disables terrain LOD selection, while `lod.keep_low_detail_terrain` (`bKeepLowDetailTerrain`, default enabled) keeps out-of-window maximum-level nodes resident and hidden instead of retiring them.

Selected leaves load the retail `Meshes\Landscape\LOD\<worldspace>\<worldspace>.Level<level>.X<x>.Y<y>.NIF` terrain shape, its diffuse and normal maps, and the per-vertex morph heights in its `NiAdditionalGeometryData` block. The unshaded auxiliary child shape some LOD files carry is not a terrain draw. Normal maps and the shared `Textures\Effects\NoiseMap.dds` noise map use linear sampling; diffuse maps use sRGB sampling.

`TerrainLodMaterial` reproduces the retail distant-land shader. Vertices geomorph from their morph height toward their position using the parent-radius morph factor from `lod.morph_end_distance_multiplier` (0.65) to `lod.morph_start_distance_multiplier` (0.7), and every vertex inside the configured detail range is lowered by `lod.land_drop_amount` (`fLODLandDropAmount`, default 230). The detail range is the player cell's middle with half extent `uGridsToLoad * 4096 / 2 - 15` (10225 units for five loaded cells). The fragment shader insets the diffuse UV, blends a quarter from its parent's diffuse and normal maps over `lod.terrain_texture_fade_millis` (`uTerrainTextureFadeTime`, default 1000 ms), modulates by the noise at 1.75 times UV, lights the world-space normal map with the active weather ambient and sunlight, and applies the cell fog. No depth bias is applied to terrain LOD meshes.

`Vertex::from_mesh` bakes the NIF world transform into positions and transforms normals by the inverse transpose. The Bevy host converts the game's Z-up vertices, normals and camera to Bevy's Y-up frame.
Distant objects load the retail merged level-4 blocks from `Meshes\Landscape\LOD\<worldspace>\blocks\<worldspace>.Level4.X<x>.Y<y>.NIF` within `lod.block_load_distance` (125000) of the player, switching to the `.high` model past `lod.block_load_distance_low` (50000). `lod.use_distant_object_blocks` (`bUseDistantObjectBlocks`, default enabled) and `lod.display_lod_buildings` (`bDisplayLODBuildings`, default enabled) disable the distant-object block stream when cleared. Selection is nearest-first. Every drawable shape in the block NIF becomes its own prepared material and atlas; each `BSSegmentedTriShape` is split into one mesh for each segment, while an unsegmented shape stays one mesh with no cell mask. Segment `i` covers cell `(x + i / 4, y + i % 4)` and is hidden only for cells whose full-detail scene chunk is fully opaque, updated after the scene stream applies its chunks. The base game's 355 block NIFs each contain one drawable segmented shape with one material, and every segment flags byte is zero; the runtime rebuilds segment enable state from loaded cells, so file flags do not gate draws. Masking the whole loaded window before those chunks spawn makes distant objects vanish during movement and cell crossings, while masking opaque cells keeps both holes and overlapping geometry out of the hand-over. Newly requested blocks spawn hidden and the visible set swaps after the new target is ready, so leaving blocks and ordinary/high replacements remain visible until their replacement exists. Handover visibility uses the retail shader alpha-fade path with short transitions: chunks and object blocks fade in over 0.35 seconds and out over 0.5 seconds, chunks fade beneath the object LOD underlay, object blocks fade before release, and region-imposter meshes use the same short fade. Distances, thresholds, alpha technique and `BSFadeNode` timings remain retail-derived. Each shape's building atlas is its diffuse texture, and shader flag 2 bit `0x4` forces an alpha test with `Greater` 128 when the NIF carries no alpha property. Prepared blocks, their cell meshes, atlas textures and shape materials stream in and out under a small frame budget like the terrain LOD chunks.

## World scene

`WorldScene::build` turns the runtime cell window sized by `graphics.grids_to_load` into scene data: four terrain quadrants per cell first, then every enabled static reference whose model loads, including enabled persistent references whose position falls in the window. It resolves landscape textures through `LTEX`/`TXST` and static textures from the NIF material, all through `openfnv-assets`.

The parsed scene cache spans cell rebuilds, so repeated references and models reused by the next window are not parsed again. Every DDS source is kept once and referenced by index.

Missing texture paths are counted in `WorldScene::missing_textures` and logged once per path. Untextured materials keep the white default; a lit material whose named base texture cannot be loaded uses the engine's built-in normal-map fallback colour (`#8080ff`, or `#8080ff40` when shader flag `0x80` selects the normal-gloss variant).

The Bevy host builds `Mesh`, `Image`, `WorldMaterial` and `TerrainMaterial` assets from the scene, spawns one entity per mesh and drops leaving chunks under the retire budget. An interior cell has no landscape, so the scene has no terrain. Its static lighting comes from the cell's `XCLL` ambient and directional colours and directional rotation, and its background from the fog colour.

The `XCLL` fog near and far distances and falloff exponent drive distance fog in `WorldMaterial`. The retail validity rules replace an out-of-range far distance with 163840 and a missing far/near pair with 17 percent of far. A cell without `XCLL` keeps the neutral ambient, directional and black-fog fallback. The exterior sky dome is hidden inside interior cells, leaving the cell fog as the clear colour.

The collider window adds enabled persistent references by position exactly like scene extraction, so persistent props and load doors have collision. Initially-disabled references and references following a disabled enable-state parent are excluded from both. Doors use the same NIF collider path as statics.

## Placed references

`reference_transform` builds a column-vector translation-rotation-scale matrix from a reference's `Transform` and scale using the named pitch, roll and yaw fields with clockwise axis matrices in X, then Y, then Z order, matching `NiMatrix3::FromEulerAnglesXYZ`. `place_scene` returns borrowed placements that combine that transform with each NIF mesh's own world matrix without cloning geometry, so child meshes keep their local offsets and rotate with the reference.

A `SCOL` reference expands into its part placements; each part placement is composed with the reference transform before the NIF scene is placed. This is how a `REFR` turns a model in the mesh archive into a world-space mesh.

Every placed reference whose base form carries a renderable NIF model joins the same static placement, collision and scene-loading path. That covers statics and movable statics, doors, furniture (`FURN`), activators (`ACTI`, `TACT`), terminals (`TERM`), placeable water (`PWAT`), and item or clutter records (`CONT`, `MISC`, `LIGH`, `ALCH`, weapons, armor and other inventory bases) whose `MODL` names their placed mesh. This is how the opening couch, chair, Vig-o-matic and room clutter render with their shipped meshes. SpeedTree (`TREE`) records place their decoded `.spt` model paths through the same placement extraction; the NIF scene and collider consumers skip those non-NIF models until vegetation rendering lands under #30. Placed models use the retail `BSFadeNode` draw distances from `lod`. Each model's fade range starts at its model-local bound radius times `lod.bound_radius_multiplier` (10), capped at half the loaded cell window minus the radius and 2048. The near distance is `lod.fade_out_percent` (0.6) of that range, raised to `lod.minimum_near_distance` (500) with a far distance of at least twice it, and both scale by `lod.fade_distance_multiplier` (1). The camera distance is divided by the category multiplier (`lod.object_fade_multiplier` 15 for static objects, doors and collections; item and actor fields carry their retail VeryHigh values for those categories). A model's target alpha falls linearly from one at near to zero at far; nodes under 600 units radius snap visible above the fade-in threshold (0.7) and hidden below the fade-out threshold (0.3), while larger nodes step their material alpha over `lod.fade_in_seconds` (1.2) and `lod.fade_out_seconds` (2) at most 0.1 per frame and blend while below full alpha. The tree-load and grass-fade fields and the item and actor fade multipliers keep their retail profile values for those future categories.

References whose `XSRF` carries the `0x2` imposter bit skip distance fading and follow region-controlled visibility instead. On cell entry, teleport or save restore, the session collects every region that appears in the cell's `XCLR` list and contains the player position, then records the reference forms listed by those regions' imposter data. Spawned imposter meshes are hidden unless their owning reference is in that active set, and the visibility update runs each frame so changing the active set or spawning a cached chunk shows or hides them without rebuilding the chunk. Non-imposter references are unaffected.

## Actors

Runtime placed actors resolve their actor base, race body and head parts, hair model, eye texture, equipment and FaceGen data into CPU-skinned mesh entities. Their skeleton comes from the actor model's scene-node hierarchy. Each frame the actor syncs its reference transform from the session script and AI overrides, selects the active package idle or sex-appropriate locomotion clip, samples the KF sequence at the elapsed time with its accumulation root held at the loop-start pose, layers talking head motion when the actor speaks, and skins the body/head meshes; face and hair meshes carry bind-space geometry transformed by the posed head skin matrix (`boneWorld * inverseBind`) without reapplying their local NIF transform, and lower-jaw parts follow the host's sampled lip jaw value.

While an actor travels to a package destination its locomotion clip loops and the actor turns toward its heading; once it arrives it returns to its active package idle, or a default standing idle when none is assigned. Renderable armor items on the actor base contribute their sex-appropriate biped models plus `BIPL` armor-addon models (gloves and similar pieces) as skinned equipment over the race body, skipping items whose biped slots are already occupied and suppressing race body parts whose slots the worn equipment replaces. The first renderable weapon attaches to the skeleton `Weapon` bone (falling back to `Bip01 R Hand`). Head and face textures use the race part `ICON` override, eye meshes use the actor eye-colour texture, and `HCLR` tints the hair icon texture. Dismemberment `MeatCap` shapes are hidden on intact actors, and hair `NoHat`/`Hat` variants follow equipped headwear. Hair materials keep their authored NIF alpha blend state rather than replacing it with an opaque cutoff on the modern shader path. Head and face meshes load companion FaceGen `.egm` shape and `.tri` speech sidecars: `.egm` modes deform the bind mesh and `.tri` `.lip` phoneme differential morphs apply on top, with area-weighted normals recomputed from the triangle topology and degenerate triangles falling back to authored normals. Head and body skin textures multiply by the generated `.egt` modulation texture from the combined race and actor FaceGen values, with the body modulation coming from the race body `.egt` base. The appearance modal's offscreen preview renders the same race parts with real part skin, eye and hair textures using the same head skin matrix for face and hair attachments and samples the standing idle bind pose so the preview is not left in a T-pose.

## Camera

The Bevy `Camera3d` reads the horizontal world FOV from `fDefaultWorldFOV` (default 75 degrees) and converts it with the retail 4:3 tangent ratio: vertical FOV is `2 * atan(tan(horizontal / 2) * 0.75)`. Its near plane comes from `fNearDistance` (default 5). The session supplies the retail scene far distance: the interior cell clip distance with the 163840 validity limit, or the exterior `fNoLODFarDistanceMin`/`Max`/`Pct` mapping. The projection uses at least twice the sky radius so the camera-relative sky dome stays beyond the world instead of being pulled into the loaded cell window. Bevy's built-in tonemapping and debanding are disabled because the renderer's own image-space pass converts the linear scene to stored display values, applies the retail grade, clamps, dithers and returns linear light for presentation. The host aims the camera from the session transform: yaw turns the level forward vector and pitch raises the target, then the eye and look point convert to Bevy's Y-up frame. The 89-degree pitch clamp stops short of the singularity, so neither end rolls. During a player-initiated conversation the session's dialogue camera view supplies the same eye, the conversation partner's focused look point and the horizontally zoomed field of view read from the speaker head bound, skeleton head anchor and retail dialogue framing settings; scripted opening speech leaves the player's view unchanged, and the renderer applies that view's FOV to the projection until the conversation ends.

## Lighting and sky

`Sky` resolves the cell worldspace's active weather and blends its sky-upper, horizon, sky-lower, fog, ambient, sunlight and sun-disc colours for the current game hour. The session keeps the retail weather state:

- Each climate list and region list rolls a weighted weather by static chance or chance global.
- Entering an exterior cell selects its `XCLR` weather region by override and priority and keeps it until the next cell entry.
- An interior behaving like an exterior uses its `XCCM` climate and ignores region weather.
- A new climate clears the weather and override and shows its next roll at once.
- A forced weather wins over both climate and region, clears the selected region and replaces any transition immediately. `ReleaseWeatherOverride` releases only the forced override.

A normal weather change keeps the previous weather while `fWeatherTransMax` and `fWeatherTransMin` scale the transition duration from the incoming weather spread byte. `SetWeather` mid-fade accelerates the running transition by `fWeatherTransAccel + 1`.

Sky, cloud, sun-disc and sun-glare inputs mix the current and previous weather by that transition percentage. The lightning flash adds to ambient, sunlight and the first cloud layer, then clamps to the active weather `DATA` colour limits and fades over `fWeatherFlashDuration`.

It reads the climate's `TNAM` sunrise and sunset boundaries, extends the sunrise start and sunset end by `fDaytimeColorExtension`, and picks the two adjacent slots and weight: sunrise to night then day, high noon to day around midday, day to high noon toward sunset, sunset to day then night. Colours blend the raw weather bytes normalized by 255 without an sRGB conversion, matching the retail colour table.

The host maps the blended ambient and sunlight to `GlobalAmbientLight` and the directional light, and the fog colour to the clear colour. Outdoors the directional sunlight is multiplied by the resolved image-space sunlight dimmer; interior `XCLL` directional light stays unscaled.

Both lights use normalized retail weather colours directly as light multipliers. Bevy's camera exposure, Lambert diffuse factor and split-sum ambient term are compensated so one normalized weather colour produces one unit of received diffuse light; the original multiplies stored texture values by these normalized weather channels rather than sRGB-decoding the light colours.

Unlit weather, sky, cloud, sun, moon, star, fog and image-space colours are normalized display-space channel values, so the renderer decodes those to linear before feeding Bevy's linear pipeline. Exterior distance fog reads the weather `FNAM` day and night near/far distances and falloff powers, blends them by the extended sunrise/sunset day factor and the current/previous weather percentage, and applies the same formula as interior `XCLL` fog in `WorldMaterial`, terrain and distant-terrain shaders. The fog fraction is `1 - clamp((far - distance) / (far - near), 0, 1)^power`, raising the remaining clarity to the power as the engine's packed `(far, far - near, power)` parameters do, so fog starts smoothly at the near distance instead of stepping in.

The exterior sun direction follows the climate sunrise and sunset midpoints padded by half of `fSunAlphaTransTime`, with `fSunXExtreme`, `fSunYExtreme` and `fSunZExtreme` from the loaded game settings.

Each cell resolves its base image space from `XCIM`, or for exterior cells from the worldspace `INAM` chain while parent inheritance bit 5 is set, falling back to the default interior or exterior form. The base `IMGS` record supplies the shader enable bits, saturation, contrast pivot, contrast, brightness, tint and HDR parameters.

The climate timing selects two weather slots. The current and previous weather weights accumulate each slot's `IMAD` multiplier and additive tracks at time zero, substituting the neutral default modifier when a slot names no form. Weather values combine as `add + multiply * base`.

Tint combines the base and weather tints with alpha premultiplication and keeps the larger strength, and weather fade accumulates separately. The resolved image-space luminance ramp scales the stored output of the sky dome, cloud, sun, star and moon shaders, and the resolved sunlight dimmer scales outdoor directional sunlight.

Before presentation, the scene is converted to stored display values and run through the retail bloom chain:

- Four 4x downsamples, each the mean of four diagonal bilinear taps, reach the smallest level.
- A 1x1 adapted average luminance comes from that level's corners, eased by `1 - eye_adapt_speed^seconds` and length-clamped to the upper luminance clamp.
- A separable Gaussian bright-pass blur at the first downsample size uses the bright clamp and scale, with the average's channel sum carried in alpha.
- A final combine uses the adapted average to drive HDR exposure around `target_luminance`: `clamp(target_luminance / average, 0.5, 2.0)` brightens dark views, darkens bright views toward the target and scales bloom by `0.5 * exposure / target_luminance`.

With auto exposure off, the final combine adds bloom by `0.5 / max(average, target_luminance)` without scaling the scene. The scene renders into a floating-point main target. The same final pass then applies saturation, tint, contrast and brightness, fade, clamps to stored values, adds screen-space dither and converts back to linear light for presentation, avoiding quantization banding in smooth sky and halo gradients.

The adapted average persists across cells and exterior grid transitions, so crossing a cell boundary continues easing from the previous frame. Starting or ending a session clears the adapted average so the next active frame takes the current average directly, matching the retail adapted-light clear.

`graphics.auto_exposure` selects the engine's HDR image-space mode, not HDR display output. The average luminance eases over time with frame seconds scaled by 15 and clamped to 0..1 as the retail update does, then scales the scene against the target luminance, and HDR mode keeps its own bright-pass bloom. `graphics.bloom` selects standalone bloom without dynamic auto exposure.

The two modes conflict: enabling one disables the other, and HDR mode is on by default with standalone bloom off. With both off, only the cinematic grade remains.

The F4 debug panel's `debug.hdr_override` toggle and sliders override the resolved target luminance, luminance clamp, eye-adaptation speed, bright-pass clamp and scale, blur radius and exposure bounds while active. With the override off, the image-space uniform comes only from the resolved look and weather data.

The sky dome loads the retail `Meshes\Sky\Atmosphere.nif` and `Meshes\Sky\Clouds.nif` models instead of drawing an analytic gradient. A camera-relative root carries both, scaled so the atmosphere's 503-unit radius becomes the 100,000-unit sky radius. The retail dome is a shallow cap, so the scale keeps its surface beyond the loaded cells at every elevation and lets opaque terrain depth-test in front of it.

The atmosphere's `SkyShaderProperty` has kind 2. Its vertex colours are three blend masks and a vertical fade: red selects the weather horizon colour, green the sky-lower colour and blue the sky-upper colour, and alpha fades the dome out below the horizon. The renderer bakes the blended palette scaled by the image-space sky brightness into the mesh colour attribute, decodes it for the linear target and draws it unlit, double-sided and alpha-blended through `SkyAtmosphereMaterial`.

Atmosphere and cloud shaders write `frag_depth = 0.0` and their pipelines use `GreaterEqual` with zero depth bias, so every fragment depth-tests at the far plane behind all opaque terrain and world geometry. Their large negative `depth_bias` values are transparent sort biases only, ordering the atmosphere, stars, cloud layers, sun billboards and world effects. The retail clear colour comes from a full-screen far-depth quad; setting Bevy's clear colour to the fog colour covers the same gap.

The cloud model's four meshes are kind-3 layers in NIF order: cloud dome, clear horizon, overcast horizon and lower layer. Their source RGB is discarded and alpha is kept as the layer mask so each layer stays white and the material can tint it per frame.

Each layer takes its texture, blended colour and scroll speed from weather layer `i`; layers past the weather's `LNAM` count wrap to layer 0 for colour and speed, zero-layer weathers use the built-in per-slot colours, and a zero slot colour during a weather fade takes the other weather's colour.

A weather transition keeps the old texture as the base and blends the incoming weather's texture over it by the weather percentage, committing it when the fade ends. A weather with no texture or a texture that cannot be loaded keeps the current base texture, and a layer with no loadable base texture stays hidden instead of drawing the white fallback. The stored cloud tint and crossfaded texture are multiplied by the image-space sky brightness before decoding to linear.

The UV offset advances along V by `speed / 255 * 0.1 * wind / 255` turns per second, using the first `DATA` byte as wind. The texture cache decodes each DDS once, and `ONAM` drives the vertical scroll.

The sun disc and glare are camera-facing billboards at the sky radius. Their path comes from the retail triangle path scaled uniformly with the quads, using `fSunBaseSize` 750 and `fSunGlareSize` 800. The base uses the climate's `FNAM` texture, the blended weather sun-disc colour, the sunrise and sunset disc alpha ramp, source-alpha blending and a sort bias between the atmosphere and the first cloud layer.

The glare uses the climate's `GNAM` texture, substituting the non-HDR replacement only when `graphics.auto_exposure` is off and the climate names the default `Sky\SunGlare.dds`. It uses the weather glare byte from the fifth `DATA` byte multiplied by the disc alpha, display-space additive blending and a sort bias after the clouds.

Both billboards multiply their stored colour and texture output by the image-space sky brightness. The additive glare writes its stored display-space contribution directly into the linear working target, so the linear scene pass does not re-linearize and collapse the glow; the bright-pass bloom then spreads the blown-out core into its halo. Both are unlit, double-sided and depth-tested behind opaque geometry.

Because their screen-aligned plane can pass near the eye when the sun is near perpendicular to the view, they use a dedicated sky billboard material that writes far-plane depth instead of relying on the GPU float depth-bias scale. Opaque world geometry always occludes them while their transparent sort bias keeps the sky layer order.

Glare scale moves toward the unoccluded fraction squared at `fSunReduceGlareSpeed` 4 and is culled below `fSunMinimumGlareScale` 0.25. The retail occlusion query renders the sun base quad with its scale divided by 25, counts depth-visible fragments up to a 1500-pixel cap, and treats fewer than 10 visible pixels as full occlusion. The renderer draws that same shrunken camera-facing quad after the main scene against the active view depth buffer without writing depth or colour, records a hardware occlusion query around the draw, resolves it to a readback buffer, and reads the sample count back on later frames. A three-slot accumulator mirrors the retail polling and aggregation rule; the quad is scaled from the visible sun base billboard, which keeps the query aligned with the displayed disc geometry.

The climate's night-sky model, defaulting to `Sky\Stars.nif`, draws as an additive star layer scaled to the sky radius through the far-plane sky billboard material, so opaque distant terrain and world geometry always occlude it, and is placed after the atmosphere and before the clouds and sun. Its alpha fades in from the sunset midpoint to the end of sunset colours, stays hidden through the daytime colour window, and fades out from the start of sunrise colours to the sunrise midpoint.

The tint comes from the weather stars colour group blended across the time slots and weather transition and scaled by the image-space sky brightness; the layer rotates around `fStarsRotateXAxis`/`YAxis`/`ZAxis` over `fStarsRotateDays` days and hides in interiors.

The climate timing byte enables Masser (`0x80`) and Secunda (`0x40`) and stores the phase length in days in its low six bits; `NVDefaultClimate` enables Masser with three-day phases. Each enabled moon is a sky quad at the shared sky scale plus a shadow quad using `MoonShadow.dds`. Moon phases come from passed days and the climate phase length, selecting the seven `Masser_*`/`Secunda_*` textures with the new-moon phase untextured.

The moon shadow quad alpha-blends over the sky before the moon, masking stars behind the lunar disc. Both quads use the sky billboard material and multiply their stored output by the resolved image-space sky brightness; the moon uses HDR additive blending so faint texture alpha is not amplified by linear-space addition.

The motion advances around the sky centre from 90 degrees by `speed * 60` degrees per game hour and wraps at 360 degrees; the root rotates around X by the position and applies the configured Z offset around the sky's vertical axis. Visibility fades between the configured angle fade start/end and a mirrored late fade, while the shadow uses the narrower early-fade window capped by the star fade alpha.

Weather transitions blend the previous and current weather records, including fog distances, cloud layers, sun glare and per-slot image-space parameters.

Weather precipitation follows the active weather's `MODL` path through the `NIF` precipitation parser. Geometry is built once per model load: a quad template scales by the emitter's serialized initial radius and caps at `0x3fff` particles, while a mesh-particle template repeats its `NiTriShape` geometry up to `0xffff` vertices.

Box, sphere, cylinder and mesh emitters sample the particle starting points with the deterministic retail random stream; boxes use width, height and depth around the emitter centre, spheres and cylinders use their radius and height, and mesh emitters sample vertices, edges or faces according to the serialized emission mode. The parser keeps the emitter lifetime and radius variation fields for standard particle spawning.

Each seed adds a random fraction of the velocity swept over the emitter lifetime, and the wrap bounds extend along Z over the same sweep. Each particle also keeps a lifetime phase. A world-space system resets its transform rotation and translation while preserving scale; the reset or composed system transform places its spawned mesh in model space. The camera-relative `WeatherRoot` follows the eye position. Each weather `MODL` root keeps its model-space placement; script-enabled activator roots use the activator world pose relative to the same eye root, so the rain script's `MoveTo` places its root at the player's feet while preserving the reference rotation and scale. Root bindings are keyed by activator reference form and model, and roots whose activator is disabled or swapped out stay hidden and keep simulating so re-enabling or changing the model does not restart their particles. Weather roots retired after a transition are cached by model paths the same way. New roots also prewarm their initial particles from the generated lifetime phase so the first visible frame spans the flight path instead of starting every particle at the emitter. Prewarming integrates the recorded frame-step history from before the root first spawned, keeping the variable-step semi-implicit history rather than assuming a fixed step.

Current and previous weather roots blend using `DATA[6]` and `DATA[7]` thresholds: the current root fades in after `DATA[6] / 255 * 0.999`, the previous root fades out before `DATA[7] / 255 * 0.999 + 0.001`, and each root's active particle count is `trunc_u16(count * factor)`.

Animation time accumulates in seconds while any root exists and does not reset when the model changes.

The precipitation shader selects camera-up, camera-facing or gravity-driven screen-aligned billboards, each with an optional snow rotation for `Sky\Snow.NIF`. Non-gravity systems animate each seed over the emitter bounds in the vertex stage and apply the retail squared distance fade. Gravity-driven standard particle systems are simulated on the CPU so variable frame steps keep their integration history. Each update applies gravity to velocity, integrates position with the clamped frame step of at most 166 ms, and respawns expired particles through the retail emitter draw order: lifetime, speed, declination, planar angle, box X/Y/Z, radius and texture. The shared process random stream uses the original MSVC linear congruential generator; geometry and particle spawns across systems consume the same stream in draw order.

The CPU simulation rewrites each particle's seed, lifetime phase and radius scale into the mesh, and sorts triangle indices far-to-near along the camera forward direction using per-particle depth. Gravity-driven box emitters sample their spawn point from the full box centre and width, height and depth vectors in system space. The grow/fade modifier scales billboards over the particle lifetime. Standard particle fragments apply the same retail distance fog formula as world materials, while leaving texture-times-colour output without an ambient term.

The camera basis is one `Basis` carrying named right, up and forward directions; the camera-up path derives from the horizontal eye direction, the non-gravity camera-facing path from the eye vector and camera up, and the gravity-driven path from fixed right and up directions in system space. The rotating snow basis applies when selected. Gravity-driven systems use the standard-particle presentation: fixed screen-aligned quads, no squared wrap fade and no ambient colour addition, with distance fog applied in the fragment stage. Other systems keep the weather-shader camera-up or camera-facing basis and squared distance fade.

Particles beyond the active count move outside clip space. System placement maps the camera eye, right and up into system space before shading.

The fragment stage returns saturated texel RGB multiplied by white vertex RGB plus the ambient constant, and multiplies texture alpha by vertex alpha. The weather-shader ambient constant stays white `(1, 1, 1, 1)` at runtime; gravity-driven standard particles use zero ambient so their texture-times-colour output has no added ambient. Materials are unlit and alpha-blended with depth testing enabled, depth writes off, the retail less-equal comparison in Bevy's reverse depth, RGB-only colour writes, no culling, and no prepass, shadows or OIT.

Precipitation roots are hidden in ordinary interior sky modes and shown in exteriors and fake-exterior interiors with cell `DATA` flag `0x80`; `graphics.precipitation` gates the subsystem and records the original `bPrecipitation` key. The camera eye below the active cell's water surface hides precipitation; a cell has water from `DATA` flag `0x2`, using its `XCLW` height or the worldspace `NAMD` default water height.

The asset source searches the base model and texture archives first and then the main BSAs of the mounted add-on plugins in load order, so add-on precipitation models and textures load at runtime. Retail base and add-on `WTHR` records do not carry `MODL`; vanilla rain weathers use scripted activators instead. The session's ObScript runtime runs the quest script and exposes enabled activator references with their form, resolved model, world transform and scale; the renderer keeps one precipitation root per active activator reference and syncs placement as the script moves references without resetting their simulations.

## First frame

One exterior cell with static architecture, props, terrain LOD and distant object blocks beyond the full-detail window, and a weather-derived sky that follows the session clock. Actors, depth of field, decals and UI are absent. The cell comes from the first walking skeleton (#18).

## Retail scene test

`builds_the_goodsprings_scene_when_available` loads `FalloutNV.esm` when `OPENFNV_GAME_DATA_DIR` is set, finds the Goodsprings cell and its landscape, resolves each quadrant's base texture through `LTEX`/`TXST` and the retail texture archives, walks the cell's static references, reads each model from `Fallout - Meshes.bsa`, places the NIF scene by the reference transform and binds the mesh's diffuse texture.

It asserts terrain quadrants, more than ten static meshes, at least one static texture and valid texture indices. `goodsprings_terrain_blends_layers_when_available` checks that Goodsprings terrain surfaces have one to sixteen layers, weight rows sum to one, every texture index is valid and at least one quadrant has blended weights between zero and one. The tests run without a GPU. Visual comparison stays diagnostic.

## Diagnostics

The maintainer captures the retail frame at the same camera and time. The project records a side-by-side image, mean absolute error and a perceptual score as trends. Visual comparison is diagnostic, not an acceptance gate (ADR 0007).
