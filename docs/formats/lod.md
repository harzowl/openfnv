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
by distance. The current slice loads a level-4 grid around the target plus a
level-16 layer within three chunks of the player, and hides every LOD cell that
is loaded in full detail.

## Object and tree LOD

Object LOD uses
`Meshes\Landscape\LOD\<world>\Blocks\<world>.level<level>.x<x>.y<y>.nif`.
High-priority blocks add `.High` before the coordinates. Vanilla WastelandNV
ships level-4 object blocks only. The block NIF's root node carries the block
translation `(x * 4096, y * 4096, 0)`; anchoring the chunk at its cell origin
keeps placement correct whether or not the root translation is present. The
current slice loads the level-4 blocks inside the near grid and high-priority
blocks within 64 cells of the player. A high block also gets its matching
level-4 terrain chunk so it is not left floating.

Tree LOD uses
`Meshes\Landscape\LOD\<world>\Trees\<world>.level<level>.x<x>.y<y>.DTL` plus a
`TreeTypes.LST` atlas description. That is a later slice.
