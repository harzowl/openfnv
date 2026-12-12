# 0013: World renderer boundary and LOD data model

## Status

Proposed. Becomes Accepted on merge.

## Context

The current slice renders each cell as its own set of Bevy entities, selects distant
terrain with a cell-ring quadtree, and uses shipped object LOD blocks. That couples
render lifetime to cell lifetime, gives no residency control, and cannot reach the
600 fps target.

Research on Bevy 0.19.1 found a retained render world, GPU frustum/range/occlusion
culling, indirect and multi-draw, and mesh slab packing, but no mesh or texture
residency, streaming, eviction or virtual texturing. Per-instance payloads are
engine-fixed, multi-draw is not bindless, meshlets are experimental, and the render
schedule is single-threaded.

The parity contract keeps world content, placement, activation, gameplay and game
feel identical. Only rendering may change.

## Decision

### Boundary

- Cell activation, reference lifetime and gameplay stay as they are. The renderer
  never keeps a full-detail simulation entity alive after its cell unloads, and
  never changes what is active or interactable.
- The render world is retained. One render-object store owns the records;
  extraction carries a compact change list, not a full-world scan.
- A cell load or unload pushes its reference batch to the store. Static full-detail
  references become instance records; their simulation entities keep identity,
  activation and collision but no separate draw entity.
- Door and save transitions keep the old worldspace resident until the new initial
  set is ready, then swap atomically and evict the old under budget. No global
  flush.

### Spatial model

- Static world: a LOD quadtree over fixed 4-cell chunks, nested 4/8/16/32, with 3D
  AABBs.
- Dynamic objects: a separate render BVH refit from transforms; not Rapier's
  broadphase.
- Both feed one instance store. Chunks are spatial, culling and residency units,
  not owners of records.
- A chunk holds a 3D bound and per-cell segments of dense instance slots. A cell
  load appends its segment; an unload removes only that segment. Each segment
  records its representation: full detail, a LOD level, or an imposter.
- Object LOD is chosen per instance by projected size and 3D distance. Terrain LOD
  is chosen per chunk with hysteresis.

### Store and GPU data

- Typed SoA arrays per render class: static opaque, static alpha-test, skinned,
  particle/effect, water and decal. A common segment list points into them.
- Dense `u32` slots; the store owns the slot array and a free list. Slots stay
  stable while a segment is resident; eviction returns them. No GPU ID indirection
  and no routine global compaction.
- Persistent per-class GPU buffers, slab-allocated, with dirty-range sub-uploads.
  Static records upload once; dynamic records update their slot; a staging ring
  feeds the copies.
- At most two active representations per instance, outgoing and incoming, with a
  blend weight. Terrain stays geometrically continuous and does not need a second
  copy.
- Shadows are a caster flag on the same record plus a second culling view. Water
  and effects have their own stores and passes, outside the static chunk layer.

### Culling and draws

- Per view: a chunk AABB pass (frustum, distance/LOD, optional two-phase occlusion)
  writes visible chunks; an instance pass tests visible segments (bounds, projected
  size, active representation) and writes indirect arguments; dynamic instances
  come from the render BVH.
- One indirect draw per `(render class, material/pipeline bucket)` per view. Static
  and dynamic ranges are contiguous in the bucket. Chunk and cell membership do not
  affect draw count.
- Occlusion is a measured switch on chunk bounds, reusing Bevy's two-phase path
  where it can be extended, with a clean fallback when the adapter lacks the
  storage-buffer floor. No portal/PVS in v1.
- Per frame: chunk cull, instance cull, indirect arguments. On change: membership,
  residency, static uploads. LOD hysteresis applies when the camera crosses a
  threshold.
- The culler is view-generic: shadow cascades share chunk visibility and re-cull
  casters with a mask; water and effects plug into the same interface.

### Residency

- A global asset budget with refcounts, not per-chunk eviction. Track GPU bytes for
  meshes, textures and instance storage separately; evict the least valuable
  unreferenced assets; reserve headroom for the second representation during a
  transition.

## Consequences

- Full-detail static geometry stops being one draw entity per reference. It becomes
  an instance record with a simulation entity for physics and activation.
- The renderer gains a residency layer, a chunk quadtree, a dynamic BVH and a
  custom culling path. These are the largest custom pieces.
- Draw count is bounded by material and pipeline buckets, not object or chunk count.
  Bucket reduction through bindless or atlasing is a later optimization that must
  preserve the rendered image.
- Cell and worldspace lifetime stay parity-identical; only the rendered
  representation changes.
- The 600 fps claim still needs the benchmark from the calibration prototype. This
  ADR fixes the architecture, not the measured result.

## Alternatives considered

- **Chunk owns records inline.** Simpler lifetime, but fragments the instance
  buffer and fails for actors, clutter, shadows and multi-representation objects.
- **Reuse Rapier's broadphase for rendering.** Couples render culling to physics
  internals and may omit render-only objects.
- **One unified BVH for static and dynamic.** Rebuilds or refits static data
  needlessly.
- **Per-chunk or per-object draws.** Too many draws for 600 fps.
- **Flush the render world on transitions.** Shows a black frame and loses the
  retained state.
- **Flatten all materials into one bindless draw.** Faster in theory, but can change
  filtering and mips and needs its own visual-parity proof.

## References

- Decision ticket #443.
- Research: Bevy 0.19.1 rendering capabilities; distant LOD and streaming contract.
- [ADR 0007](0007-render-baseline.md), [ADR 0009](0009-engine-parity-contract.md),
  [ADR 0011](0011-platform-contract.md).
- [World](../parity/world.md), [Rendering](../parity/rendering.md),
  [Distant terrain LOD](../formats/lod.md).
