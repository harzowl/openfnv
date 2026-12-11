# World

Research ticket #173. A hypothesis map of the exterior world: the cell grid, streaming, reference lifetime and reset, terrain seams, distant LOD, canopy, water, weather and sky, regions, and the world state a save has to carry.

The local decompilation is an information aid for finding how something was done, not authority. Its codebase cleanliness and structure can be inaccurate or assumed. This page uses it only to get close to a behaviour; every lead must be confirmed against the retail oracle and public documentation. Its code, identifiers, comments, structure and assets are never copied. Nothing here is established original behaviour unless tagged `[documented]` or `[observed]`.

No retail runtime trace was made for this page. Ordering, thresholds and constants that came from the decompilation are hypotheses with a named probe. Where a public default is available it is cited, but a documented default is not an observation of what the running game does with it.

## Sources and tags

- `[documented]` — owned by GECK, fopdoc, the Fallout Wiki or a public format spec.
- `[observed]` — reproduced in the retail game. This page has no new oracle captures, so the tag appears only where an existing observation is cited.
- `[decomp]` — a **hypothesis** from the local decompilation. The cited unit and function locate a lead. Never authority, evidence, copied code or a design requirement.
- `[hypothesis]` — unconfirmed and not tied to a decompilation lead.

Decompilation-lead shorthand used below:

| Key | Unit |
| --- | --- |
| `ECL` | `fallout_shared/exteriorcellloader.cpp` |
| `GC` | `fallout_shared/gridcell.cpp` |
| `GA` | `fallout_shared/gridarray.cpp` |
| `TES` | `fallout_shared/tes.cpp` |
| `W` | `fallout_shared/tesworldspace.cpp` |
| `C` | `fallout_shared/tesobjectcell.cpp` |
| `WAT` | `fallout_shared/teswater.cpp` |
| `AW` | `fallout_shared/bgsautowater.cpp` |
| `TN` | `bgsterrainnode.cpp` |
| `SKY` | `fallout_shared/sky/sky.cpp` |
| `CLM` | `tesclimate.cpp` |
| `WTH` | `fallout_shared/tesweather.cpp` |
| `RGN` | `fallout_shared/region system/` |
| `SEEN` | `fallout/misc/seendata.cpp` |
| `SLD` | `fallout/misc/saveload/bgssaveloadgame.cpp` |
| `S5` | `staging/blk_00520000_od.cpp` |
| `S6` | `staging/blk_006e0000_od.cpp` |
| `H` | `include/BGSTerrainManager.h`, `include/Sky.h`, `include/TESWeather.h`, `include/SeenData.h` |

## World state model

Three different lifetimes are easy to confuse. Separate them before designing anything:

1. **Form residency.** A worldspace's cell records live in a map keyed by cell coordinates from the moment the engine needs them. Loading a cell can create the cell form, read its `CELL`, `LAND` and references from file, and keep that form for the rest of the session. `[decomp: W/LoadCell, W/AddCell, W/RemoveCellFromMap, C/GetWaterType]`
2. **Render residency.** A cell's 3D (terrain mesh, reference models, lights, sounds, physics) is attached and detached independently of the form. Detach keeps the form; only the buffer flush destroys it. `[decomp: C/Detach, TES/FreeExteriorBuffer]`
3. **Reference state.** A placed reference's position, inventory, enable state and inventory contents are save data, separate from both. `[decomp: C/HandleExpiredReferences, SLD/CleanupExpiredData]`

The cell's own state byte separates these phases. A form that is still resident may have no 3D at all.

| State | Meaning | Evidence |
| --- | --- | --- |
| 0 | Cleared, no data | `[decomp: C/Clear3D]` |
| 1 | Clearing | `[decomp: C/Clear3D]` |
| 2 | Loading | `[decomp: C, IsLoading check]` |
| 3 | Detached, buffered, still a form | `[decomp: C/Detach]` |
| 4 | Fading out / detaching | `[decomp: C/Detach]` |
| 5 | Loaded and attached, no models yet | `[decomp: TES/GridArrayLoad]` |
| 6 | Models attached | `[decomp: C/AttachModels]` |

**Hypothesis.** These are the decompilation's state numbers. An oracle probe that watches a cell across a load, a walk away, and a return should confirm the transitions before any code depends on the numbering.

## Exterior grid

### Geometry and coordinates

One exterior cell is 4096 units square, with one height sample every 128 units. Cell coordinates are integers; `0,0` is the worldspace origin, positive X is east and positive Y is north. `[documented: GECK, Exterior Cells]` The height grid, quadrant split, texture layers and seam geometry are format facts and live in [Terrain heightmap data](../formats/terrain-land.md). This page does not restate them.

Cell lookups accept coordinates in `-32768..32767` and warn outside that range. `[decomp: W/GetCellAtGridPosition]` That bound matches the 16-bit cell key the worldspace map and the save use. `[decomp]`

A cell lookup by world position truncates the float to an integer and shifts right by 12, which is floor division by 4096 for negative values too. `[decomp: W/GetKeyForWorldCoord]` [ADR 0004](../adr/0004-world-and-cell-model.md) fixes floor division as the rule; keep that.

### The loaded area

`uGridsToLoad` defaults to 5 and the GECK marks it "Do not edit". `[documented: GECK, INI Settings]` The engine forces the value odd and at least 5, or at least 3 in a small worldspace. `[decomp: S5/GridCellArray_FixGridsToLoadINISetting]` **Hypothesis:** the 3-cell floor belongs to the "small world" worldspace flag, and the odd constraint is because the grid is centred.

The grid is a square array of `dim` by `dim` cells centred on the current cell, so the defaults load 25 cells. The array index is `dim * x + y`. `[decomp: GC/Get]` The array rotates in place when the centre moves; it does not rebuild.

### When the centre moves

Two different triggers exist, and they are not the same event:

- **Queue-ahead.** When the player's cell changes, the engine queues the cell row or column that just entered the outer edge of the grid, plus the diagonal corner cell. Nothing is detached. `[decomp: WAT/TES::UpdateCurrentGridCell]`
- **Re-centre.** The full re-grid runs only when the player is more than 4096 units from the old cell centre, that is, roughly half a cell past the boundary. With `uGridsToLoad=3` the threshold drops to 3072. `[decomp: WAT/TES::UpdateCurrentGridCell]` **Hypothesis.** The two-stage behaviour is deliberate hysteresis, not a boundary rule; an oracle probe should walk one cell across and record when the loading message and the cell set change.

Re-centre then:

1. Processes completed cell tasks, cancels anything still queued, and waits for the tasks it cancelled.
2. Shows the loading-area message when it is enabled.
3. Rotates the grid array by the centre delta, detaching the row or column that leaves.
4. Loads every cell in the new grid on the main thread.
5. Re-anchors the exterior physics world.
6. Updates the distant terrain manager and the grass around the player.

`[decomp: WAT/TES::UpdateCurrentGridCell, TES/TES::ReloadGridCells, TES/TES::GridArrayLoad, GC/SetCenter, GA/Shift]`

A jump of at least the grid dimension detaches every cell before reloading. `[decomp: GA/Shift]` Teleporting or crossing a worldspace boundary is therefore a full reload, not a slide.

### Grid array rotation

`Shift` moves cells toward the vacated edge and clears the far row or column, then the load pass refills the empty cells. `[decomp: GA/Shift]` The centre is stored as `grid * 4096`, and the exterior world is moved to the new centre so physics overlaps are recomputed around the player. `[decomp: GC/SetGridCellPosition, C/MoveExteriorWorld]` **Hypothesis:** the physics move is what keeps Havok broadphase coordinates small; it does not change render-local coordinates.

### Buffer

Detached cells go to the end of an exterior cell buffer instead of being destroyed. The buffer holds `uExterior Cell Buffer` entries, default 36, which the GECK also marks "Do not edit". `[documented: GECK, INI Settings]` `[decomp: TES/FreeExteriorBuffer, C/Detach]` A cell flagged as standing is not freed. `[decomp: TES/FreeExteriorBuffer]`

**Hypothesis.** The buffer is the reason a short round trip does not re-read the plugin file, and the reason a long trip keeps memory bounded. A probe that counts cell forms across a 25-cell walk in both directions would confirm it.

## Streaming pipeline

Cell data loads as an asynchronous I/O task keyed by cell coordinates. A task is queued only if the cell is not already loaded and not already queued, so duplicate requests collapse. `[decomp: S5/QueueCellLoad]`

On the worker:

1. Look up or create the cell form.
2. Read `CELL`, `LAND` and the cell's references from every source file in load order.
3. Load terrain vertices and draw the land border when the debug flag is on.
4. If the cell has water and autowater applies, generate the water surface.
5. Queue the reference models.

`[decomp: ECL/LoadCellData, ECL/Run, C/QueueReferences]`

On the main thread the completed task attaches the cell's 3D to the scene. `[decomp: ECL/Finish, ECL/AttachLoadedCell]`

Ordering within a frame is not established. Completed-task processing is scheduled between other background-load work; the exact point in the idle is a `[hypothesis]` for the runtime map, which is [Runtime](runtime.md).

Loading is allowed to block. When the queue is non-empty or the grid is rebuilding, the engine raises a loading-area message and stops updating sleep on the task thread. `[decomp: WAT/TES::UpdateCurrentGridCell]` `bShowLoadingAreaMessage` defaults off, so retail does not normally show the message. `[documented: GECK, INI Settings]`

**Open:** whether retail ever blocks a frame on a cell load during normal walking, and how long that frame is. This is measurable only on a retail capture.

## References: persistent, temporary, visible distant

The file groups references by lifetime. Group type 8 is cell persistent children, 9 is cell temporary children, and 10 is cell visible-distant children. `[documented: fopdoc, Groups]`

### Persistent

A reference with the persistent record flag is kept when its cell's 3D detaches. Persistent references are held in worldspace lists, one keyed by cell coordinate and one global list, and are added to whichever cell they overlap when that cell attaches. `[decomp: W/AddPersistentReference, W/AddCellReferences, W/RemoveFromPersistentRefData]`

**Hypothesis.** Re-attachment uses the reference's current position, not its file position, so a moved persistent reference follows the player. A probe that walks a persistent object across a cell boundary would confirm it.

### Temporary

Temporary references belong to the cell's 3D. They are destroyed on detach and recreated from file on the next load, with saved state applied from the form-change map. `[decomp: C/Detach, C/QueueReferences]`

### Visible distant

Some base objects require a visible-distant reference. The base form flag drives it, and the reference is then marked visible distant when it is placed. `[decomp: C/MustBeVisibleDistant, C/SetVisibleDistant]` **Hypothesis.** Its purpose is to keep large landmarks rendered after their cell's temporary 3D unloads. The retail behaviour and the flag bit assignment need an independent check.

### Enable and disable

`XESP` is an enable parent. An initially disabled reference stays disabled until its parent enables it. `[documented: fopdoc, CELL/REFR]` [Cell records](../formats/cell-records.md) fixes how the slice reads it.

## Load, unload and reset

### Detach

Detach records the clock time, frees models, lights, sounds, obstacles and portals, moves the cell into the exterior buffer, and sets the reference list for the loaded-reference collection. `[decomp: C/Detach, C/SetDetachTime]` The clock is game hours since the save's start. `[decomp]`

### Reset on attach

Attaching a cell first handles expired references, then attaches the rest. `[decomp: C/AttachModels]` The reset decision for a cell whose detach time is not the "never detached" sentinel is:

- If the detach time is the sentinel that means a forced full reset, reset everything.
- Otherwise reset when `now - detachTime` exceeds `iHoursToRespawnCell`.

`[decomp: C/HandleExpiredReferences]`

`iHoursToRespawnCell` defaults to 72 game hours, and the GECK states that this setting controls zone respawn. `[documented: GECK, SetZoneRespawns; GECK, INI Settings]` **Hypothesis.** The same setting gates both the reference reset and the purge of the save's form-change records for that cell, because both comparisons use the same value in the decompilation. If true, a cell visited after 72 hours loses both its respawned contents and any player-caused changes that were not permanent.

**Implemented slice.** A detached cell stores every temporary container's remaining stacks and the absolute game hour of detach. Attaching restores that state while less than 72 game hours have passed; at 72 or more it drops the saved state and uses the plugin baseline. This covers the container reset only. Encounter-zone `Never Resets` is parsed from the cell's `XEZN` and keeps the saved container state indefinitely. The `iHoursToRespawnCell` GMST is still hardcoded at 72, and other changed references are not reset.

### Encounter zones

An encounter zone can veto the reset, and it gates the recalculation that follows. It has a "Never Resets" flag. `[documented: GECK, Encounter Zone]` `[decomp: BGSEncounterZone_ShouldReset, BGSEncounterZone::QNeverReset]`

The zone's level is computed the first time the player loads any of the zone's cells, then stored permanently. `[documented: GECK, Encounter Zone]` `[decomp: BGSEncounterZone::SetAttachTime, DetermineLevel]`

### Save data ageing

When a cell has been detached longer than `iHoursToRespawnCell`, the change record accumulated for that cell is dropped during cleanup, so the cell returns to its plugin baseline on the next load. `[decomp: SLD/CleanupExpiredData]` This is the mechanism a clean-room implementation needs if it stores per-reference deltas instead of a whole-cell snapshot.

**Hypothesis.** The reset is evaluated per cell, but the skip is per reference: persistent references, quest objects and references owned by a still-valid encounter zone are excluded. The exact set needs an oracle probe with a container, a quest item and a zone-owned actor.

### What is not reset

The cell's seen data, map markers and the player's discovered-location flags survive. `[decomp: SEEN, W/AddMapMarkersToList]` **Hypothesis.** The seen grid is keyed by cell and saved with the cell form; a reset does not clear it.

## Terrain quadrants and seams

The grid, the four quadrants, the shared edge row and column, the triangulation and the force-hide flags are format facts in [Terrain heightmap data](../formats/terrain-land.md).

Three engine-level points belong here:

- **Each cell is its own mesh.** The engine renders each cell from its own `LAND` data and does not stitch neighbours into one mesh. Shared samples are expected to agree; a mod or hand edit can break that. `[decomp: ECL/LoadCellData]`
- **Cell-local vertices.** Terrain vertices are relative to the cell centre and the world offset is added back for queries, for float precision. `[decomp: C, land offset accessors]` [ADR 0004](../adr/0004-world-and-cell-model.md) already fixes cell-local terrain with the entity at the cell origin.
- **Missing height data.** A cell without `LAND` height samples renders at the worldspace default land height. `[decomp: W/SetDefaultLandHeight, W/Load]` The documented field is `DNAM`. `[documented: fopdoc, WRLD]`
- **Blended layers.** Each quadrant draws its base texture plus up to six `ATXT` layers weighted per vertex. Layers that resolve to the same texture file are merged; a layer identical to the base is folded into it; weights that sum above one are normalised. A quadrant without `BTXT` uses `SDefaultLandDiffuseTexture`, shipped as `DirtWasteland01.dds`. `[decomp: L/InitLandscape, L/MergeSameFileTextures]` `[documented: GECK, INI Settings]`
- **Hidden quadrants.** The low `XCLC` bits hide individual quadrants. A hidden quadrant is not drawn even when its height samples exist. `[decomp: C/GetHideLand, L/TESObjectLAND_Load]`

Terrain texture tiling is implemented from the engine formula `sample_index / (4 / fLandTextureTilingMult)`. With the shipped default `2`, one cell spans 16 repeats, or 256 game units per tile. An independent oracle measurement of the visible tile repeat is still open under probe W13.

## Distant terrain and LOD

### The LOD settings file

A worldspace has distance terrain only if a LOD settings file exists for it, named after the worldspace and stored under `LODSettings/` relative to the data directory, with the `.DLODSettings` extension. `[decomp: S6/BGSTerrainManager::BGSTerrainManager]` Without the file the worldspace gets no distance terrain of its own, unless it inherits LOD from a parent world. `[decomp]`

The file supplies the LOD tree's level range and the world's cell bounds. From the decompilation's read order, the fields are minimum level, maximum level, root level, south-west cell X/Y, north-east cell X/Y and block level. `[decomp: S6/BGSTerrainManager::BGSTerrainManager]` The shipped `WastelandNV` file decodes as `4, 32, 128, (-64, -64), (63, 63), 4`, which confirms that order. `[observed: retail DLODSettings]`

**Current slice.** The loader reads the target worldspace's `DLODSettings`, keeps a configurable full-detail ring (`settings.world.ring_radius`, default 3 for 7x7), then selects terrain chunks with a distance quadtree. The terrain quadtree uses tuned thresholds: level 4 and level 8 within 80,000 units, level 16 within 114,688 and level 32 within 229,376, out to a 250,000-unit reach. Object LOD loads full level-4 blocks within 125,000 units of the block square, the game's `fBlockLoadDistance`; a `.High` block is only a fallback when the full file is missing. Far blocks use the terrain level chosen under them. Chunk paths and root translations are in [distant terrain LOD](../formats/lod.md). Distant terrain is lowered 8 units and each chunk hangs a `128 * level`-unit skirt from its perimeter so level joins do not show a gap; the camera far plane is raised to 300,000 and the sky dome to 280,000 so the horizon is visible. Full-detail cells hide object segments and terrain triangles per cell, as the original does. The shadow switch also renders static world meshes and terrain into the sun's shadow maps for comparison; this is a known difference from the original, which draws no sun shadows from static world geometry. Streamed cells dither in over one second while their LOD stays underneath, and dither out over LOD that is restored first, so cell and object hand-overs have no holes or hard pops. The chunk layer is reconciled when the player crosses a cell: untouched chunks stay, boundary chunks are refiltered in place and new chunks are queued under a per-frame budget. A level change keeps the old chunks drawn, spawns replacements hidden and crossfades the two dither patterns over one second once the queue is ready, so the change has no hole or hard pop. Texture differences, level morphing, tree LOD and LOD water are later work.

### Node levels and splitting

A terrain node at level `L` spans `L * 4096` units and splits into four children at level `L / 2` until the minimum level is reached, so level 32 is a 32 by 32 cell block and level 1 is one cell. `[decomp: TN/BGSTerrainNode::BGSTerrainNode]`

A node splits when the view point is inside its split distance. Split distance is the node's corner radius times `fSplitDistanceMult`. `[decomp: TN/BGSTerrainNode::ShouldSplit]` **Hypothesis.** The radius is the distance from the node's south-west corner to its centre, so a level-1 node splits at about 0.75 times that radius.

Documented defaults for the surrounding distances, all under `[TerrainManager]`: `[documented: GECK, INI Settings]`

| Setting | Default | Used for |
| --- | --- | --- |
| `fSplitDistanceMult` | 0.75 | Split-to-children distance |
| `fMorphStartDistanceMult` | 0.7 | When geometry starts morphing |
| `fMorphEndDistanceMult` | 0.65 | When morphing completes |
| `fBlockLoadDistance` | 125000 | High-priority LOD block distance |
| `fBlockLoadDistanceLow` | 50000 | Normal LOD block distance |
| `fHighBlockLoadDistanceLow` | 50000 | Nearby low-detail block distance |
| `fTreeLoadDistance` | 26000 | Distance trees are drawn |
| `bKeepLowDetailTerrain` | 1 | Keep parent terrain under split children |

Block loading and tree loading have separate distance tests against the node rectangle. `[decomp: TN/ShouldLoadBlock, ShouldLoadTrees]` **Hypothesis:** the two extra `f*BlockLoadDistanceLow` settings select between low and high detail at the same node, so the pair is a two-ring budget rather than one threshold.

### Blending and unloading

When a node splits, its parent terrain stays underneath until all four children have geometry, then the parent geometry is released. The chunk's far/near ratio is scaled per level to protect depth precision. `[decomp: TN/UpdateTerrain]`

`uTerrainTextureFadeTime` defaults to 1000 and fades a chunk's landscape texture parameters over that duration. `[documented: GECK, INI Settings]` `[decomp: TN/UpdateFadeParameters]`

### Trees and objects

In FNV, distant trees and distant statics are **object LOD**; the older terrain tree LOD was not used to build the shipped LOD. `[documented: GECK, World Spaces]` A worldspace can disable distant trees and distant object blocks independently. `[documented: GECK, INI Settings: bUseDistantTrees, bUseDistantObjectBlocks]`

Distant tree blocks are attached at one terrain level only, selected by a tree level, with a per-cell cache size. `[decomp: TN/UpdateTrees]` **Hypothesis:** the tree level is derived from the LOD settings and `fTreeLoadDistance`, not from `uGridsToLoad`.

`iDistantLODGroupWidth` defaults to 8 and groups distant object blocks for culling. `[documented: GECK, INI Settings]` `fLODBoundRadiusMult` defaults to 10. `[documented: GECK, INI Settings]`

### Imposters

An imposter is a region-scoped alternative to LOD: a full-detail reference loaded at long range and unloaded at the region's edge. The GECK documents that imposters freeze when the player is in the third cell ring from them, and can fail to render on a cell border. `[documented: GECK, Regions]` Imposters are therefore a documented parity hazard, not a rendering nicety.

### Water LOD

Distance water is a separate mesh at the worldspace's LOD water type and height, disabled by `No LOD Water` on either the worldspace or a cell. `[documented: fopdoc, WRLD/CELL; GECK, World Spaces]` `[decomp: W/GetLODWaterType]` **Hypothesis.** LOD water visibility follows the same terrain node that owns the land chunk, so the shoreline can differ from full-detail water by a cell at the seam.

## Canopy

Canopy shadow is a projected darkening texture, not a shadow map. The worldspace supplies the shadow mask texture name; if the worldspace has none, the stamp is skipped. `[documented: GECK, World Spaces]` `[decomp: C/PlaceCanopyShadow, W/TESWorldSpace_GetCanopyShadowTextureName]`

A region landscape entry also carries a texture path, and its constructor defaults to `Trees\CanopyShadow.dds`. `[decomp: RGN/TESRegionDataLandscape]` WastelandNV contains such a region, but its `WRLD` `NNAM` is a single NUL, so the original's non-empty gate skips canopy stamping in the base wasteland. `[decomp: W/TESWorldSpace_Load]` This is a parity hazard for T11: the region texture is not the worldspace gate.

Each cell owns a 64 by 64 mask. A tree stamps a radial falloff at its position, and the stamp bleeds into the masks of the eight neighbouring cells when it crosses an edge. `[decomp: C/PlaceCanopyShadow, C/CreateCanopyShadowMaskForCell]` The stamp radius comes from the tree's shadow radius and is converted to texels by dividing by 64; a zero, negative or larger-than-1024 radius falls back to 300 units. `[decomp: C/PlaceCanopyShadow]` The documented field is `CNAM` shadow radius on the `TREE` record. `[documented: fopdoc, TREE]`

The grid composites all loaded cell masks into one projected shadow-mask texture covering the whole grid, and rebuilds it whenever the grid changes. `[decomp: GC/RecreateCanopyShadowMaskTexture]` `[decomp: TES/GridArrayLoad]`

`iCanopyShadowScale` defaults to 512 and `bDoCanopyShadowPass` defaults to 1. `[documented: GECK, INI Settings]`

**Hypothesis.** The GECK's statement that canopy shadows are configured per tree base object, and its statement that region-generated canopy masks are no longer used, describe the same per-tree stamping the decompilation shows. A probe that removes one tree and watches one cell's darkening would confirm the stamp model.

## Water

### Height

The water plane for a position is resolved in this order:

1. Interior cell without the `Has Water` flag: no water.
2. The cell's `XCLW` water height.
3. A placeable water reference whose bounds contain the position can raise the height.
4. Otherwise the worldspace default water height.

`[decomp: C/GetWaterHeight]` `[documented: fopdoc, CELL; GECK, Exterior Cells]` The documented default is `DNAM` default water height. `[documented: fopdoc, WRLD]`

**Hypothesis.** The maximum, not the nearest, wins when placeable water overlaps. The decompilation compares each containing reference's height and keeps the larger.

### Placed water

The visible water mesh in an interior is a placed `PWAT` reference, not a whole-cell plane at `XCLW`. Each `PWAT` base has an `OBND` quad, a water mesh and a `DNAM` water type. A reference draws that quad at its `DATA` position and rotation, with the `OBND` X/Y extent multiplied by `XSCL` and the quad centre shifted by the scaled, rotated `OBND` centre. The cell `XCLW` height answers water-height queries and gates automatic water, but it does not by itself generate an interior surface. `[decomp: W/AddPlaceableWater, C/GetWaterHeight]` `[documented: fopdoc, PWAT]`

**Hypothesis.** The `Has Water` flag still gates placed water in interiors: an interior without the flag draws no water even when it contains `PWAT` references. Exterior placed water is drawn independently of the cell flag.

### Type

The water type is the cell's `XCWT`, else the worldspace's `NAM2`, else the parent worldspace's when the parent-use flag is set, else a built-in default. `[decomp: C/GetWaterType, W/GetWaterType]` `[documented: fopdoc, CELL/WRLD]`

A water type carries:

- Colour: shallow, deep, reflection. `[documented: GECK, WaterType]`
- Damage flag and damage per second, plus an actor effect. Vanilla FNV water types cause radiation through the effect, not the damage field. `[documented: GECK, WaterType]`
- Reflectivity, fresnel, sun power, distortion, shininess, light radius and brightness. `[documented: fopdoc, WATR]`
- Above-water and underwater fog near/far and amount. `[documented: GECK, WaterType]`
- Noise layers: wind direction, wind speed, UV scale, amplitude. `[documented: fopdoc, WATR]`
- Related day, night and underwater water types. `[documented: fopdoc, WATR: GNAM]`

**Hypothesis.** The day/night/underwater substitution selects by game time and by whether the camera is submerged, from the related-water fields. `[documented: fopdoc, WATR: GNAM]`

### Automatic water

For an exterior cell that has water and whose terrain dips below the water plane, the engine can generate a water surface mesh clipped to the terrain-water intersection line, then treat it as placeable water. `[decomp: ECL/LoadCellData, AW/GatherLineSegments, AW/GeneratePlaceableWater]`

**Hypothesis.** Generation is gated by a boolean setting and by the cell having water. The GECK documents the visible failure mode: defaults below 10500 in the worldspace default water height produce gaps in the generated mesh. `[documented: GECK, World Spaces]` That failure mode is a useful oracle check for both the gate and the mesh rule.

### Surface and underwater

Reflections and refraction are separate passes with their own distance thresholds. Documented defaults: exterior reflection threshold 300 units, interior 10; at most 2 exterior and 4 interior reflection surfaces; `bUseWaterReflections`, `bUseWaterRefractions` and `bForceHighDetailReflections` on; reflection target 1024 square. `[documented: GECK, INI Settings]`

Wading water is a separate quad with its own quad size and texture resolution. Surfaces merge into one water group when their plane normal, plane constant and owning water form agree; `fWaterGroupHeightRange` defaults to 10 and is the height band those comparisons use. `[documented: GECK, INI Settings]` `[decomp: WAT/TESWaterSystem::GetWaterZone]`

A missing water noise texture on a worldspace is documented to crash the game, so it is a load-time validation, not a cosmetic fallback. `[documented: GECK, World Spaces]`

## Weather, sky and image space

### Sky mode

The sky has four modes: none, interior, fake exterior and full. `[decomp: H/Sky::SKY_MODE]` A cell transition sets interior for an interior cell, fake exterior for an interior cell that behaves like an exterior, and full for any exterior cell. `[decomp: TES/UpdateSkyModeForCell]`

In interior mode the sky updates colour, fog, atmosphere and sun but does not advance weather. In full mode it runs the whole update. `[decomp: SKY/Sky::Update]` **Hypothesis.** The fake-exterior mode is the "behaves like exterior" cell flag; the GECK lists that flag on the cell record. `[documented: fopdoc, CELL: DATA 0x80]`

A large grid jump resets the sky mode to none before the re-grid. `[decomp: WAT/TES::UpdateCurrentGridCell]` Its purpose is unconfirmed.

### Climate

The worldspace climate is inherited from the parent worldspace when the parent-use climate flag is set. `[documented: fopdoc, WRLD: PNAM 0x10]` `[decomp: W/GetClimate]` Exterior cells always use the worldspace climate; an interior cell reports a climate only when it behaves like an exterior, and then uses its own `XCCM`. `[decomp: C/GetClimate]`

The climate selects the weather pool and the day boundaries:

- Sunrise begin and end, sunset begin and end, volatility, moon phase days, and two moon toggles. `[documented: fopdoc, CLMT: TNAM]`
- Defaults are 36, 42, 108, 114 for the four boundaries, volatility 0, phase 3, both moons on. `[decomp: CLM/TESClimate::MakeDefault]` **Hypothesis.** The four boundary bytes cover the 24-hour clock linearly. The default values are raw bytes, not hours; the conversion needs an oracle read of the in-game clock.
- Default weather is the record `0x0000015E` at 100 percent. `[decomp: CLM/TESClimate::MakeDefault]` **Hypothesis.** A default climate and default weather exist for a worldspace with no climate, and their FormIDs are fixed.

### Weather selection

Weather changes on an hourly cadence. A new weather is chosen when the game hour passes `1 + (255 - volatility) / 255 * 22` hours since the last change. With volatility 0 that is 23 hours and with volatility 255 it is 1 hour. `[decomp: SKY/Sky::UpdateWeather]` **Hypothesis.** The formula and the 22-hour span are decompilation constants; the documented meaning of volatility is only "how often weather changes".

Selection uses the override weather if there is one, else the current region's weather list for the player's region, else a random pick from the climate pool, else the default weather. `[decomp: SKY/Sky::UpdateWeather]` `[documented: fopdoc, REGN: RDWT]`

**Current slice.** The loader reads the worldspace `CNAM` climate and picks the first `WLST` entry whose chance is positive and whose optional `GLOB` is non-zero. It does not weight by chance or use the hourly cadence yet. The region list overrides the climate pick when the player is inside a weather region. The render side applies the active weather's `NAM0` sky-upper, sky-lower, horizon, fog, ambient and sunlight colours to a per-pixel gradient dome, the camera distance fog, the ambient light and the directional sun. `T` cycles the five shipped sky-colour slots so the data can be inspected in-game; this key is a temporary debug power.

`Sky::UpdateFog` computes one day factor from the climate sunrise and sunset boundaries and blends the weather's day and night fog near/far/power linearly with that factor. The current slice blends the day and night near/far pairs with that factor; fog power is not carried yet. `[decomp: SKY/Sky::UpdateFog]`

The game hour currently advances from wall-clock deltas scaled by `TimeScale`. Pause states, sleep/wait, fast travel and runtime timescale overrides are still missing; see #337.

A weather change keeps the previous weather and blends toward the new one. The blend fraction is elapsed game hours divided by the new weather's transition time, clamped at 1. `[decomp: SKY/Sky::UpdateWeather]` `[documented: GECK, Weather]` says Trans Delta is in game hours to complete the transition. The byte maps linearly between `fWeatherTransMin` and `fWeatherTransMax`, whose documented defaults are `0.01` and `0.25` game hours. Shipped New Vegas weathers store `255`, so a weather change takes 15 game minutes. `[decomp: WTH/GetWeatherData]`

**Implemented.** `SkyWeather` keeps a previous and target snapshot, advances the fraction from elapsed game hours using the parsed `TimeScale` GLOB (30 by default), and blends sky colours and both fog distance pairs. A weather request made while a transition is active waits for the next sample after it finishes. The `F4` overlay shows the transition percentage.

**Remaining weather parity.** The fraction comes from wall-clock deltas scaled by `TimeScale`, not from a real game clock. Menus, console, loading screens, sleep/wait and fast travel do not pause or jump it, and plugin/runtime `TimeScale` overrides are not followed. `fWeatherTransAccel` is not applied to script weather overrides. Time-of-day colour and fog blending is still a hard slot select rather than the original two-slot `FillColorBlend` and continuous fog factor. Hourly cadence, chance-weighted selection, region weather-list merging, clouds, precipitation, sun glare, wind, image space and weather sounds are outside this slice. Tracked by #337.

### Weather content

A weather record supplies, per time of day: sky upper, fog, ambient, sunlight, sun, stars, sky lower, horizon and cloud layer colours, plus two unused slots. `[documented: fopdoc, WTHR: NAM0]` It also supplies fog near/far and power by day and night, cloud textures for four layers, cloud layer speeds, wind speed, sun glare, precipitation fade-in and fade-out points, thunder begin, end and frequency, lightning colour, weather classification, and weather sounds. `[documented: fopdoc, WTHR; GECK, Weather]`

Weather classification is documented as not working in Fallout 3 or FNV, yet the decompilation reads it for audio selection. `[documented: GECK, Weather]` `[decomp: SKY, GetWeatherDataRaw(11)]` This is a documented-versus-decompiled conflict. **Hypothesis.** The enum is read but only partially used; the audio path is the one place it is consumed.

Six image-space modifiers are attached per weather, one per time of day: sunrise, day, sunset, night, high noon and midnight. `[documented: fopdoc, WTHR]`

### Time-of-day blending

The sky blends between the weather's six time-of-day colour sets using the climate's day boundaries and the current hour, then applies fog, wind, sun and cloud updates. `[decomp: SKY/Sky::UpdateColors, UpdateFog, UpdateWind]`

`Sky::FillColorBlend` only selects five of the six stored sets. The indices are Sunrise `0`, Day `1`, Sunset `2`, Night `3`, HighNoon `4`; index `5` (`Midnight`) is never chosen. Pre-dawn blends Night and Sunrise, dawn blends Sunrise and Day, the middle of the day blends Day and HighNoon, dusk blends Day and Sunset, and the evening blends Sunset and Night. `[decomp: SKY/Sky::FillColorBlend]`

**Implemented.** The renderer takes the two adjacent slots and their weight from the same boundaries: `sunrise_begin - 0.5`, `sunrise_end`, noon, `sunset_begin`, `sunset_end + 0.5`. The dawn and dusk halves blend Night/Sunrise/Day and Day/Sunset/Night respectively. The `T` key advances six hours for inspection.

The audio system uses its own day boundaries, separate from the climate: dawn 5, day 8, dusk 18, night 20. `[documented: GECK, INI Settings]` Do not conflate the two clocks.

### Sky objects

Stars, sun, two moons, clouds and precipitation are separate objects with their own update and their own texture loads. Clouds use up to four layers. Moons have phase lengths from the climate and update their texture when the phase changes. Precipitation uses a weather model and the fade-in/fade-out points. `[decomp: SKY/Sky::Update, SKY/moon.cpp, SKY/clouds.cpp]` `[documented: fopdoc, WTHR]`

**Hypothesis.** The moon phase advances once per climate phase length in game days, and the phase texture is loaded on demand rather than preloaded.

### Image space

Image space is a per-cell or per-worldspace post-process, selected by the cell's `XCIM` or the worldspace's `INAM`, with parent inheritance when the parent-use image-space flag is set. `[documented: fopdoc, CELL/WRLD]` `[decomp: W/GetUsableImageSpace]`

The record carries HDR, bloom, get-hit, night-eye and cinematic parameters and four enable flags. `[documented: fopdoc, IMGS]`

**Open:** the transition between two image spaces when the player crosses a boundary. The game clearly fades rather than cuts, but no documented duration or curve was found, and the decompilation's transition path was not reconstructed. This is an oracle-capture item.

## Regions

A region is a named polygon plus a set of data types that apply inside it. `[documented: fopdoc, REGN; GECK, Regions]`

### Shape and weight

The polygon is a point list; it must not self-intersect, and it can consist of several disjoint shapes. `[documented: GECK, Regions]` A region has an edge fall-off distance; generated content and blends taper linearly over that distance from the border inward. `[documented: fopdoc, REGN: RPLI; GECK, Regions]`

Point-in-polygon answers containment. The engine samples region weight at several points around a location to blend overlapping regions and to drive generated content. `[decomp: W/ContainsPoint, W/BuildRegionResults]` **Hypothesis.** The sample grid is 3 by 3 across the queried bounds, and weights are normalised region weights rather than raw polygon coverage. A probe on two overlapping grass regions would settle it.

### Priority and override

Each data type tab can be marked override with a priority from 0 to 100. Overlapping regions compare priority per tab, and a higher number wins outright; the numbers are not blended. `[documented: GECK, Regions]`

### Data types

`RDAT` type values are objects, weather, map, landscape, grass, sound and imposter. `[documented: fopdoc, REGN]` The decompilation's type enum matches, 2 through 8. `[decomp: RGN/REGION_DATA_ID]`

| Type | Runtime effect |
| --- | --- |
| Objects | Places trees, statics and landscape textures by density, slope, height, radius, clustering and variance |
| Weather | Supplies a weather list with chances for the region |
| Map | Names the area on the map |
| Landscape | Legacy; documented as no longer used |
| Grass | Legacy; documented as superseded by land textures |
| Sound | Music type, ambient sounds and weather-conditioned sounds |
| Imposter | Full-detail distant references, see the LOD section |

The GECK states the landscape and grass tabs are no longer used. `[documented: GECK, Regions]` The decompilation still loads and stores both. `[decomp: RGN/TESRegionDataManager::ApplyEntry]` **Hypothesis.** The data survives in files and is still parsed, but nothing consumes it at runtime in FNV.

### Implemented slice

The reader parses `WNAM`, `RCLR`, every `RPLI`/`RPLD` shape, and `RDAT` entries with their `RDWT`, `RDMP`, `ICON`, `RDOT`, `RDSG`, `RDID` and sound chunks. A shape rejects points outside its bounds, then applies the even-odd crossing rule. Weight is the shortest distance to a polygon edge divided by the shape's edge fall-off, clamped to `1`; a zero fall-off makes every contained point weight `1`.

At runtime the player position is sampled every 0.2 seconds. The winning weather entry is the highest `(override, priority)`, with the higher region weight breaking ties. Its first weather with a non-zero chance and a passing global is applied; outside every weather region the worldspace climate weather is restored. The active region name appears in the `F4` overlay next to the cell name.

Generated object placement, border-region blocking, the per-shape save counter, and runtime use of map, sound and imposter data are still open.

### Border regions

A region can be a border region, which stops the player leaving the polygon. Multiple overlapping border regions use only their outermost boundaries. `[documented: GECK, Regions]` `bBorderRegionsEnabled` defaults on. `[documented: GECK, INI Settings]` `[decomp: W/ContainsPoint]`

**Hypothesis.** The containment test only runs when the worldspace enables border regions and the INI allows it; the decompilation's flag check is on the worldspace, and the INI gate is not visible in the same unit.

### Region save state

A region saves a per-shape pass count used by generated-object placement so that generation is stable across loads. `[decomp: RGN/TESRegion::SaveGame]` **Hypothesis.** The counter increments when the region generates content and is persisted, so a reload does not move generated refs.

## Save-visible world state

A world save has to carry more than the plugin data. The decompilation's save paths are a checklist of what the engine considered part of the world, and every item below is a `[hypothesis]` about save layout until checked against a real save or the oracle.

### Worldspace

The worldspace save writes: encounter zone, parent worldspace and parent-use flags, climate, water type, LOD water type and height, default land and water heights, map icon and map data, world map offset, image space, world flags, object bounds, music, canopy shadow texture, water noise texture and impact swaps. `[decomp: W/TESWorldSpace::Save]`

### Cell

The cell save writes: flags, interior lighting or exterior grid coordinates, lighting template and inherit mask, water height, water noise texture, and the cell's extra-data list. `[decomp: C/TESObjectCELL::Save]` The documented subrecords those correspond to are `DATA`, `XCLL` or `XCLC`, `LTMP`/`LNAM`, `XCLW` and `XNAM`. `[documented: fopdoc, CELL]`

Cell extra data can include the cell's current region, seen data, canopy mask, water type, climate, image space, acoustic space, music type and map marker data. `[decomp: H/ExtraDataList]` **Hypothesis.** Which of these are actually written per cell versus rebuilt on load is unverified.

### Sky and weather

The sky save writes the current, last, default and override weather, the current game hour, last weather update hour, blend fraction, flags, water fog colour, fog height and fog power, and the sky mode. `[decomp: SKY/Sky::SaveGame]` The save version gates whether water fog is stored as a vector or a triple. `[decomp: SKY/Sky::SaveGame]`

### Seen data

A cell's seen grid is 256 bits with a 16 by 16 layout, saved as a fixed 32 bytes. The engine marks bits within a radius of the player and reports the cell as fully seen once the count reaches `iNumBitsForFullySeen`, documented default 248. `[decomp: SEEN/SeenData, SEEN/HasEnoughSeenPoints]` `[documented: GECK, INI Settings]` `[decomp: S5, fSeenDataUpdateRadius]`

**Hypothesis.** The 16 by 16 grid spans one cell, so the sample spacing is 256 units, and the same structure is reused in sections for interior cells. The bit order and section chaining are decompilation details that a save round-trip must confirm.

### Detach time and change records

Each cell carries a detach time in game hours. The save's change map is keyed by form ID and purged when the owning cell's detach time is older than `iHoursToRespawnCell`. `[decomp: C/SetDetachTime, SLD/CleanupExpiredData]`

### Player-level world state

The player's current grid coordinates are saved and restored before the first grid update. `[decomp: SLD, SetCurrentGridX/Y]` The player also stores an occupied region used by weather selection. `[decomp: SKY/Sky::UpdateWeather, PlayerCharacter_SetOccupiedRegion]`

## Candidate checks before design

Each probe is small and produces one expected value.

1. **Grid cadence.** Walk east across one boundary and record when the loading area appears and when the loaded cell set changes. Confirms the 4096-unit hysteresis and the queue-ahead row.
2. **Buffer.** Walk 25 cells east and back, and count cell forms and file reads. Confirms the 36-cell exterior buffer and the form versus 3D split.
3. **Reset boundary.** Set `iHoursToRespawnCell` to 1, wait 2 hours outside a cell with a container, and return. Confirms detach-time comparison and the container reset.
4. **Never-reset zone.** Repeat check 3 in a zone flagged Never Resets. Confirms the encounter-zone veto.
5. **Persistent reference.** Move a persistent reference across a cell boundary and watch which cell owns it. Confirms re-attachment by position.
6. **Canopy stamp.** Delete one tree and compare one cell's shadow mask before and after. Confirms per-tree stamping and the falloff radius.
7. **Automatic water.** Lower a worldspace default water height below 10500 and confirm the documented mesh gaps. Confirms the generation gate and the terrain-intersection clipping.
8. **Weather cadence.** Set volatility to 255 and 0 and record the hours between weather changes. Confirms the 1 to 23 hour formula.
9. **Transition time.** Set a weather's Trans Delta to a known value and time the blend. Confirms the byte-to-hours mapping and the blend denominator.
10. **LOD split.** Walk toward a distant mountain and record when the terrain detail step changes. Confirms `fSplitDistanceMult` against the node radius.
11. **Seen data.** Clear a cell, walk it, and read the save. Confirms the 16 by 16 grid and the 248-bit threshold.
12. **Image-space transition.** Cross an interior boundary and capture the frame sequence. Confirms whether the cut is a fade and over what duration.

## Open questions

- The cell state numbers are decompilation only. Which states are observable from outside the engine? `[hypothesis]`
- Does retail show the loading-area message at all during normal walking, given `bShowLoadingAreaMessage` defaults off? `[hypothesis]`
- The two-stage grid update uses 4096 units from the cell centre. Is that the real hysteresis, or an artefact of the decompiled comparison? `[hypothesis]`
- The `uGridsToLoad` odd/minimum correction is decompilation only. A user-edited even value or a value below 5 needs a retail test. `[hypothesis]`
- `iHoursToRespawnCell` is documented as 72 for zone respawn. Whether it also gates the change-record purge and the reference reset is a decompilation inference. `[hypothesis]`
- Which base forms set the visible-distant flag, and when a visible-distant reference is released, is unresolved. `[hypothesis]`
- The `DLODSettings` field order is confirmed against the shipped `WastelandNV` file. The level-selection, split and morph thresholds are still decompilation hypotheses.
- Are `fBlockLoadDistance` and `fBlockLoadDistanceLow` a two-ring pair, or two independent overrides? `[hypothesis]`
- Tree LOD level selection and `uDistantTreeBlockCacheSizePerCell` are not mapped. `[hypothesis]`
- Water height precedence when placeable water overlaps is inferred, not documented. `[hypothesis]`
- The day/night/underwater water substitution rule and its clock are unconfirmed. `[hypothesis]`
- The climate's four day-boundary bytes have no documented hour conversion. `[hypothesis]`
- The weather volatility formula, the 22-hour span, and the transition byte mapping are decompilation constants. `[hypothesis]`
- Weather classification is documented as inert but is read for audio. Which is true in retail? `[hypothesis]`
- The image-space transition curve and duration are unknown. `[hypothesis]`
- Region weight sampling and the generated-object pass counter need a save round-trip check. `[hypothesis]`
- The slice's 512-unit terrain texture tiling contradicts the documented `fLandTextureTilingMult` of 2. One of them is wrong. `[hypothesis]`

## Sources

Decompilation leads. Unit paths are relative to its source root and locate a behaviour only; none is a name to copy into code:

- `fallout_shared/exteriorcellloader.cpp` — `ExteriorCellLoader::LoadCellData`, `Run`, `Finish`, `AttachLoadedCell`, `Cancel`.
- `fallout_shared/gridcell.cpp` — `GridCellArray::Get`, `Detach`, `SetGridCellPosition`, `ReleaseGridCells`, `RecreateCanopyShadowMaskTexture`, `ClearCanopyShadowMaskTexture`.
- `fallout_shared/gridarray.cpp` — `GridArray::Shift`, `SetGridPosition`, `DetachAllCells`.
- `fallout_shared/tes.cpp` — `TES::GridArrayLoad`, `ReloadGridCells`, `FreeExteriorBuffer`, `UpdateSkyModeForCell`.
- `fallout_shared/tesworldspace.cpp` — `TESWorldSpace::LoadCell`, `LoadPartial`, `AddCell`, `RemoveCellFromMap`, `AddCellReferences`, `AddPersistentReference`, `GetCellAtGridPosition`, `GetKeyForWorldCoord`, `GetWaterType`, `GetLODWaterType`, `GetClimate`, `GetUsableImageSpace`, `ContainsPoint`, `BuildRegionResults`, `Save`.
- `fallout_shared/tesobjectcell.cpp` — `TESObjectCELL::Detach`, `AttachModels`, `QueueReferences`, `HandleExpiredReferences`, `GetWaterHeight`, `GetWaterType`, `GetClimate`, `PlaceCanopyShadow`, `CreateCanopyShadowMaskForCell`, `GetCanopyShadowMask`, `SetDetachTime`, `Clear3D`, `MoveExteriorWorld`, `Save`, `MustBeVisibleDistant`, `SetVisibleDistant`.
- `fallout_shared/teswater.cpp` — `TES::UpdateCurrentGridCell`, `TESWaterSystem::GetWaterZone`, `AddPlaceableWater`, `AddLODWater`, `UpdateWaterSystem`.
- `fallout_shared/bgsautowater.cpp` — `BGSAutoWater_GatherLineSegments`, `BGSAutoWater_GeneratePlaceableWater`.
- `fallout_shared/bgsencounterzone.cpp` — `BGSEncounterZone::SetAttachTime`, `ShouldCellRecalc`, `ShouldReset`, `QNeverReset`, `DetermineLevel`, `TESObjectCELL::GetHoursToRespawnCell`.
- `bgsterrainnode.cpp` — `BGSTerrainNode::BGSTerrainNode`, `ShouldSplit`, `ShouldLoadBlock`, `UpdateTerrain`, `UpdateTrees`, `UpdateFadeParameters`.
- `fallout_shared/sky/sky.cpp` — `Sky::Update`, `UpdateWeather`, `UpdateWeatherTransition`, `HandleClimateChange`, `SetCurrentClimate`, `ForceWeather`, `LoadGame`, `SaveGame`, `UpdateColors`, `UpdateFog`, `UpdateWind`.
- `tesclimate.cpp` — `TESClimate::ResetFormData`, `MakeDefault`, `Load`.
- `fallout_shared/tesweather.cpp` — `TESWeather::ResetFormData`, `LoadForm`, `MakeDefault`.
- `fallout_shared/region system/` — `tesregion.cpp`, `tesregiondatamanager.cpp`, `tesregiondataweather.cpp`, `tesregiondatalandscape.cpp`, `tesregiondataimposter.cpp`, `tesregionpointlist.cpp`.
- `fallout/misc/seendata.cpp` — `SeenData::GetPositionForIndex`, `HasEnoughSeenPoints`, `SetSeenBit`, `GetSaveSize`.
- `fallout/misc/saveload/bgssaveloadgame.cpp` — `BGSSaveLoadGame::CleanupExpiredData`.
- `fallout/ai/playercharacter.cpp` — `TES::InitGridCells`, `TES::ReloadGridCells`.
- `staging/blk_00520000_od.cpp` — `ExteriorCellLoader::Initialize`, `PreLoadCellData`, `QueueCellLoad`, `PostProcessCompletedTasks`, `WaitForTasks`.
- `staging/blk_006e0000_od.cpp` — `BGSTerrainManager::BGSTerrainManager`.
- `include/BGSTerrainManager.h`, `include/Sky.h`, `include/TESWeather.h`, `include/SeenData.h`, `include/ExtraDataList.h`, `include/ENUM_FORM_ID.h` — layout and enum leads.

Public documentation:

- fopdoc, Fallout: New Vegas records: [`WRLD`](https://tes5edit.github.io/fopdoc/FalloutNV/Records/WRLD.html), [`CELL`](https://tes5edit.github.io/fopdoc/FalloutNV/Records/CELL.html), [`LAND`](https://tes5edit.github.io/fopdoc/FalloutNV/Records/LAND.html), [`WTHR`](https://tes5edit.github.io/fopdoc/FalloutNV/Records/WTHR.html), [`CLMT`](https://tes5edit.github.io/fopdoc/FalloutNV/Records/CLMT.html), [`WATR`](https://tes5edit.github.io/fopdoc/FalloutNV/Records/WATR.html), [`REGN`](https://tes5edit.github.io/fopdoc/FalloutNV/Records/REGN.html), [`IMGS`](https://tes5edit.github.io/fopdoc/FalloutNV/Records/IMGS.html), [`TREE`](https://tes5edit.github.io/fopdoc/FalloutNV/Records/TREE.html), [groups](https://tes5edit.github.io/fopdoc/FalloutNV/Groups.html).
- GECK Wiki (archived): [Exterior Cells](https://web.archive.org/web/2023id_/https://geckwiki.com/index.php?title=Exterior_Cells), [World Spaces](https://web.archive.org/web/2023id_/https://geckwiki.com/index.php?title=World_Spaces), [Weather](https://web.archive.org/web/2023id_/https://geckwiki.com/index.php?title=Weather), [WaterType](https://web.archive.org/web/2023id_/https://geckwiki.com/index.php?title=WaterType), [Regions](https://web.archive.org/web/2023id_/https://geckwiki.com/index.php?title=Regions), [Encounter Zone](https://web.archive.org/web/2023id_/https://geckwiki.com/index.php?title=Encounter_Zone), [SetZoneRespawns](https://web.archive.org/web/2023id_/https://geckwiki.com/index.php?title=SetZoneRespawns), [INI Settings](https://web.archive.org/web/2023id_/https://geckwiki.com/index.php?title=INI_Settings), [ImageSpace](https://web.archive.org/web/2023id_/https://geckwiki.com/index.php?title=ImageSpace).
- UESP, [Skyrim LOD Settings File Format](https://en.uesp.net/wiki/Skyrim_Mod:LOD_Settings_File_Format) — a sibling engine revision, not the FNV layout.
