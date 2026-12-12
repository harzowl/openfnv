# Distant LOD and streaming contract

This page separates what a replacement world renderer must preserve for parity from
what it is free to change. It is an input to the distance-based dynamic LOD effort,
not a description of the current slice.

Legend: `[documented]` public GECK or format documentation; `[observed]` shipped
retail data or a recorded measurement; `[hypothesis]` a lead that still needs an
oracle test; `[project]` a current OpenFNV choice, not original behaviour.

## The loaded cell grid

- `uGridsToLoad` defaults to **5**, which is a 5 by 5 loaded area centred on the
  player cell. `[documented: GECK, INI Settings]`
- The GECK marks the setting "Do not edit". The original forces the value odd and
  at least 5, or at least 3 in a small worldspace. `[hypothesis: retail probe still
  needed for the forced bounds]`
- The grid moves in two stages: the entering row/column is queued when the player
  changes cell, and the full re-centre runs only after the player is roughly half a
  cell past the old centre. `[hypothesis: the hysteresis is recorded in the parity
  page but not yet oracle-tested]`
- `uExterior Cell Buffer` defaults to **36** and keeps detached cells cached.
  `[documented: GECK, INI Settings]`

The new renderer may decouple rendering from this grid, but the simulation still
loads and unloads cells on the original rule.

## Terrain LOD

### Settings and chunks

A worldspace has distant terrain only when `LODSettings\<world>.DLODSettings`
exists. The shipped file is a 24-byte little-endian header: minimum level, maximum
level, root level, south-west cell X/Y, north-east cell X/Y, and object block level.
`[observed: retail DLODSettings layout and WastelandNV values]`

`WastelandNV` decodes as `min 4`, `max 32`, `root 128`, south-west `(-64, -64)`,
north-east `(63, 63)`, block level `4`. `[observed]`

Terrain chunks live at
`Meshes\Landscape\LOD\<world>\<world>.level<level>.x<cell_x>.y<cell_y>.nif`, where
`level` is the chunk size in cells and the coordinates are the chunk's south-west
cell, not a block index. The root node carries the world translation. `[observed]`

The shipped WastelandNV stack has level 4 (1319 chunks), level 8 (256), level 16
(64) and level 32 (16). `[observed]`

### Selection

- A terrain node at level `L` spans `L * 4096` units and splits into four children
  at `L / 2` down to the minimum level. `[documented: GECK, World Spaces]`
- Split distance is the node's corner radius times `fSplitDistanceMult`, default
  **0.75**. `[documented: GECK, INI Settings]` The exact radius definition is a
  `[hypothesis]`; the parity page proposes south-west corner to centre.
- Geometry morphs between `fMorphStartDistanceMult` **0.7** and
  `fMorphEndDistanceMult` **0.65**. `[documented: GECK, INI Settings]`
- `bKeepLowDetailTerrain` defaults to **1**: the parent stays under the children.
  `[documented: GECK, INI Settings]`
- Landscape texture parameters fade over `uTerrainTextureFadeTime` **1000 ms**.
  `[documented: GECK, INI Settings]`
- Level changes request the new chunks while the old ones stay drawn, then crossfade
  over about one second with complementary dither patterns. `[observed: shipped
  behaviour and the project parity record]`

## Object and tree LOD

- Object LOD uses
  `Meshes\Landscape\LOD\<world>\Blocks\<world>.level<level>.x<x>.y<y>.nif`.
  `[observed]`
- The object block level comes from the `DLODSettings` block level; for
  `WastelandNV` it is **4**. `[observed]`
- A full block loads within `fBlockLoadDistance`, default **125000** units (about
  30 cells) of the block square. `[documented: GECK, INI Settings]`
- `fBlockLoadDistanceLow` and `fHighBlockLoadDistanceLow` default to **50000**.
  Whether they form a second ring or are independent overrides is a `[hypothesis]`.
- A `.High` block is the file with `.high` before the coordinates. It is not a
  higher-detail tier: it holds the objects that remain visible at long range and is
  used only when the full block file is missing. `[observed]`
- `iDistantLODGroupWidth` default **8** groups distant object blocks for culling.
  `[documented: GECK, INI Settings]`
- `fLODBoundRadiusMult` default **10**. `[documented: GECK, INI Settings]`
- `bUseDistantTrees` and `bUseDistantObjectBlocks` can disable the two families
  independently. `[documented: GECK, INI Settings]`
- In FNV distant trees and distant statics are both object LOD; the older terrain
  tree LOD was not used to build the shipped LOD. `[documented: GECK, World Spaces]`
- `fTreeLoadDistance` defaults to **26000**. `[documented: GECK, INI Settings]`
- Tree LOD uses `Meshes\Landscape\LOD\<world>\Trees\<world>.level<level>.x<x>.y<y>.DTL`
  plus a `TreeTypes.LST` atlas description. `[observed]`

## Per-NIF LOD

- `NiLODNode` selects exactly one child, by distance range (`NiRangeLODData`) or
  screen proportion (`NiScreenLODData`). `[documented: GECK, NiLODNode]`
- `BSFadeNode` fades a whole object by distance unless `No Fade` is set.
  `[documented: GECK, NIF Block Types; GECK, NIF Shader Properties]`
- Documented fade settings: `iFadeNodeMinNearDistance` **500**, `fFadeOutTime`
  **2**, `fFadeInTime` **44593**, `fDistanceMultiplier` **1**,
  `fLODBoundRadiusMult` **10**. The unit and meaning of `fFadeInTime` are not
  established. `[documented: GECK, INI Settings]` `[hypothesis]`

## Texture LOD

`iTexMipMapSkip`, `iTexMipMapMinimum`, `iMaxAnisotropy`, `fLODTreeMipMapLODBias`
and `fLocalTreeMipMapLODBias` change sampling independently of geometry LOD.
`[documented: GECK, INI Settings]`

## What is parity

A replacement renderer must preserve:

1. **Content and placement.** The same references exist at the same world
   positions with the same activation and gameplay. LOD may change how they are
   drawn, never whether or where they are.
2. **Visible set at a pose.** At an acceptance pose, the same objects and terrain
   are visible at distance, with no missing or doubled object at a transition.
3. **Seam alignment.** Object, terrain and tree LOD agree at cell and chunk seams.
4. **Toggle semantics.** `bUseDistantTrees`, `bUseDistantObjectBlocks` and
   `bKeepLowDetailTerrain` still control the same observable families.
5. **No holes.** Every hand-over keeps every pixel covered; a coarse level never
   opens a gap to the background.
6. **Texture appearance.** Painted landscape layers, vertex colours and object
   materials stay recognisable at distance; geometry LOD does not silently become a
   flat colour.
7. **Per-NIF selection.** Where a NIF uses `NiLODNode` or `BSFadeNode`, the chosen
   child and fade boundary remain equivalent at the same distance or screen
   proportion.

## What is renderer freedom

The renderer may replace, provided the parity checks above hold:

- the LOD mesh representation (block meshes, clipmaps, decimated meshes,
  impostors);
- the selection metric (true 3D distance and projected screen size instead of a
  node quadtree or a fixed cell ring);
- split distances and hysteresis, as long as the visible result matches at the
  acceptance poses;
- the transition technique (geometric morphing, stitching or crossfade) as long as
  terrain stays continuous and object LOD has no visible pop;
- culling, batching, instancing and GPU-driven draw submission;
- LOD generation, caching and residency, including generating object LOD from the
  source NIFs instead of using the shipped block files;
- the active object-LOD level per block, if appearance is preserved;
- texture and mip residency, if the sampled result stays within tolerance.

## Open questions

- The exact split-radius definition used by `fSplitDistanceMult`.
- Whether `fBlockLoadDistanceLow` and `fHighBlockLoadDistanceLow` are a two-ring
  pair or independent overrides.
- How the distant-tree level is derived from `DLODSettings` and
  `fTreeLoadDistance`.
- The unit and meaning of `fFadeInTime`.
- Whether the one-second complementary dither is a hard original behaviour or one
  implementation of a fade contract.
- Whether `bKeepLowDetailTerrain` is a visual requirement or a streaming budget in
  the original.

## Sources

- GECK: INI Settings, World Spaces, Exterior Cells, NiLODNode, NIF Block Types,
  NIF Shader Properties.
- Shipped `DLODSettings` and LOD chunk layout as recorded in
  [Distant terrain LOD](../formats/lod.md).
- OpenFNV parity pages: [World](world.md#distant-terrain-and-lod),
  [Rendering](rendering.md#lod), [Platform](platform.md).
