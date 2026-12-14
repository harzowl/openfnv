# Renderer

This design follows [ADR 0014](../adr/0014-bevy-first-renderer.md), which supersedes the custom wgpu phase in [ADR 0011](../adr/0011-renderer-parity-contract.md). The retail path is a D3D9 Gamebryo renderer; OpenFNV uses Bevy's renderer.

## Seams

- `openfnv-render` is the Bevy renderer. It extracts the scene, turns it into Bevy `Mesh`, `Image`, `StandardMaterial` and entities, and owns the camera, lights, sky dome and render plugin.
- `openfnv-host` is the app host: window, input, schedules and the session plugin. It depends on `openfnv-render`.
- Bevy owns the wgpu device, surface, pipelines and draw order. Raw wgpu is used only where Bevy has no equivalent, with the reason recorded at the call site.

## Material state

`openfnv-render` maps a NIF material to `RenderMaterial`: shader model, blend factors, alpha test, depth state, cull mode, texture paths and the `No_Transparency_Multisampling` shader flag. `WorldMaterial` wraps `StandardMaterial`, keeping its bind group and texture state, and applies the NIF alpha rules in its fragment shader: a material with both alpha test and blending discards fragments that fail the comparison and blends the survivors by their alpha, as the retail renderer does for vulture and foliage models. Blending becomes the Bevy `AlphaMode::Blend` pipeline, an unblended alpha test keeps `AlphaMode::Mask`, unlit becomes `unlit`, and cull mode becomes the Bevy face setting. The mesh carries a diffuse texture index and vertex colours.

## Anti-aliasing

The camera uses multisample anti-aliasing selected by `graphics.antialiasing`: off, 2x, 4x or 8x, matching the retail `iMultiSample` choices. The renderer does not add temporal or post-process anti-aliasing; parity stays with MSAA.

Transparency multisampling is enabled automatically for any MSAA setting above off. Alpha-tested world materials use MSAA coverage instead of a hard alpha test while keeping their NIF blending. Coverage follows the retail Direct3D 9 behavior: the alpha-test threshold is not used; comparisons `Always`, `Greater`, `NotEqual` and `GreaterEqual` draw coverage directly from the fragment alpha, while `Less`, `Equal`, `LessEqual` and `Never` draw nothing. A material whose NIF shader sets `No_Transparency_Multisampling` keeps its alpha test. `WorldMaterial` keeps the standard material bind group and selects the coverage pipeline; its fragment shader writes a deterministic sample mask from fragment alpha or discards, without Bevy's sharpened alpha-to-coverage ramp or driver coverage dithering. The F4 Graphics page can change the sample count live; the camera and world materials update without rebuilding the cell. `display.vsync` selects vsync or unsynchronized presentation and updates the primary window present mode live. `RenderSettings` wraps the loaded settings tree, and the renderer derives MSAA, coverage and present mode from the declared fields.

## Terrain

Landscape quadrants become four flat-index meshes: 17 by 17 vertices per quadrant, counter-clockwise triangles, world-space positions from the cell grid and 128-unit sample spacing, normals from `VNML` with an up fallback, cell-tiled UVs and the base texture form for each quadrant. A texture repeats every 256 units, 16 times across a cell, matching the original `4 / fLandTextureTilingMult` with the default multiplier of 2. `terrain_meshes` returns no meshes when the landscape has no heights.

`Vertex::from_mesh` bakes the NIF world transform into positions and transforms normals by the inverse transpose. The Bevy host converts the game's Z-up vertices, normals and camera to Bevy's Y-up frame.

## World scene

`WorldScene::build` turns the runtime cell window sized by `graphics.grids_to_load` into scene data: four terrain quadrants per cell first, then every enabled static reference whose model loads, including enabled persistent references whose position falls in the window. It resolves landscape textures through `LTEX`/`TXST` and static textures from the NIF material, all through `openfnv-assets`. The parsed scene cache spans cell rebuilds, so repeated references and models reused by the next window are not parsed again. Every DDS source is kept once and referenced by index.

The Bevy host builds `Mesh`, `Image` and `WorldMaterial` assets from the scene, spawns one entity per mesh and drops the previous cell's entities and assets when the session enters a new cell. An interior cell has no landscape, so the scene has no terrain. Its static lighting comes from the cell's `XCLL` ambient and directional colours and directional rotation, and its background from the fog colour. The `XCLL` fog near and far distances and falloff exponent drive distance fog in `WorldMaterial`; the retail validity rules replace an out-of-range far distance with 163840 and a missing far/near pair with 17 percent of far. A cell without `XCLL` keeps the neutral ambient, directional and black-fog fallback. The exterior sky dome is hidden inside interior cells, leaving the cell fog as the clear colour. The collider window adds enabled persistent references by position exactly like scene extraction, so persistent props and load doors have collision. Initially-disabled references and references following a disabled enable-state parent are excluded from both. Doors use the same NIF collider path as statics.

## Placed references

`reference_transform` builds a column-vector translation-rotation-scale matrix from a reference using the named pitch, roll and yaw fields with clockwise axis matrices in X, then Y, then Z order, matching `NiMatrix3::FromEulerAnglesXYZ`. `place_scene` combines that transform with each NIF mesh's own world matrix, so child meshes keep their local offsets and rotate with the reference. A `SCOL` reference expands into its `STAT` parts; each part placement is composed with the reference transform before the NIF scene is placed. This is how a `REFR` turns a model in the mesh archive into a world-space mesh.

## Camera

The Bevy `Camera3d` uses a 60-degree perspective projection, a 5 to 200,000 unit depth range and no tonemapping. The host aims it from the session transform: yaw turns the level forward vector and pitch raises the target, then the eye and look point convert to Bevy's Y-up frame. The 89-degree pitch clamp stops short of the singularity, so neither end rolls.

## Lighting and sky

`Sky` resolves the cell worldspace's active weather and blends its sky-upper, horizon, sky-lower, fog, ambient, sunlight and sun-disc colours for the current game hour. The session keeps the retail weather state: each climate list and region list rolls a weighted weather by static chance or chance global, regions override the climate for the player position, a forced weather wins over both, and a change keeps the previous weather while `fWeatherTransMax` and `fWeatherTransMin` scale the transition duration from the incoming weather spread byte. Sky, cloud, sun-disc and sun-glare inputs mix the current and previous weather by that transition percentage. The lightning flash adds to ambient, sunlight and the first cloud layer, then clamps to the active weather `DATA` colour limits and fades over `fWeatherFlashDuration`.

It reads the climate's `TNAM` sunrise and sunset boundaries, extends the sunrise start and sunset end by `fDaytimeColorExtension`, and picks the two adjacent slots and weight: sunrise to night then day, high noon to day around midday, day to high noon toward sunset, sunset to day then night. Colours blend the raw weather bytes normalized by 255 without an sRGB conversion, matching the retail colour table.

The host maps the blended ambient and sunlight to `GlobalAmbientLight` and the directional light, and the fog colour to the clear colour. Exterior distance fog reads the weather `FNAM` day and night near/far distances and falloff powers, blends them by the extended sunrise/sunset day factor and the current/previous weather percentage, and applies the same exponent formula as interior `XCLL` fog in `WorldMaterial`. Per-slot weather `IMAD` forms accumulate tint and fade colour keys and run as a full-screen post-process pass. The exterior sun direction follows the climate sunrise and sunset midpoints padded by half of `fSunAlphaTransTime`, with `fSunXExtreme`, `fSunYExtreme` and `fSunZExtreme` from the loaded game settings. Exterior ambient adds a fill of a quarter of the sun illuminance, matching the original's unshadowed ambient pass for static world geometry whose faces turn away from the sun.

The sky dome loads the retail `Meshes\Sky\Atmosphere.nif` and `Meshes\Sky\Clouds.nif` models instead of drawing an analytic gradient. A camera-relative root carries both, scaled so the atmosphere's 503-unit radius becomes the 100,000-unit sky radius. The retail dome is a shallow cap, so the scale keeps its surface beyond the loaded cells at every elevation and lets opaque terrain depth-test in front of it. The atmosphere's `SkyShaderProperty` has kind 2. Its vertex colours are three blend masks and a vertical fade: red selects the weather sky-lower colour, green the horizon colour and blue the sky-upper colour, and alpha fades the dome out below the horizon. The renderer bakes the blended palette into the mesh colour attribute and draws it unlit, double-sided and alpha-blended with white material base colour. Sky materials use a large negative `depth_bias`, which both orders the atmosphere before each cloud layer and pushes their depth to the far plane so opaque geometry always occludes them at any pitch. The retail clear colour comes from a full-screen far-depth quad; setting Bevy's clear colour to the fog colour covers the same gap.

The cloud model's four meshes are kind-3 layers in NIF order: cloud dome, clear horizon, overcast horizon and lower layer. Their source RGB is discarded and alpha is kept as the layer mask so each layer stays white and the material can tint it per frame. Each layer takes its texture, blended colour and scroll speed from weather layer `i`; layers past the weather's `LNAM` count wrap to layer 0 for colour and speed and keep their model texture when the weather gives none. The UV offset advances by `speed / 255 * 0.1 * wind / 255` turns per second, using the first `DATA` byte as wind. The texture cache decodes each DDS once, and `ONAM` drives the horizontal scroll.

The sun disc and glare are camera-facing billboards at the sky radius. Their path comes from the retail triangle path scaled uniformly with the quads, using `fSunBaseSize` 750 and `fSunGlareSize` 800. The base uses the climate's `FNAM` texture, the blended weather sun-disc colour, the sunrise and sunset disc alpha ramp, source-alpha blending and a sort bias between the atmosphere and the first cloud layer. The glare uses the climate's `GNAM` texture with the non-HDR replacement fallback, the weather glare byte from the fifth `DATA` byte multiplied by the disc alpha, additive blending and a sort bias after the clouds. Both are unlit, double-sided and depth-tested behind opaque geometry. Glare scale moves toward the unoccluded fraction squared at `fSunReduceGlareSpeed` 4 and is culled below `fSunMinimumGlareScale` 0.25; occlusion is approximated by a ray from the eye toward the sun against static collision.

The climate's night-sky model, defaulting to `Sky\Stars.nif`, draws as an additive star layer scaled to the sky radius and placed after the atmosphere and before the clouds and sun. Its alpha fades in from the sunset midpoint to the end of sunset colours, stays hidden through the daytime colour window, and fades out from the start of sunrise colours to the sunrise midpoint. The tint comes from the weather stars colour group blended across the time slots and weather transition; the layer rotates around `fStarsRotateXAxis`/`YAxis`/`ZAxis` over `fStarsRotateDays` days and hides in interiors. Weather transitions blend the previous and current weather records, including fog distances, cloud layers, sun glare and per-slot image-space tint and fade. Moons and precipitation are decoded from the records but not rendered yet.

## First frame

One exterior cell with static architecture, props and a weather-derived sky that follows the session clock. Actors, moons, weather-driven rain and particles, LOD, bloom and depth of field, decals and UI are absent. The cell comes from the first walking skeleton (#18).

## Retail scene test

`builds_the_goodsprings_scene_when_available` loads `FalloutNV.esm` when `OPENFNV_GAME_DATA_DIR` is set, finds the Goodsprings cell and its landscape, resolves each quadrant's base texture through `LTEX`/`TXST` and the retail texture archives, walks the cell's static references, reads each model from `Fallout - Meshes.bsa`, places the NIF scene by the reference transform and binds the mesh's diffuse texture. It asserts terrain quadrants, more than ten static meshes, at least one static texture and valid texture indices. The test runs without a GPU. Visual comparison stays diagnostic.

## Diagnostics

The maintainer captures the retail frame at the same camera and time. The project records a side-by-side image, mean absolute error and a perceptual score as trends. Visual comparison is diagnostic, not an acceptance gate (ADR 0007).
