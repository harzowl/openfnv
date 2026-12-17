# 0013 First walking skeleton

- **Status:** Accepted
- **Date:** 2026-12-13

## Context

The formats, data, world, loader and mesh readers exist, and the renderer and physics contracts are decided. The project needs one end-to-end path that proves the crate graph, object model, renderer, physics, oracle and save path before the scope grows.

The candidate cell is Goodsprings in `WastelandNV`. It is an exterior cell with terrain, roads, buildings, rocks and plants, no water and no exterior NPCs. The real plugin gives the cell FormID `0x000d_aebb` and grid `(-18, 0)`; the worldspace is `0x000d_a726`.

## Decision

- The first skeleton loads `WastelandNV` / `Goodsprings` with the base plugin `FalloutNV.esm` only.
- It loads the base archives `Fallout - Meshes.bsa`, `Fallout - Textures.bsa`, `Fallout - Textures2.bsa` and `Fallout - Misc.bsa`, plus loose files.
- It reads `LAND` terrain, `STAT`, `MSTT` and `SCOL` static references, `REFR` transforms, NIF meshes and DDS textures.
- It renders terrain and static geometry, and the player can walk, look, jump and collide with terrain and buildings.
- It saves and loads the player place, feet pose and clock through OpenFNV's own versioned `.ofsave` save format. OpenFNV does not support retail `.fos` saves.
- The cell has 156 placed references: 124 `STAT` and 32 other forms (`ACTI`, `CONT`, `DOOR`, `LIGH`, `SOUN`, `MSTT`, `SCOL`). Supported static types render; unsupported types are logged and skipped, not fatal.
- The spawn uses the first `XMarkerHeading` in the cell; a measured fallback point is used if the cell has none.
- The oracle scenario starts a new game and uses `coc Goodsprings`. The capture records the cell reference set, player pose, terrain heights and a fixed-camera image.
- The fixed-camera image is a diagnostic under ADR 0007. It does not gate parity by pixel difference.

Out of scope for this skeleton: actors, AI, combat, items, interaction, scripts, audio, weather, sky, time of day, LOD, decals, particles, UI and DLC plugins. Two target-cell models live under `dlc03` and `dlc04`; a base-only run logs them as missing.

## Alternatives

- An interior cell. It avoids terrain streaming but excludes the exterior grid, LAND and the main streaming path.
- A full 9x9 cell ring. It proves streaming earlier but multiplies the systems before one cell works.
- A DLC plugin. It adds load-order and override complexity before the base path is proven.

## Consequences

The skeleton exercises every layer with one representative exterior cell. Terrain, static geometry, character movement, save/load and the oracle have a concrete first target. Missing optional assets and unsupported record types stay visible as logs. The renderer and physics contracts can be validated on a real scene before scaling to a ring, NPCs, weather or DLC. The temporary debug save and UI scaffolding described by the early skeleton was removed under #134 once the project-owned save format, pause menu, schema-linked settings screens, console and HUD reticle landed. The F3 diagnostic readout, F4 debug panel and debug HDR overrides were restored later under #424.
