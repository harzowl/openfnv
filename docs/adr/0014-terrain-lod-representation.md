# 0014: Terrain LOD representation and seam-free transition

## Status

Accepted.

## Context

The generated level-4 and level-8 blocks currently sample every fourth height point,
so the spacing is 512 units at every level. A generated level 32 would be 257×257
vertices for one 32-cell block — full density at the horizon, not a density LOD.
The generator also picks a base texture and six layers per block, so adjacent
blocks can sample different textures and channel orders at the same world position.
That is the visible texture edge, not a border-sampling gap. Skirts hide geometric
cracks but can still show a hard edge at grazing angles.

Full-detail terrain is a 128-unit grid split into four 17×17 quadrants per cell.
[ADR 0013](0013-world-renderer-boundary.md) fixes the 4-cell chunk quadtree and the
shared instance store.

## Decision

### Density pyramid

- Levels 4, 8, 16 and 32 sample 512, 1024, 2048 and 4096 units respectively, so
  every block is about 33×33 vertices.
- Heights come from a cached per-worldspace `i16` pyramid with a 512-unit base and
  mips at 1024, 2048 and 4096. It is built from `LAND`, generated in tiles on
  demand, and cached with the same key discipline as the meshes.
- The 128-unit full-detail `LAND` is used only for the transition strip at the
  loaded edge.

### Representation and cracks

- Keep the cached block quadtree aligned to the `DLODSettings` grid. A camera-centred
  geometry clipmap stays a measured alternative, not the baseline.
- Join adjacent levels with transition strips and height morphing. Skirts remain a
  safety net, never the primary mechanism.
- Join LOD to full detail with a strip that refines the LOD edge to the 128-unit
  full-detail edge. Remove the 8-unit lowering once the strip holds.

### Textures

- Replace the per-block base and six-layer palette with a texture array of the
  landscape textures plus per-texel layer indices and weights. Any block can then
  reference any layer without a palette change.
- Move full-detail terrain to the same array material. Two sampling models meeting
  at the seam will always show something; one model on both sides is the only way
  to make the join invisible.
- Coarsen the weight and index maps with the level: level 4 stays at 128 units to
  match the full-detail edge; level 8 and above use coarser maps, keeping each
  block's map near 257×257.

### Selection and morph

- Select by projected screen-space error on vertex spacing. The initial threshold
  is calibrated to reproduce the documented `fSplitDistanceMult` of 0.75 at the
  reference view.
- Morph over the documented 0.7 → 0.65 band, which supplies the deadband by
  construction.
- Add a hold time or a wider deadband only if the calibration harness measures
  oscillation, and record the measured reason.
- Keep the parent level drawn until the child is resident. Terrain never uses an
  alpha fade; a dither is a last-resort fallback, not the normal path.

### Cache

- Bump the generator and format versions. Old terrain caches regenerate.
- Weight and index maps, array layers and transition strips count against the
  residency budget from ADR 0013.

## Consequences

- Every level has a bounded vertex count; far terrain cost drops by 4×, 16× and 64×
  at levels 8, 16 and 32.
- Texture edges are removed by construction rather than by widening a border.
- Full-detail terrain moves to the array material. This is a larger material change,
  but it is what makes the full-detail seam genuinely invisible.
- Transition strips add a small per-boundary mesh, rebuilt only when a neighbour's
  level changes.
- The initial distance behaviour matches the original ratios; the final
  screen-space threshold is set by the calibration prototype.
- The clipmap remains the fallback if the block quadtree cannot reach the target.

## Alternatives considered

- **Constant 512-unit density.** Too many far vertices for 600 fps.
- **Skirts only.** Hides cracks but can leave a visible hard edge.
- **One global six-layer palette.** Guarantees continuity but loses local variety.
- **Superblock palettes.** Moves the edge instead of removing it.
- **World-space virtual texture.** The scale-out option, but more complex than the
  array for this stage.
- **Dither crossfade.** Not geometrically continuous.
- **Change the full-detail grid to match the LOD.** A parity change, rejected.

## References

- Decision ticket #444.
- [ADR 0013](0013-world-renderer-boundary.md).
- [Distant terrain LOD](../formats/lod.md),
  [World](../parity/world.md#distant-terrain-and-lod),
  [Rendering](../parity/rendering.md#lod).
- Research: distant LOD and streaming contract.
