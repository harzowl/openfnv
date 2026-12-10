# 0004: World and cell model

## Status

Accepted.

## Context

The slice loads a 5x5 ring of exterior cells around the target. The renderer, physics, and cell loader all need the same units, origin, and terrain alignment, or objects float and seams split.

The format docs fix the numbers: 4096 units per cell, a 33x33 height grid at 128-unit spacing, and Z-up Gamebryo coordinates.

The next slices grow to a ring of loaded cells. The types and the index have to make that a set update, not a rewrite.

## Decision

- The world unit is the game unit. One unit is about 1.43 cm. That is documentation, not a conversion.
- Data and game code work in Z-up game space. The engine converts to Bevy's Y-up once, at the seam: `(x, y, z) -> (x, z, -y)`.
- Positions use named types, not tuples:

  ```rust
  pub struct WorldPosition { pub x: f32, pub y: f32, pub z: f32 }
  pub struct EulerAngles { pub x: f32, pub y: f32, pub z: f32 }
  pub struct CellCoord { pub x: i32, pub y: i32 }
  ```

  Rotations are radians, Euler XYZ, matching the original orientation matrix.
- A cell's origin is `(coord.x * 4096, coord.y * 4096)` and it owns `[origin, origin + 4096)` on each axis. Negative coordinates use floor division.
- `CellSpace` is an enum: `Exterior { coord: CellCoord }` or `Interior { form_id: FormId }`. `CellId { worldspace: FormId, space: CellSpace }` identifies a cell. The slice supports exterior only; the loader returns `Unsupported` for an interior.
- Exterior reference positions are absolute world coordinates. Interior reference positions are cell-local. The loader normalises both to `WorldPosition` in the cell's space; the slice only sees exterior.
- `WorldGrid` indexes `CellCoord -> CellId` per worldspace, built once. Lookup is O(1); there is no per-frame scan.
- Terrain sample `(0,0)` is the cell's south-west corner. Samples are 128 units apart, 33x33, and the last row and column are shared with the neighbour. Height is `trunc(base + cumulative delta) * 8`. Terrain vertices are cell-local; the entity is placed at the cell origin.
- The loader keeps a 5x5 exterior ring around the player, matching the original's default `uGridsToLoad=5`. Each cell contributes its `LAND` terrain, landscape textures, static references, and colliders. The coordinate set is bounded.
- Crossing a cell boundary moves the ring by one row or column: entering cells load, leaving cells unload, and the target cell's same 25 cells stay put. The player spawn is set once at startup, not on a ring move.
- Persistent references live under a separate root and are not despawned with their cell. Temporary references, terrain, and colliders belong to the cell root; a landscape texture path is removed only when no loaded cell still uses it.

## Consequences

One unit system, one origin rule, and one conversion point. Cell lookups are O(1). The 5x5 ring is a bounded set; moving it with the player is a set update, not a new model.

## Amendments

- Phase 7 distant terrain (#300) widened the full-detail ring from 5x5 (radius 2) to 9x9 (radius 4) so it always contains the level-4 LOD block that owns the target cell and keeps low-detail object blocks farther from the camera. Level-4 terrain chunks fill beyond that block; the block under full detail is skipped.
