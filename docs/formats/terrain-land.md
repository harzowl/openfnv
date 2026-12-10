# Exterior terrain heightmap data

## Overview

Exterior terrain is not a mesh in the data files. Each exterior cell carries a `LAND`
record (form type `0x42`) as a child of its `CELL` record. `LAND` holds a 33x33 sample
grid for the cell, plus optional per-sample normals and vertex colours, and optional
per-quadrant texture layers.

The original engine turns one cell into four 17x17 vertex patches, one per quadrant.
Each patch covers half of the cell on each axis and overlaps its neighbours at the
shared row and column. The file stores no triangle list and no UVs. The engine
triangulates each 128x128 sample square with an alternating diagonal, derives UVs
from a global tiling setting, and positions the patches relative to the cell centre.

The minimum to render a lit, flat-shaded heightmap is `CELL` grid coordinates plus a
`LAND` record with a `DATA` flag and `VHGT`. Normals, colours, and textures can be
synthesised, but the original data almost always supplies normals too.

## Record layout

`LAND` subrecords, in the order normally found in the file:

| Subrecord | Size | Required | Contents |
| --- | --- | --- | --- |
| `DATA` | 4 bytes | yes | Flag word. |
| `VNML` | 3267 bytes | optional | 1089 normals, 3 signed bytes each. |
| `VHGT` | 1096 bytes | optional | Float base height + 1089 signed deltas + 3 pad bytes. |
| `VCLR` | 3267 bytes | optional | 1089 colours, 3 unsigned bytes each. |
| `BTXT` | 8 bytes | optional | Base texture for one quadrant. |
| `ATXT` | 8 bytes | optional | Header for one additional layer. |
| `VTXT` | multiple of 8 bytes | optional | Per-vertex weights for the preceding `ATXT`. |
| `VTEX` | multiple of 4 bytes | legacy | Array of `LTEX` FormIDs. Not consumed by the FNV loader. |

`DATA` is a 32-bit flag word. The engine only keeps the low three bits:

| Bit | Meaning |
| --- | --- |
| `0x01` | Height map present. When set, `VHGT` and `VNML` are written together. |
| `0x02` | Vertex colours present (`VCLR`). |
| `0x04` | Texture layers present (`BTXT` / `ATXT` / `VTXT`). |

Higher bits are ignored on load. A `LAND` record with none of the low three bits set
contributes no geometry or colour, and the cell falls back to the worldspace default
land height.

`VNML` and `VCLR` both have 1089 entries, one per grid point, laid out as 33 rows of
33 columns. `VHGT` has the same 33x33 grid, plus a float base and three trailing pad
bytes, for 4 + 1089 + 3 = 1096 bytes.

`BTXT` and `ATXT` share an 8-byte shape:

| Offset | Type | Meaning |
| --- | --- | --- |
| 0 | `uint32` | `LTEX` FormID, or zero. |
| 4 | `uint8` | Quadrant, 0..3. |
| 5 | `uint8` | Unused. |
| 6 | `uint16` | Layer index for `ATXT`; unused for `BTXT`. |

A `BTXT` gives one quadrant its base texture. An `ATXT` gives the next `VTXT` its
quadrant and layer. Up to six additional layers per quadrant are handled by the FNV
engine; larger layer indices are clamped. The base texture is separate from those six.

`VTXT` is an array of 8-byte entries until the next subrecord:

| Offset | Type | Meaning |
| --- | --- | --- |
| 0 | `uint16` | Vertex position in the quadrant's 17x17 grid, 0..288. |
| 2 | `uint16` | Unused. |
| 4 | `float32` | Weight, normally 0.0..1.0. |

A `VTXT` only applies to the `ATXT` immediately before it. Entries are sparse: missing
vertices have zero weight. The base layer is the remainder; the engine clamps the layer
sum at 1.

## Grid layout and world placement

Cell grid coordinates come from the `CELL` record's `XCLC` subrecord (signed 32-bit X
and Y, followed by a flag word). One cell is 4096 world units on each axis. The world
origin of a cell is:

```
worldX = cellGridX * 4096
worldY = cellGridY * 4096
```

A cell owns positions from its origin up to, but not including, origin + 4096. Negative
coordinates behave the same way: the cell index is the floor of `world / 4096`.

The height grid is 33x33 samples. Consecutive samples are 128 units apart, so 32
intervals span 4096 units. Row 0 is the bottom (south) edge and column 0 is the left
(west) edge. The bottom row and left column duplicate the neighbouring cell's top row
and right column, so cells join without gaps.

The cell is split into four quadrants. Quadrant index is `q = quadY * 2 + quadX`, where
`quadX = q % 2` and `quadY = q / 2`:

| q | Name | Grid start (row, col) | Local origin relative to cell centre |
| --- | --- | --- | --- |
| 0 | bottom left | (0, 0) | (-2048, -2048) |
| 1 | bottom right | (0, 16) | (0, -2048) |
| 2 | top left | (16, 0) | (-2048, 0) |
| 3 | top right | (16, 16) | (0, 0) |

Each quadrant is a 17x17 patch: 16 sample intervals per axis, with the 17th row and
column shared with the adjacent quadrant. For local column `c` and row `r` in 0..16,
the vertex position relative to the cell centre is:

```
localX = (q % 2) * 2048 - 2048 + c * 128
localY = (q / 2) * 2048 - 2048 + r * 128
worldX = cellGridX * 4096 + 2048 + localX
worldY = cellGridY * 4096 + 2048 + localY
```

The two forms are equivalent. The engine keeps render vertices relative to the cell
centre for float precision, and adds the centre back for world-space queries.

Each quadrant has 16 * 16 * 2 = 512 triangles, 2048 per cell. The diagonal alternates
in a checkerboard pattern: squares with an even sum of local X and Y indices use one
diagonal, odd squares use the other. The original engine also picks the matching
triangle for height queries, so a different diagonal changes both the silhouette and
walking height slightly.

## Height decoding

`VHGT` stores a float base followed by signed byte deltas. The grid is reconstructed
with a two-dimensional cumulative sum, not a flat scan:

```
prev = base
for i in 0..1088:
    h[i] = prev + delta[i]

    if (i + 1) % 33 == 0:
        prev = h[i - 32]   // first column of the row just finished
    else:
        prev = h[i]
```

The leftmost column accumulates vertically from the previous row's first sample. Every
other sample accumulates horizontally within its row from the sample to its left. This
is why the format notes say the first column offsets all terrain to its north, while
the rest offsets terrain to the east on that row.

The base and the deltas are in units of 8 world units. The engine truncates the
reconstructed value to an integer before scaling:

```
z = trunc(h[i]) * 8
```

So one delta step is 8 world units, and a single sample can step by at most
127 * 8 = 1016 units from its neighbour. The file stores no minimum, maximum, or centre
height. The engine computes those after loading, subtracts the grid's mid-height from
the render vertices, and adds it back when converting to world space. A parser can
ignore that entirely and keep absolute `z`.

## Normals

`VNML` holds 1089 signed byte triples in X, Y, Z order. Each component is divided by
127, and the resulting vector is normalised. Missing normals fall back to straight up
`(0, 0, 1)`. The engine warns when a cell has heights but no normals, and can regenerate
normals from the height grid. A renderer should compute normals from the heights rather
than trust absent or degenerate vectors.

## Colours

`VCLR` holds 1089 unsigned byte triples in red, green, blue order. Each channel is
divided by 255 and alpha is set to 1. If the colour flag is absent, the engine fills
the patch with white, so the colour layer can be skipped for a first render.

## Texture layers

Texture data is per quadrant, not per cell-wide layer. Each quadrant can have one base
texture (`BTXT`) and up to six additional textures (`ATXT` plus `VTXT` weights). Each
vertex carries six weights, one per additional layer; the base gets the remainder.
`VTXT` entries only appear where a layer is non-zero, so a quadrant can be described
by a handful of entries or a full 289-point mask.

Textures are `LTEX` records, which point at a `TXST` texture set, which in turn points
at the DDS files. If no `BTXT` is present the engine uses its configured default
landscape texture: the `SDefaultLandDiffuseTexture` setting, shipped as
`DirtWasteland01.dds`.

Layers that resolve to the same texture file are merged by summing their weights; a
layer that resolves to the base texture is folded into the base instead. When the
six weights at a vertex sum above one, the engine normalises them and the base gets
zero.

No UVs are stored. The engine derives them per quadrant from the `fLandTextureTilingMult`
setting:

```
uv = sample_index / (4 / fLandTextureTilingMult)
```

The shipped default is `2`, so one 4096-unit cell spans 16 texture repeats, or 256
game units per tile. The quadrant's outer sample lands on an integer UV, so the
per-quadrant UV origin does not create a visible seam. `[decomp: L/InitializeStatics]`
`[documented: GECK, INI Settings]`

## Minimal subrecord set

For a renderable heightmap of one exterior cell:

1. `CELL` with `XCLC` for the grid X/Y.
2. `LAND` with `DATA` bit `0x01` set.
3. `VHGT` for the 33x33 heights.
4. `VNML` if present; otherwise generate normals from the heights.
5. `VCLR` if present; otherwise use white.
6. `BTXT`/`ATXT`/`VTXT` if present; otherwise use one default land texture or a flat
   colour.
7. A `WRLD` record with `DNAM` if cells without `LAND`, or LAND records without height
   data, must still render at the worldspace default land height.

If `LTEX`/`TXST`/DDS resolution is not ready yet, steps 2 and 3 alone give a valid,
walkable heightmap mesh; colours and textures are independent layers on top.

## Edge cases

- `LAND` records are commonly compressed as a whole record. Decompress before walking
  subrecords.
- A cell may have no `LAND` record at all. Use the worldspace `DNAM` default land height
  (first float) rather than dropping the cell.
- Chunks can be present without their `DATA` bit or missing despite it. Gate each chunk
  on its flag; ignore unexpected chunks.
- Validate quadrant 0..3 and layer 0..5. Out-of-range indices index fixed-size engine
  arrays and are not safe.
- `VTXT` without a preceding `ATXT` has no target and must be ignored. A `VTXT` size
  that is not a multiple of 8 is malformed.
- `VTEX` is a legacy Oblivion-era texture list. The FNV loader does not read it; use
  `BTXT`/`ATXT`/`VTXT`.
- Shared rows and columns should match the neighbouring cell, but mods and hand edits
  can break that. Render each cell from its own grid rather than assuming the seam is
  identical.
- `XCLC` has force-hide-land flags, one bit per quadrant. A hidden quadrant is not
  drawn even when its height data exists.
- Cell coordinates are limited to signed 16-bit range by the worldspace lookup, so
  grid values beyond -32768..32767 are invalid.
- The height step is truncation, not rounding. Re-encoding heights can drift by up to
  7 world units per sample unless the original truncation is reproduced.
- Very large base values or accumulated deltas can exceed the nominal signed-byte step
  range even though individual deltas fit.

## Open questions

- The exact built-in fallback height used when a worldspace has no `DNAM` is not
  confirmed. The engine's static terrain template uses -2048, which is a reasonable
  placeholder.
- `DATA` bits above `0x04` are masked off by the engine. Their meaning in files, if any,
  is unknown.
- Public documentation varies on the maximum number of additional layers. The FNV
  engine's arrays hold six, and the loader clamps larger indices to five; use six.
- Normal byte scale is 127 in the engine's load and save paths. That is the value to
  implement.
- `VTEX` appears in format docs but is not touched by the FNV terrain loader. Old or
  converted files may still contain it.

## Sources

- fopdoc, Fallout: New Vegas `LAND` record:
  https://tes5edit.github.io/fopdoc/FalloutNV/Records/LAND.html
- fopdoc, Fallout: New Vegas `CELL` record (`XCLC`):
  https://tes5edit.github.io/fopdoc/FalloutNV/Records/CELL.html
- fopdoc, Fallout: New Vegas `WRLD` record (`DNAM`):
  https://tes5edit.github.io/fopdoc/FalloutNV/Records/WRLD.html
- fopdoc, Fallout: New Vegas `LTEX` record:
  https://tes5edit.github.io/fopdoc/FalloutNV/Records/LTEX.html
- UESP, Oblivion mod file format `LAND` (units, delta grid, quadrants, `VTXT`):
  https://en.uesp.net/wiki/Oblivion_Mod:Mod_File_Format/LAND
- UESP, Morrowind mod file format `LAND` (`DATA` flag bits):
  https://en.uesp.net/wiki/Morrowind_Mod:Mod_File_Format/LAND

Behaviour described above was cross-checked against the original engine.
