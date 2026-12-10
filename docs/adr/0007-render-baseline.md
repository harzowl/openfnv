# 0007: Render baseline for the slice

## Status

Accepted.

## Context

The slice renders one exterior cell: terrain, static meshes, and textures, with a first-person camera. The project has no original assets and needs deterministic offscreen snapshots on Linux software Vulkan. Exact frame parity with the original is out of scope.

## Decision

- The windowed app uses Bevy's `DefaultPlugins` with `LogPlugin` disabled; the app owns logging. The headless path disables `WinitPlugin`, so offscreen renders and tests run without a window.
- The window is 1280x720 by default, resizable, and waits for the monitor refresh (`AutoVsync`). `F5` toggles between vsync and unlocked (`AutoNoVsync`) presentation. The CLI keeps its current data-directory resolution.
- The camera is first-person at the player's eye height. FOV is 75 degrees, near 4 game units, far 16384. Tonemapping is AcesFitted for the slice. AgX waits for a Bevy release whose LUT feature does not pull the vulnerable zstd. `Msaa` is off so snapshots are deterministic.
- Distance fog is linear from 3000 to 6000 game units and uses the sky colour. It hides the edge of the single loaded cell.
- Lighting is one directional sun plus ambient fill. The sun casts no shadows for the slice; shadow maps are a later render change. The sky is a flat `ClearColor` matching the fog. Weather, clouds, skyboxes, and time of day are out for now.
- NIF materials map to `StandardMaterial`. Colour, glow, and environment textures are sRGB; normal, gloss, height, and mask textures are linear. BC1/2/3 DDS levels upload as compressed GPU textures; RGBA8/BGRA8 upload directly, and only RGB8/BGR8 decode to RGBA8. The original shader flags stay in the IR for a later custom material.
- Terrain is four quadrant meshes, one base landscape texture each. Alpha layers wait.
- Assets load through the synchronous `AssetSource` and are added directly to `Assets<Mesh>`, `Assets<Image>`, and `Assets<StandardMaterial>`. The Bevy `AssetReader` adapter remains future work.
- `F3` toggles collider gizmos from ADR 0006. `F4` toggles a Bevy UI overlay with FPS, position, yaw and pitch, cell, collider count, pending cell count, the vsync state, and the control hints. The overlay updates at a low rate.

## Consequences

One camera and one look keep the slice comparable across runs. Snapshots are deterministic with MSAA off. The flat sky and fixed light are provisional; weather, skyboxes, and closer material parity are later work.

## Amendments

- Phase 7 weather/sky replaced the flat `ClearColor` with `WTHR`-driven sky, fog, ambient and sunlight palettes (#321). The P7-T9 sky uses a per-pixel three-colour gradient.
- Phase 7 distant terrain raised the camera far plane to 150,000 and the sky-dome radius to 140,000 so level-4 terrain chunks can reach the horizon (#300). High-priority object LOD blocks get their matching level-4 terrain chunks so they are not left floating; full-detail and near LOD are separated by a provisional 8-unit lowering described in [World](../parity/world.md#distant-terrain-and-lod).
