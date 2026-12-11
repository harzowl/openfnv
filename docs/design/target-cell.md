# Target cell: Goodsprings

## Choice

- Worldspace: `WastelandNV` (WRLD FormID `0x000DA726`).
- Cell: `Goodsprings` (CELL FormID `0x000DAEBB`), exterior grid `(-18, 0)`.
- Why: one exterior cell with terrain, roads, buildings, rocks, and plants. It has no water and no exterior NPCs; 130 static references are enough to prove the load, render, and collision path.
- Out of scope in this cell: 26 references to `ACTI` (18), `CONT` (4), `DOOR` (2), `LIGH` (1), and `SOUN` (1). No interaction, inventory, lighting fixtures, or audio.

## Target config

The app resolves the cell by worldspace EDID and cell EDID. The local `openfnv.toml` may pin it:

```toml
[debug]
enable = true

[debug.target]
worldspace = "WastelandNV"
cell = "Goodsprings"
```

The target table is ignored unless `[debug] enable = true`.

The file is gitignored and never contains a committed path.

## Required records

From `docs/formats/cell-records.md`:

- `TES4`, `GRUP`, `WRLD`, `CELL`, `LAND`, `REFR`
- `STAT`, `MSTT`, `SCOL`
- `LTEX`, `TXST`

The cell has 124 `STAT`, 3 `MSTT`, and 3 `SCOL` references.

## Required assets

72 unique NIF models:

```text
Architecture\Urban\StreetDressing\Flagpole01.NIF
Architecture\Urban\StreetDressing\UtilityPoleWSingle01.NIF
Architecture\Urban\StreetDressing\UtilityPoleWSingle02.NIF
Clutter\ElectricBox\Generatorwire01.NIF
Clutter\Junk\CeilingMountWire.NIF
Clutter\Junk\WoodPlanksGroup01.NIF
Clutter\PBFence\PBFence01.NIF
Clutter\PBFence\PBFence02.NIF
Clutter\PBFence\PBFenceBeam01.NIF
Clutter\PBFence\PBFenceCornLf01.NIF
Clutter\PBFence\PBFenceEnd01.NIF
Clutter\Signs\Suburban\SignStop01.NIF
Clutter\Signs\Suburban\SignStop02.NIF
Dungeons\Caves\Lamplight\LLamp03.NIF
Effects\Ambient\FXDustWhirlWind01.NIF
Effects\Ambient\FXGlowSimpFillRnd02.NIF
Landscape\Roads\RoadChunk03.NIF
Landscape\Roads\RoadChunk04.NIF
Landscape\Roads\RoadChunk05.NIF
Landscape\Roads\RoadChunkCluster01.NIF
Landscape\Roads\RoadChunkCluster02.NIF
Landscape\Roads\RoadChunkCluster03.NIF
Landscape\Roads\WastelandRoad3WayRB.NIF
Landscape\Roads\WastelandRoadEndCapL.NIF
Landscape\Roads\WastelandRoadEndCapR.NIF
Landscape\Roads\WastelandRoadStraightLongB.NIF
SCOL\SCOLRoadStraightLongBCapped02b.NIF
SCOL\SCOLgsDocHouse02.NIF
architecture\NCR\SpinningWindmill.NIF
architecture\Westside\CraftsmanHomeA.NIF
architecture\wasteland\WoodPlanks02NV.nif
clutter\CreosoteBush\CreosoteBushLg.NIF
clutter\CreosoteBush\CreosoteBushSm.NIF
clutter\NVSign01.NIF
clutter\NVSign02.NIF
clutter\fence\NV_FencePickBurntCorOut01.NIF
clutter\fence\NV_FencePickBurntMid01.NIF
clutter\fence\NV_FencePickBurntMid02.NIF
clutter\fence\NV_FencePickBurntPost01.NIF
clutter\fence\NV_FencePickCleanCorOut01.NIF
clutter\fence\NV_FencePickCleanMid02.NIF
clutter\flags\NV_Nevadaflag.NIF
clutter\junk\9voltbattery01.nif
dlc03\clutter\watercrate\NV_CrateBOSGeneric01.NIF
dlc04\architecture\boardwalk\dlc04bwalklight03.nif
dungeons\NV_CraftsmanHomesInterior\NVCraftsmanRmDoor.NIF
effects\NV\SandDust\SandDust02.NIF
effects\ambient\fxvulturesNV.nif
landscape\NV_Rocks\NVN_RockCanyon01.nif
landscape\NV_Rocks\NVN_RockCanyon03.nif
landscape\NV_Rocks\NVN_RockCanyon04.nif
landscape\NV_Rocks\NVN_RockCanyon05.nif
landscape\NV_Rocks\NVN_RockCanyon06.nif
landscape\NV_Rocks\NVN_RockCanyon08.nif
landscape\NV_Rocks\NVN_RockCanyon12.nif
landscape\NV_Rocks\NVN_RockCanyon13.nif
landscape\NV_Rocks\NVN_RockCanyon14.nif
landscape\NV_Rocks\NVN_RockCanyon15.nif
landscape\plants\Maize_Withered_Group1.NIF
landscape\plants\NVBuffaloGourd_Withered.NIF
landscape\trees\NVBananaYuccaWithered.NIF
landscape\trees\YuccaANV.NIF
landscape\trees\YuccaBNV.NIF
landscape\trees\YuccaCNV.NIF
landscape\trees\treejoshANV.nif
landscape\trees\treejoshBNV.nif
landscape\trees\treejoshDNV.nif
trees\barrel_cactus\NV_barrelcactus02.NIF
trees\nevada_agave\NV_nevadaagave02.NIF
trees\prickly_pear_cactus\NV_pricklypearcactus02.NIF
vehicles\NV_Truck.NIF
vehicles\NV_WoodCart.NIF
```

Terrain textures, one per quadrant:

| Quadrant | Texture |
| --- | --- |
| 0 | `Landscape\RockCanyonRubbleDirt01.dds` |
| 1 | `Landscape\RockCanyonRubbleDirt01.dds` |
| 2 | `Landscape\RockCanyonRubbleDirt01.dds` |
| 3 | `Landscape\AsphaltWasteland01.dds` |

Two model paths live under `dlc03` and `dlc04`. A base-game-only run may miss them; the asset source logs and skips missing models. With the DLC archives present they load.

## Temporary debug powers

These are inspection tools, not player abilities. They are tracked for removal
or replacement in issue #118.

- `V` toggles collision-free flight. The player ignores gravity and collision.
- While flying, `WASD` follow the full look direction, `Space` moves up, and
  `Ctrl` moves down.
- `Shift` uses the much higher flight boost speed.
- Toggling flight off teleports the physics capsule to the current position so
  normal movement resumes cleanly.
- `F3` still shows collider wireframes and `F4` still shows the overlay.
- `F4` also lists the controls and the current vsync state.
- `F5` toggles between monitor-refresh vsync (the default) and unlocked presentation.
- `F6` writes the quick save; `F9` loads it. This is the Phase 4 round-trip probe.
- `F12` saves the current window as a PNG under `screenshots` in the OpenFNV
  data directory and logs the path.

## Acceptance

1. `cargo xtask check`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace` pass.
2. `openfnv doctor` resolves the data directory and the plugin count.
3. The slice runs with worldspace `WastelandNV`, cell `Goodsprings`, and a 9x9 ring that follows the player across cell boundaries.
4. Terrain renders from the four `LAND` quadrants per cell with the textures above.
5. The 130 target-cell static references render, plus the neighbouring cells in the ring; missing or unsupported models are logged, not fatal.
6. The player can walk, look, jump, and collide with terrain and buildings. No falling through the world.
7. `F3` shows collider wireframes; `F4` shows position, yaw and pitch, cell, collider count, and pending cells.
8. An offscreen snapshot of the cell from a fixed camera matches the render baseline.
9. No original assets or local paths are committed.

## Known gaps

- No NPCs, items, interaction, scripts, or audio.
- No weather, skybox, or time of day.
- Distant terrain is a fixed level-4 chunk grid; object/tree LOD, quadtree streaming and morphing are later work.
- The ring moves only when the player crosses a cell boundary; it is evaluated on update, not in a background streaming job.
- NIF materials use the `StandardMaterial` approximation from ADR 0005.
