# 0011 Renderer parity contract

- **Status:** Superseded by [0014](0014-bevy-first-renderer.md)
- **Date:** 2026-12-13

## Context

The retail renderer is a D3D9 Gamebryo path with its own shader permutations, state cache and draw order. OpenFNV hosts the app with Bevy 0.20, reads NIF scenes and DDS textures, and needs a renderer that can approach the original without translating the whole D3D9 stack.

ADR 0007 makes visual comparison diagnostic. ADR 0003 sets the platform and performance envelope. The crate graph keeps Bevy at the host edge and gives `openfnv-render` the wgpu dependency.

## Decision

- Use a hybrid: Bevy owns the window, input, schedules and asset plumbing. `openfnv-render` owns the wgpu pipelines, passes, state cache and draw order, and is registered as a custom Bevy render phase.
- Use the wgpu version Bevy 0.20 pins, and pass Bevy's device and queue into the renderer. Do not create a second device or surface.
- Translate Bethesda shader metadata into a small set of hand-written WGSL models selected by shader type and flags. Do not write a general HLSL-to-WGSL translator. Start with static lit and unlit surfaces, alpha test and blend, and one diffuse texture; add normal, glow, environment, parallax and decal models as their evidence lands.
- Cache pipelines by a key that includes the shader model, blend state, depth test and write, cull and winding, vertex layout and texture formats. Cache textures by archive path and bind groups per material.
- The renderer owns draw order. Opaque and alpha-tested meshes use scene order grouped by pipeline. Blended meshes draw after opaque, back to front. The Bevy host never reorders draws.
- The first acceptance frame is one exterior cell with static architecture and props and their DDS textures, under a fixed camera and time of day. Actors, weather, LOD, particles, decals, post-processing and UI are absent. The exact cell comes from the first walking skeleton (#18).
- Visual comparison follows ADR 0007: a fixed-camera screenshot next to the retail frame, judged by the maintainer. Mean absolute error and a perceptual score are recorded as trends, not acceptance thresholds. No automatic colour tolerance decides parity.
- Performance stays inside ADR 0003. Frame timing is measured and reported but is not a gate for the first frame.

## Alternatives

- Build on Bevy's PBR renderer. It hides the original state and draw-order decisions behind another material system and makes the custom Bethesda shaders awkward.
- Translate every original shader from HLSL. It is a large, fragile compiler project before the first visible frame.
- Create a separate wgpu device outside Bevy. It duplicates surfaces, queues and resources and complicates presentation.
- Let Bevy own draw order. It prevents reproducing the original's ordering rules for blended geometry.

## Consequences

The renderer grows one shader model and one state dimension at a time, with visible evidence at each step. The wgpu version is coupled to Bevy's pin, so a Bevy upgrade moves the renderer too. The custom phase carries more code than a stock Bevy pipeline, but the state cache and draw order stay under project control. Visual quality is tracked by the maintainer's comparison, not by a numeric gate.
