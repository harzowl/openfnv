# Renderer

This design follows [ADR 0011](../adr/0011-renderer-parity-contract.md). The retail path is a D3D9 Gamebryo renderer; OpenFNV uses a custom wgpu renderer hosted by Bevy.

## Seams

- `openfnv-render` owns the wgpu pipelines, passes, state cache and draw order. It depends on `openfnv-core`, `openfnv-world`, the NIF and DDS readers, and wgpu.
- `openfnv-bevy` owns the Bevy app, window, input and schedules. It extracts the visible scene, passes Bevy's device and queue to the renderer, and registers a custom render phase.
- The wgpu version is the one Bevy 0.20 pins. There is one device and one surface.

## Modules

| Module       | Job                                                     |
| ------------ | ------------------------------------------------------- |
| `device`     | Adopt the host device and queue                         |
| `shader`     | WGSL models and shader selection from Bethesda metadata |
| `pipeline`   | Pipeline keys and state cache                           |
| `texture`    | DDS upload and path cache                               |
| `scene`      | Convert NIF meshes and world references into draw items |
| `diagnostic` | Fixed-camera capture metadata and comparison records    |

## State layer

`openfnv-render` first maps a NIF material to backend-neutral render state: shader model, blend factors, alpha test, depth test and write, cull mode and texture paths. It builds a pipeline key and splits a NIF scene into opaque and blended draw lists. Opaque draws keep scene order grouped by pipeline; blended draws sort back to front. The wgpu backend consumes this state.

## GPU upload

Landscape quadrants become four flat-index meshes: 17 by 17 vertices per quadrant, counter-clockwise triangles, world-space positions from the cell grid and 128-unit sample spacing, normals from `VNML` with an up fallback, cell-tiled UVs and the base texture form for each quadrant. A texture repeats every 256 units, 16 times across a cell, matching the original `4 / fLandTextureTilingMult` with the default multiplier of 2. `terrain_meshes` returns no meshes when the landscape has no heights.

`Gpu` adopts a headless or host device and requests BC texture compression when the adapter offers it. `Vertex::from_mesh` bakes the NIF world transform into positions and transforms normals by the inverse transpose, so draw items share one view-projection matrix. `GpuMesh` uploads the vertex and index buffers, and `GpuTexture` uploads every DDS mip, expanding three-byte RGB rows to RGBA and skipping BC textures when the device lacks the feature. `PipelineCache` builds one `wgpu::RenderPipeline` per `PipelineKey` from the static WGSL model, with lit and unlit fragment entry points. Each uploaded texture caches its bind group, and the frame renderer keeps one material bind group per alpha-test state, so a static frame does not allocate a bind group or uniform buffer per draw.

## World scene

`WorldScene::build` turns the runtime cell window into uploaded draws: four terrain quadrants per cell first, then every static reference whose model loads. It resolves landscape textures through `LTEX`/`TXST` and static textures from the NIF material, all through `openfnv-assets`. One texture list with a white fallback is shared by both. The model cache spans the whole window, so repeated references reuse one parsed scene. The retail frame test builds this scene and draws it; the Bevy host builds the same scene in the render world. When the session enters a new cell, the host rebuilds the scene around it. An interior cell has no landscape, so the scene has no terrain. Its sky and static lighting come from the cell's `XCLL` ambient, directional and fog colours; a scale factor keeps the room visible until point lights and emissive surfaces land (#217). Load-door models are added from the persistent reference list so the doorway has its door.

## Placed references

`reference_transform` builds a column-vector translation-rotation-scale matrix from a reference using the named pitch, roll and yaw fields with clockwise axis matrices in X, then Y, then Z order, matching `NiMatrix3::FromEulerAnglesXYZ`. `place_scene` combines that transform with each NIF mesh's own world matrix, so child meshes keep their local offsets and rotate with the reference. A `SCOL` reference expands into its `STAT` parts; each part placement is composed with the reference transform before the NIF scene is placed. This is how a `REFR` turns a model in the mesh archive into a world-space draw.

## Frame path

`Camera` builds a right-handed view-projection for a Z-up world with WebGPU's 0..1 depth range, switching to a Y-up axis when the view looks straight down. The host aims it from the session pose: yaw turns the level forward vector and pitch raises the target, so the camera can look up and down without changing the up axis. The first-person camera keeps world Z up; the 89-degree pitch clamp stops short of the singularity, so neither end rolls. `RenderTarget` owns an sRGB colour texture and a depth texture and copies the colour back to unpadded RGBA rows. `Renderer` writes camera globals, binds the diffuse texture and a per-draw material uniform for alpha test, and draws `DrawCall`s in the supplied order. The Bevy custom phase will pass its device, queue and render pass through the same functions; the offscreen path exists so the frame can be tested without a window.

## Sky

`Sky` resolves the cell worldspace's active weather and blends its sky-upper, horizon, sky-lower, fog, ambient and sunlight colours for the current game hour. It reads the climate's `TNAM` sunrise and sunset boundaries, extends the sunrise start and sunset end by half an hour, and picks the two adjacent slots and weight: sunrise to night then day, high noon to day around midday, day to high noon toward sunset, sunset to day then night. Colours blend in linear RGB. The frame renderer draws a full-screen triangle before the scene: the fragment shader rebuilds a camera ray from the forward, right and up basis, blends horizon to sky-upper above the horizon and horizon to sky-lower below it, and writes colour without depth. The scene then draws over it with normal depth testing. The static shader multiplies the albedo by the blended ambient colour plus the sunlight colour times the lambert term, so the world darkens at night and warms at dawn and dusk. The clear colour remains the weather fog colour for frames that have no sky pass, and the neutral reference sky covers a cell with no resolvable weather. The light direction is still fixed; the sun and moon path is a later slice. Weather transitions between two weather records are still absent.

## Pipeline key

A pipeline is cached by:

- shader model
- blend enable, source and destination
- alpha-test enable and function
- depth test, depth write and depth function
- cull mode and front-face winding
- vertex layout
- colour and depth formats

## Draw order

1. Opaque meshes, including alpha-tested ones, grouped by pipeline in scene order.
2. Blended meshes, back to front.
3. Decals, post-processing and UI are later slices.

The renderer owns this order. The Bevy host supplies data and never reorders draws.

## Shader models

The first models are static lit and unlit surfaces with one diffuse texture and alpha test/blend. Normal, glow, environment, parallax and decal models follow when their evidence lands. Each model is WGSL selected by shader type and flags; there is no HLSL translator.

## First frame

One exterior cell with static architecture, props and a weather-derived sky that follows the session clock. Actors, weather transitions, LOD, particles, decals, post-processing and UI are absent. The cell comes from the first walking skeleton (#18).

## Retail frame test

`renders_goodsprings_frame_when_available` loads `FalloutNV.esm` when `OPENFNV_GAME_DATA_DIR` is set, finds the Goodsprings cell and its landscape, resolves each quadrant's base texture through `LTEX`/`TXST` and the retail texture archives, and uploads all four quadrants. It then walks the cell's static references, reads each model from `Fallout - Meshes.bsa`, places the NIF scene by the reference transform and binds the mesh's diffuse texture. The fixed camera renders the whole frame and the test asserts at least ten percent coverage, more than ten static meshes and at least one static texture. With `OPENFNV_CAPTURE_DIR` set it writes `goodsprings-frame.ppm` outside the repository for the maintainer's comparison.

## Diagnostics

The maintainer captures the retail frame at the same camera and time. The project records a side-by-side image, mean absolute error and a perceptual score as trends. Visual comparison is diagnostic, not an acceptance gate (ADR 0007).

## Implementation order

1. Device adoption and custom Bevy render phase.
2. Static mesh pipeline and WGSL model.
3. DDS upload and texture cache.
4. NIF scene conversion, terrain meshes and state mapping.
5. Offscreen frame and camera.
6. Bevy phase, first-cell camera and retail diagnostic.
