# 0015: Generated object LOD pipeline

## Status

Accepted.

## Context

Object LOD is still the shipped block NIFs: one level-4 block per area, atlas
alpha-cutout, loaded within `fBlockLoadDistance`. There is no per-object distance
LOD. `NiLODNode` and `BSFadeNode` are parsed, but every child is currently emitted,
so authored per-NIF LOD does not switch.

NIF meshes carry positions, normals, tangents, one UV set and vertex colours.
Materials carry base, normal, glow, height and environment maps plus shader flags.
A generated LOD must preserve more than triangles.

[ADR 0013](0013-world-renderer-boundary.md) fixes the shared instance store and the
per-cell segment model. [ADR 0014](0014-terrain-lod-representation.md) fixes the
terrain side.

## Decision

### LOD chain

- Each static base mesh gets up to three generated levels plus the full mesh: a mid
  decimated mesh, a far decimated mesh, and an impostor. Simple meshes stop early.
- Levels are built to a shared screen-space error budget. The calibration harness
  sets the shared distances and tolerance; there is no per-object hand-tuning.
- Object LOD is selected per instance by projected size and 3D distance, as
  ADR 0013 requires.

### Far representation and batching

- The far representation is a view-grid impostor atlas: 8 yaw by 2 pitch, with
  resolution scaled to the object's size at the swap distance, about 128² for small
  props and 256² for large ones. It stores albedo, normal and depth, and is shaded
  at runtime so weather and time of day stay consistent.
- Near and mid levels are per-object decimated meshes with per-object dithered
  crossfades.
- Far impostors are composed into a per-block atlas and drawn as one mesh per
  block, because the block is already the residency unit and the far object is only
  a few pixels. Per-object atlases batched through a texture array are the tracked
  alternative if the block swap measures visible.

### Decimation and materials

- Decimate with meshoptimizer's attribute-aware simplification and seam locking.
  A custom quadric-error simplifier is the fallback if the dependency is rejected;
  vertex clustering is too coarse.
- Keep material groups at near and mid, preserve alpha-test and two-sided flags, and
  let the far atlas collapse them. Glass and true transparency keep their authored
  representation or a separate pass. Foliage cutouts keep alpha-test.
- Merge `SCOL` by material before simplifying. Trees use cross-card geometry and a
  dedicated alpha-tested tree atlas, not a normal prop impostor.

### Scope

- Generate LOD for static base meshes that are visible at the target distance:
  `STAT`, `MSTT`, `SCOL` parts and trees.
- Tiny clutter below a calibrated projected-size cutoff is merged into block-level
  LOD rather than given its own chain.
- Actors, skinned meshes, particles, water and effects stay out of this pipeline.

### Identity and cache

- Key each chain by a content hash of the resolved mesh data and material set, plus
  the generator version and quality preset. Not the `FormID` and not the NIF path,
  because load order can override a path and shared meshes must bake once.
- Cache in a content-addressed pack store with an index: one record per chain, plus
  separate per-block atlas records keyed by worldspace, block and plugin set.
- The bake reports its time and disk estimate before it starts and stops with a
  clear report if the budget is exceeded. It never silently drops quality.

### When it runs

- A one-time, resumable content-preparation bake before the first play, with
  progress. Subsequent launches skip it and load only cached data, so the ~1 s
  loading target is untouched.
- An `openfnv lod-bake` CLI makes the bake reproducible and inspectable.
- New load-order content bakes only its missing entries.

### Transitions and authored LOD

- Mesh levels use a short dithered crossfade, with the duration set by calibration.
  The far block atlas swaps only where the object is already a few pixels.
- Resolve `NiLODNode` and `BSFadeNode` at full detail for close-range parity, then
  generate the chain from the highest-detail child. Authored distant children are
  superseded beyond the authored switch, and that switch is a visual-parity check.

### Calibration

- Each baked level records its achieved geometric error and the projected size it
  would have at candidate distances.
- The calibration harness uses a representative model set to derive one shared
  threshold table, then spot-checks a sample. No per-object tuning, and every
  threshold has a measured source.

## Consequences

- The first play pays a one-time bake; later launches do not. The bake needs a
  resumable progress UI and a CLI.
- Far object draws collapse to one per block. The block swap must be calibrated so
  it is invisible at that distance.
- The pipeline depends on meshoptimizer, or on a custom QEM if that dependency is
  rejected.
- Authored lower LOD children only matter at full detail; generated levels replace
  them beyond the authored switch.
- Generated LOD is derived from the player's retail assets and cached locally; it
  is never shipped.
- The cache can be large. It is disposable, versioned and regenerated, never
  required for correctness.

## Alternatives considered

- **Two generated levels.** Cheaper to bake, but the mid-to-far step is too large
  for a smooth transition.
- **Single billboard with a baked lit image.** Fails when the player circles an
  object and breaks with weather and time of day.
- **Decimated meshes only.** Cannot reach the far triangle budget.
- **Voxel or point-cloud LOD.** More complex than the impostor for this content.
- **Per-object impostor atlases.** More flexible, but far more draws; tracked as the
  fallback if the block swap shows.
- **`FormID` or path cache key.** Unstable across load order and duplicates shared
  meshes.
- **One file per chain or one global pack.** Tiny-file overhead or full rewrites.
- **Hand-tuned per-object thresholds.** Not measurable or maintainable.

## References

- Decision ticket #445.
- [ADR 0013](0013-world-renderer-boundary.md),
  [ADR 0014](0014-terrain-lod-representation.md).
- [Rendering](../parity/rendering.md#lod), [Distant terrain LOD](../formats/lod.md).
- Research: Bevy 0.19.1 rendering capabilities; distant LOD and streaming contract.
