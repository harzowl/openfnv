# Distant terrain LOD

Fallout New Vegas distance terrain is a set of pre-generated meshes outside the
full-detail cell grid. The first-worldspace files live under
`Meshes\Landscape\LOD\<worldspace>\` and their matching textures under
`Textures\Landscape\LOD\<worldspace>\`.

## `DLODSettings`

A worldspace has distance terrain only when
`LODSettings\<worldspace>.DLODSettings` exists. The shipped file is a 24-byte
little-endian header:

| Offset | Type | Meaning |
| --- | --- | --- |
| 0 | `u32` | Minimum LOD level, in cells per chunk |
| 4 | `u32` | Maximum LOD level where blocks start loading |
| 8 | `u32` | Root level, normally the worldspace size in cells |
| 12 | `i16`, `i16` | South-west cell X and Y |
| 16 | `i16`, `i16` | North-east cell X and Y |
| 20 | `u32` | Object-LOD block level |

`WastelandNV` decodes as `min 4`, `max 32`, `root 128`, south-west `(-64, -64)`,
north-east `(63, 63)`, block level `4`. The header is observed retail data, not
just the decompilation read order.

## Terrain chunks

A terrain chunk path is:

```text
Meshes\Landscape\LOD\<world>\<world>.level<level>.x<cell_x>.y<cell_y>.nif
```

`level` is the chunk size in cells. `cell_x` and `cell_y` are the chunk's
south-west cell coordinates, not block indices. A level-8 chunk covers cells
`(x, y)` through `(x + 7, y + 7)` and its mesh spans `8 * 4096 = 32768` game
units on each horizontal axis.

The chunk NIF's root node already carries the world translation
`(cell_x * 4096, cell_y * 4096, 0)`. Do not add the block origin again or the
chunk lands at twice its offset. The mesh's local Z values are absolute game
heights.

The shipped WastelandNV stack has level 4 (`1319` chunks), level 8 (`256`),
level 16 (`64`) and level 32 (`16`) chunks. The engine selects a quadtree level
by distance. The current slice uses the reference 64-bit engine's calibrated
values: a chunk splits while the view is nearer than
`max(50,000, 1.5 * chunk side)`, which puts level 4 within 50,000 units, level 8
within 98,304, level 16 within 196,608 and level 32 beyond. Terrain selection reaches 250,000
units; the camera far plane is 300,000 and the sky dome 280,000 so the far
chunks are not clipped. Every LOD cell that is loaded in full detail is hidden.
Neighbouring chunks do not share edge vertices, so each terrain chunk hangs a
skirt `128 * level` game units deep from every open edge; the skirt hides the
crack where a coarser chunk meets a finer one and where a chunk is cut open for
full detail.

## Level changes

A level change requests the new chunks while the old ones stay drawn. New
chunks spawn with the dither hidden and the old stay fully drawn until every
queued replacement has spawned, or 0.2 seconds have passed. Then old and new
crossfade over one second: the old steps from 16/16 pixels drawn to 0, the new
from 0 to 16/16. The complementary dither patterns keep every pixel covered, so
the level change has no hole or hard pop. Chunks that become obsolete during a
crossfade wait for the next one, so a changing selection never cuts a surface
that is still fading.

Full-detail cells use the same dither. A streamed cell is spawned hidden and
dithers in over one second; its LOD triangles and object segments stay under it
until it is fully drawn, so the ground and objects are never missing during the
hand-over. A cell that leaves the ring re-enters the LOD mask at once and dithers
out over the LOD that is already beneath it.

## Object and tree LOD

Object LOD uses
`Meshes\Landscape\LOD\<world>\Blocks\<world>.level<level>.x<x>.y<y>.nif`.
High-priority blocks add `.High` before the coordinates. They are not a
higher-detail variant: `Blocks\<world>.level4.high.x<x>.y<y>.nif` holds only the
objects that remain visible at long range. The block NIF's root node carries
the block translation `(x * 4096, y * 4096, 0)`; anchoring the chunk at its cell
origin keeps placement correct whether or not the root translation is present.

A full block loads when the view is within 125,000 units (about 30 cells) of the
block square, the game's `fBlockLoadDistance`. A `.High` block is used only when
the square has no full block file, so it is a fallback rather than a separate
distance tier.

Tree LOD uses
`Meshes\Landscape\LOD\<world>\Trees\<world>.level<level>.x<x>.y<y>.DTL` plus a
`TreeTypes.LST` atlas description. That is a later slice.
