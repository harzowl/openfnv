# First walking skeleton

This design follows [ADR 0013](../adr/0013-first-walking-skeleton.md).

## Target

| Field      | Value                                                |
| ---------- | ---------------------------------------------------- |
| Worldspace | `WastelandNV`, FormID `0x000d_a726`                  |
| Cell       | `Goodsprings`, FormID `0x000d_aebb`, grid `(-18, 0)` |
| Plugin     | `FalloutNV.esm` only                                 |
| Archives   | Meshes, Textures, Textures2, Misc, plus loose files  |
| References | 156 total: 124 `STAT`, 32 other                      |

The 32 other references are `ACTI`, `CONT`, `DOOR`, `LIGH`, `SOUN`, `MSTT` and `SCOL`. `MSTT` renders through the static `MODL` path; `SCOL` expands its `ONAM`/`DATA` parts and keeps every placement. The first skeleton logged and skipped unsupported kinds; model-bearing object and item records now share the placed-model path, while `SOUN` remains non-rendering.

## Systems

| System     | First proof                                      |
| ---------- | ------------------------------------------------ |
| BSA/ESM    | Load the base plugin and archives                |
| Data/world | Build the 156 references and the cell            |
| Loader     | Resolve FormIDs and group context                |
| LAND       | Four terrain quadrants with their textures       |
| NIF        | Static meshes, transforms, materials             |
| DDS        | Texture upload                                   |
| Renderer   | Terrain and statics at a fixed camera            |
| Physics    | Player capsule walks, steps and collides         |
| Save       | OpenFNV `.ofsave` format, place, pose and clock  |
| Oracle     | `coc Goodsprings` capture and fixed-camera image |

## Spawn

Use the engine's centre-on-cell search over the cell's references, including persistent references positioned inside the exterior grid square: first usable built-in `COCMarkerHeading`, then a door teleport destination, `XMarkerHeading`, `XMarker`, first static reference and last usable reference, raised to the exterior land and water height. The oracle capture records the same spawn pose.

## Acceptance

1. The workspace checks and tests pass.
2. The app resolves the data directory and loads `FalloutNV.esm`.
3. `WastelandNV` / `Goodsprings` loads with 156 references.
4. Four `LAND` quadrants render with their textures.
5. Supported static references render; missing or unsupported assets are logged, not fatal.
6. The player walks, looks, jumps and collides with terrain and buildings without falling through.
7. The pause menu, console and schema-linked settings screens replace the old debug panels; the F3 diagnostic readout and F4 debug panel remain available for diagnostics.
8. The OpenFNV `.ofsave` save format stores the place, feet pose and clock, and load restores them.
9. A fixed-camera screenshot is captured for the diagnostic comparison.
10. No game assets or local paths are committed.

## Deferred

Actors, AI, combat, items, general interaction, scripts, audio, weather, sky, time of day, decals, particles, full HUD and menus, DLC plugins and the remaining retail save state.

## Implementation order

1. `openfnv-physics` device-free step/world/filter skeleton.
2. `openfnv-render` Bevy renderer and static meshes.
3. Terrain and static extraction for the target cell.
4. Player character on Rapier move-and-slide.
5. OpenFNV `.ofsave` save/load, pause menu, console and HUD reticle.
6. Retail capture and fixed-camera diagnostic.
