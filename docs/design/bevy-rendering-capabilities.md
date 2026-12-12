# Bevy 0.19.1 rendering capabilities for a 600 fps world renderer

Scope: what stock **Bevy 0.19.1** on **wgpu 29.0.4** gives us out of the box for a
high-throughput, large-world 3D renderer, what it gives us only partially, and what we
would have to build ourselves. This is a capability map, not a design for OpenFNV.

Legend:

- `[available]` — shipped, supported, documented; usable as-is.
- `[partial]` — present but constrained (feature-gated, platform-limited, experimental,
  or missing a piece we need).
- `[missing]` — no engine support; must be written.
- `[custom]` — we can build it on top of existing hooks, but the engine will not do it for us.

Sources are primary: the vendored 0.19.1 crate sources in the local Cargo registry cache,
the matching GitHub `v0.19.1` tree, wgpu 29 docs/source, and official Bevy examples/release notes.
Version baseline confirmed in `Cargo.lock`: `bevy 0.19.1`, `bevy_render 0.19.1`, `wgpu 29.0.4`
(see `Cargo.lock` in this repo).

Citation shorthand used below:

- `sync_world.rs` = `crates/bevy_render/src/sync_world.rs` in
  <https://github.com/bevyengine/bevy/blob/v0.19.1/crates/bevy_render/src/sync_world.rs>
- `gpu_preprocessing.rs` = `crates/bevy_render/src/batching/gpu_preprocessing.rs`
- `batching/mod.rs` = `crates/bevy_render/src/batching/mod.rs`
- `render_phase/mod.rs` = `crates/bevy_render/src/render_phase/mod.rs`
- `pipeline_specializer.rs` = `crates/bevy_render/src/render_resource/pipeline_specializer.rs`
- `render_asset.rs` = `crates/bevy_render/src/render_asset.rs`
- `allocator.rs` = `crates/bevy_render/src/mesh/allocator.rs`
- `gpu_array_buffer.rs` = `crates/bevy_render/src/render_resource/gpu_array_buffer.rs`
- `visibility/mod.rs` = `crates/bevy_camera/src/visibility/mod.rs`
- `visibility/range.rs` = `crates/bevy_camera/src/visibility/range.rs`
- `pbr/mesh.rs` = `crates/bevy_pbr/src/render/mesh.rs`
- `mesh_preprocess.wgsl` = `crates/bevy_pbr/src/render/mesh_preprocess.wgsl`
- `build_indirect_params.wgsl` = `crates/bevy_pbr/src/render/build_indirect_params.wgsl`
- `meshlet/mod.rs` = `crates/bevy_pbr/src/meshlet/mod.rs`
- All GitHub paths are under `https://github.com/bevyengine/bevy/blob/v0.19.1/`.
- `release-notes` = <https://bevy.org/news/bevy-0-19/>

---

## 1. Render architecture: retained render world and `RenderEntity`

**`[available]` Retained render world with a 1:1 entity mapping.**
Bevy's renderer runs in a separate ECS `World`. `SyncWorldPlugin` runs first each frame and
maintains an entity-to-entity map, spawning/despawning render-world entities to match main-world
entities tagged `SyncToRenderWorld`. The link is stored in the `RenderEntity` (main → render) and
`MainEntity` (render → main) components. This means render-world entities **persist across frames**
(the render world is retained, not rebuilt from scratch), and stable per-entity GPU state can live on
them. The sync step deliberately copies *no* component data; extraction does that.

Source: `sync_world.rs` module docs (`SyncWorldPlugin`, `RenderEntity`, `MainEntity`,
`SyncToRenderWorld`). GitHub: `crates/bevy_render/src/sync_world.rs`.

**`[available]` Extraction as a separate, per-frame data copy.**
`ExtractSchedule` copies the components the renderer cares about from main world to render world for
synced entities. `ExtractComponent`/`ExtractComponentPlugin` and `SyncComponentPlugin` are the
supported patterns; they auto-require `SyncToRenderWorld`.

Source: `crates/bevy_render/src/extract_component.rs`,
`crates/bevy_render/src/extract_instances.rs` (`ExtractInstance`, `ExtractedInstances`,
`ExtractInstancesPlugin`). Official example: `examples/shader_advanced/custom_shader_instancing.rs`.

**`[available]` Retained views via `RetainedViewEntity`.**
Views are identified across frames by `RetainedViewEntity { main_entity, auxiliary_entity, subview_index }`
because a single main-world camera can extract to many render views (shadow cascades, cubemap faces).
Per-view caches (binned phases, specialization state) are keyed on this stable id, and stale views are
swept when the main entity disappears.

Source: `crates/bevy_render/src/view/mod.rs` (`RetainedViewEntity` docs) and
`crates/bevy_render/src/camera.rs` (retained-view sweeping).

**What this buys us:** stable render entities are the natural home for persistent GPU-side state
(culling metadata, residency handles, per-instance slots) without re-uploading everything each frame.

---

## 2. Visibility and culling

### 2.1 CPU frustum culling

**`[available]` Built-in per-entity frustum culling.**
`VisibilityPlugin` computes `ViewVisibility` for entities against each view's frustum using the
entity's `Aabb` (and `Sphere` for some cases), producing `VisibleEntities`. Extraction narrows this
to the render world's `RenderVisibleEntities` (one `RenderVisibleEntitiesClass` per visibility class;
one per subview for cascades/faces). This is the classic CPU path and is always on unless opted out.

Source: `crates/bevy_camera/src/visibility/mod.rs` (`ViewVisibility`, `VisibleEntities`,
`check_visibility`); `crates/bevy_render/src/view/visibility/mod.rs` (`RenderVisibleEntities`);
`crates/bevy_render/src/camera.rs`.

**`[available]` Opt-outs.** `NoFrustumCulling` skips frustum tests for an entity; `NoCpuCulling` skips
CPU culling entirely so the entity is always extracted and left for the GPU path to cull.
Source: `crates/bevy_camera/src/visibility/mod.rs`.

**`[partial]` CPU culling is O(visible entities) per frame and allocates.** It is fine for thousands of
entities but not the design point for hundreds of thousands. Bevy's own large-scene work moves this to
the GPU (below). Treat CPU culling as a correctness baseline, not the 600 fps path at scale.

### 2.2 Visibility ranges / distance LOD

**`[available]` `VisibilityRange` component, CPU and GPU variants.**
`VisibilityRange { start_margin, end_margin, use_aabb }` hides an entity outside a distance band, which is
the standard way to implement manual LOD chains and distance culling. Range data is extracted into a
`RenderVisibilityRanges` table and uploaded to the GPU, so it participates in GPU culling too.
There is a hard cap of **32 views** that can have range culling applied at once, and `use_aabb` selects
AABB-vs-center distance.

Source: `crates/bevy_camera/src/visibility/range.rs` (`VisibilityRange`, `VisibleEntityRanges`,
`RenderVisibilityRanges`, `extract_visibility_ranges`); GPU side in `mesh_preprocess.wgsl`.

**`[missing]` Automatic LOD selection / mesh switching.** There is no built-in LOD group that swaps mesh
assets by screen-space error. `VisibilityRange` only *hides*; selecting which LOD mesh to show is
**our** job (spawn multiple entities each with a range, or swap meshes ourselves). No automatic
HLOD/impostor system.

### 2.3 GPU culling

**`[available]` GPU frustum + visibility-range culling is the default on capable hardware.**
`GpuPreprocessingSupport` probes the adapter and picks a `GpuPreprocessingMode`:

- `Culling` — full GPU culling + indirect parameters (default when supported).
- `PreprocessingOnly` — GPU transforms, CPU culling (e.g. when indirect execution is unavailable).
- `None` — no compute (e.g. WebGL2), all CPU.

`Culling` requires `INDIRECT_FIRST_INSTANCE | IMMEDIATES` at the feature level, plus
`max_storage_textures_per_shader_stage >= 12` and `max_storage_buffers_per_shader_stage >= 10` for the
occlusion-culling path, and `DownlevelFlags::COMPUTE_SHADERS`. DX12 is explicitly excluded from GPU
culling because of a wgpu limitation (falls back to preprocessing-only).

Source: `gpu_preprocessing.rs` (`GpuPreprocessingSupport`, feature/limit probing);
`crates/bevy_render/src/settings.rs` (`WgpuSettingsPriority`).

**`[available]` Two-phase GPU occlusion culling (opt-in).**
Add the `OcclusionCulling` component to a camera to enable a depth-pyramid, two-phase (early/late)
occlusion test on the GPU. It requires a depth prepass and is incompatible with deferred shading.

Source: `examples/3d/occlusion_culling.rs`; `gpu_preprocessing.rs`; `mesh_preprocess.wgsl`
(early occlusion pass, depth downsampling).

**`[custom]` Culling granularity is per mesh-instance AABB.** Built-in GPU culling tests each
mesh instance's bounding volume. There is no built-in cluster/meshlet-level culling for regular meshes
(that only exists in the experimental meshlet path, §4) and no portal/PVS/occluder-mesh system.

### 2.4 Per-draw dispatch limits

**`[partial]` Indirect dispatch exists but is not general-purpose.**
wgpu 29 exposes `ComputePass::dispatch_workgroups_indirect` (one indirect dispatch per call; no
multi-dispatch). Indirect execution requires `DownlevelFlags::INDIRECT_EXECUTION`.
Bevy's meshlet renderer uses indirect dispatch internally for its cull passes.

Source: `wgpu-29.0.4/src/api/compute_pass.rs`;
`wgpu-types-29.0.4/src/limits.rs` (`INDIRECT_EXECUTION`); `meshlet/visibility_buffer_raster_node.rs`.

---

## 3. Batching, indirect draw, and multi-draw

**`[available]` Automatic batching via `GetBatchData` / `GetFullBatchData`.**
Bevy groups phase items into batch sets by pipeline id, draw function, dynamic offset, and
user-supplied compare data. `GetBatchData` is the CPU-only/simple form; `GetFullBatchData` adds GPU
preprocessing and binning support. `NoAutomaticBatching` opts an entity out.

Source: `batching/mod.rs` (`GetBatchData`, `GetFullBatchData`, `NoAutomaticBatching`,
`BatchSetMeta`); `pbr/mesh.rs` (`GetFullBatchData` impl for meshes).

**`[available]` Binned render phases with three tiers.**
`BinnedRenderPhase` keeps `multidrawable_meshes` (meshes that can be multi-drawn together),
`batchable_meshes` (batched but not multi-drawn), `unbatchable_meshes`, and `non_mesh_items`. This is
the structure a custom pipeline plugs into.

Source: `render_phase/mod.rs` (`BinnedRenderPhase`, `BinnedRenderPhaseType`).

**`[available / partial]` Multi-draw and indirect draw, with graceful fallback.**
Bevy records `multi_draw_indexed_indirect_count` / `multi_draw_indirect_count` when the device has
`Features::MULTI_DRAW_INDIRECT_COUNT`; otherwise it falls back to `multi_draw_indexed_indirect` /
`multi_draw_indirect` (fixed count). If indirect execution is unavailable, it walks draws on the CPU.
Indirect parameter buffers are allocated per phase type (`Opaque3d`, `AlphaMask3d`, `Transparent3d`, …).

Source: `pbr/mesh.rs` (indirect draw recording); `gpu_preprocessing.rs` (`IndirectParameters*`,
`IndirectBatchSet`); `build_indirect_params.wgsl`;
`wgpu-types-29.0.4/src/features.rs` (`MULTI_DRAW_INDIRECT_COUNT`).

**`[partial] Multi-draw is not bindless.**
Each multi-draw call still needs a compatible set of bind groups (mesh uniform range, material bind
group). Bevy's own material path has partial bindless support (see §7), but **multi-draw + arbitrary
per-draw material/bind-group changes is not something the stock batching does for us**. Multi-draw works
best when draws share pipeline + bindings and differ only by the meshes/instances in the batch set.

Source: `render_phase/mod.rs` (batch-set semantics); `release-notes` ("Partial Bindless").

---

## 4. Meshlets (virtualized geometry)

**`[partial] Real, but explicitly experimental and platform-restricted.**
`MeshletPlugin` lives under `bevy::pbr::experimental::meshlet`. It implements GPU-driven meshlet
rendering: a BVH of meshlet clusters, two-phase GPU cluster culling, and visibility-buffer
rasterization with hardware or software raster.

Documented constraints (from `meshlet/mod.rs`):

- Works **only on Vulkan and Metal** backends.
- Requires `TEXTURE_INT64_ATOMIC | TEXTURE_ATOMIC | SHADER_INT64 | SUBGROUP | DEPTH_CLIP_CONTROL | IMMEDIATES`.
- Incompatible with MSAA — every camera rendering meshlets must use `Msaa::Off`.
- Mixing forward+prepass and deferred is unsupported; `DefaultOpaqueRendererMethod` must pick one, and
  materials must not override `opaque_render_method`.
- Opaque materials only; material feature set is restricted (see `MeshletMesh` docs — no arbitrary
  material extensions, no normal maps derived from high-poly detail).
- `cluster_buffer_slots` must be `<= 2^25` (4 bytes VRAM per slot).
- Little-endian only; preprocessing meshes is offline and slow.
- The example is labeled "(experimental)".

Source: `meshlet/mod.rs`; `examples/3d/meshlet.rs`; `meshlet/visibility_buffer_raster_node.rs`.

**`[missing] Production-ready meshlet LOD/streaming.** There is no runtime meshlet LOD selection,
no streaming of meshlet data, and no editor pipeline. Preprocessing is a separate offline step
(`MeshletMesh` conversion), not an asset-import default.

**Verdict for OpenFNV:** meshlets are a strong fit for dense static world geometry *if* we accept
Vulkan-only, no MSAA, opaque-only, and a custom preprocessing step. For a 600 fps target they are the
most promising built-in path, but the "experimental" label means we would own the risk.

---

## 5. Instancing and per-instance data

**`[available]` Automatic instancing for identical mesh + material.**
Bevy batches instances that share pipeline, mesh, and material into one draw. Per-instance transforms
and flags travel in a GPU array (`MeshUniform` / `MeshInputUniform`) built either on CPU or on the GPU
(`GpuArrayBuffer` chooses storage buffer, or a uniform-buffer fallback when storage buffers are absent).
`PbrPlugin::use_gpu_instance_buffer_builder` (default `true`) controls the GPU builder and is
auto-disabled without compute support.

Source: `pbr/mesh.rs` (`MeshUniform`, `MeshInputUniform`, `MeshCullingData`);
`gpu_array_buffer.rs` (`GpuArrayBuffer::{Storage,Uniform}`);
`crates/bevy_pbr/src/lib.rs` (`use_gpu_instance_buffer_builder`).

**`[partial] Per-instance data is a fixed engine-defined payload.**
`MeshUniform` carries transform, inverse-transpose, flags, lightmap/visibility indices. It is **not** a
general "attach an arbitrary per-instance vertex buffer" system. The one built-in extra channel is
`MeshTag(pub u32)` (per-entity tag exposed to materials). For arbitrary per-instance attributes we must
either:

- write a custom pipeline that binds our own instance buffer (`VertexStepMode::Instance`), as in
  `examples/shader_advanced/custom_shader_instancing.rs`; or
- pack extra data into a storage buffer we manage and index from the shader.

Source: `pbr/mesh.rs`; `crates/bevy_mesh/src/components.rs` (`MeshTag`);
`examples/shader/automatic_instancing.rs`; `examples/shader_advanced/custom_shader_instancing.rs`.

**`[custom]` Per-instance GPU-driven instance generation.** If we want the GPU to decide instance
counts and write instance records (the "GPU-driven instancing" pattern), we build the compute pass and
the instance buffer ourselves and feed it to a custom draw. Bevy gives us the hooks (compute nodes,
`RenderCommand`, custom phase items) but not the system.

---

## 6. Pipeline specialization and compilation

**`[available]` Specialization traits and caches.**
`SpecializedRenderPipeline`, `SpecializedMeshPipeline`, `SpecializedComputePipeline` define how a
"key" maps to a concrete pipeline descriptor. `SpecializedRenderPipelines` / `SpecializedMeshPipelines`
caches deduplicate and queue creation. This is the supported way to build variants (MSAA, prepass,
skin/morph, lightmap, etc.).

Source: `crates/bevy_render/src/render_resource/pipeline_specializer.rs`;
`pbr/mesh.rs` (`MeshPipelineKey`, `specialize`); `examples/shader_advanced/specialized_mesh_pipeline.rs`.

**`[partial] Asynchronous pipeline compilation is platform/feature-gated.**
`RenderPlugin::synchronous_pipeline_compilation` disables async compilation. Async compilation only
happens when `multi_threaded` is enabled **and** the platform is not macOS/wasm
(`create_pipeline_task` cfg gate). Async pipeline creation is deferred to `RenderSystems::Render`.

Source: `crates/bevy_render/src/render_resource/pipeline_cache.rs`;
`crates/bevy_render/src/lib.rs` (`synchronous_pipeline_compilation`);
`crates/bevy_render/Cargo.toml` (`multi_threaded`).

**`[partial] Pipeline compilation hitches remain a real risk.** Even async, first-use of a new key
causes a pipeline compile; for a 600 fps budget (1.67 ms) a single blocking compile blows the frame.
Mitigation is on us: pre-warm the specialization cache (spawn/draw everything once off-screen), keep the
key space small, and avoid runtime key churn.

---

## 7. Mesh and texture residency / streaming

**`[available]` Slab-based mesh allocation with packing.**
`MeshAllocator` packs mesh vertex/index/morph data into shared slabs. It supports growing slabs,
freeing, and (where the adapter allows) packing multiple vertex layouts into one slab. This is what makes
multi-draw of heterogeneous meshes possible without one buffer per mesh.

Source: `allocator.rs` (`MeshAllocator`, `MeshSlabId`, `SlabAllocatorSettings`,
`allocate_and_free_meshes`).

**`[available]` Upload throttling.**
`RenderAssetBytesPerFrame::new(max_bytes)` caps CPU→GPU asset transfer per frame (soft limit; whole
assets only). Useful to avoid hitches when a batch of meshes/textures becomes visible.

Source: `render_asset.rs` (`RenderAsset`, `RenderAssetPlugin`, `RenderAssets`,
`RenderAssetBytesPerFrame`).

**`[available]` `RenderAssetUsages` controls which worlds keep the asset.**
`MAIN_WORLD | RENDER_WORLD` flags let us drop CPU copies of meshes/textures after upload, which matters
for a large world's memory budget.

Source: `crates/bevy_asset/src/render_asset.rs` (`RenderAssetUsages`).

**`[missing] Residency manager / streaming / eviction.** There is no built-in virtual texturing, texture
streaming, mesh streaming, or LRU eviction. Assets are prepared when loaded/available and stay resident
until unloaded. There is no automatic "keep N MB resident around the camera" policy, no mip-streaming,
no sparse/tiled resources.

**`[custom]` We must build:**
- a residency budget and LRU (or priority) eviction over `Assets<Mesh>`/`Assets<Image>`;
- distance/priority-driven load + unload tied to `VisibilityRange` and camera movement;
- optional virtual texture / sparse residency on top of wgpu if needed (wgpu itself has no sparse
  resource API exposed at the safe level).

Source: absence of any streaming/eviction types in `render_asset.rs`, `allocator.rs`,
`crates/bevy_image/src/gpu_image.rs`; wgpu 29 safe API has no residency control.

---

## 8. Threading model

**`[available]` Pipelined rendering (main/render overlap).**
`PipelinedRenderingPlugin` runs the render app on its own thread overlapping the next main-world
update. This is on by default where supported and is independent of `multi_threaded`.

Source: `crates/bevy_render/src/pipelined_rendering.rs` (`RenderAppChannels`, `RenderExtractApp`).

**`[partial] "Multi-threaded rendering" means different things:**
- `multi_threaded` feature → enables the multi-threaded task pools and **async pipeline compilation**
  (see §6). It does **not** parallelize command recording.
- The render schedule runs with a `SingleThreadedExecutor`; command encoding for the main render graph
  is effectively single-threaded.
- Parallel command encoding / multiple command buffers is not a built-in feature for the main pass.

Source: `crates/bevy_render/src/lib.rs` (`.set_executor(SingleThreadedExecutor)`);
`crates/bevy_render/Cargo.toml` (`multi_threaded`);
`crates/bevy_internal/Cargo.toml` (feature propagation).

**`[custom]` Parallel/async compute for culling and instance building.** Bevy already does GPU culling
in compute; if we need more, we add our own compute nodes. CPU-side parallelism across views/command
buffers we would have to architect ourselves.

---

## 9. Hard limits (wgpu 29)

Default WebGPU limits (what Bevy requests when not running `WgpuSettingsPriority::Functionality`;
Bevy's default priority is `Functionality`, which takes `adapter.limits()`, so real discrete GPUs expose
much more). Numbers below are the portable floor.

| Limit | WebGPU default | Notes |
|---|---:|---|
| `max_bind_groups` | 4 | Bevy's mesh pipeline already uses groups 0–3 (`MATERIAL_BIND_GROUP_INDEX = 3`). |
| `max_bindings_per_bind_group` | 1000 | Per group. |
| `max_storage_buffers_per_shader_stage` | 8 | GPU culling requires ≥10 storage buffers **and** ≥12 storage textures per stage. |
| `max_storage_buffer_binding_size` | 128 MiB | Caps a single bound storage buffer. |
| `max_uniform_buffer_binding_size` | 64 KiB | Why per-object data uses arrays/dynamic offsets. |
| `max_binding_array_elements_per_shader_stage` | 0 | Bindless arrays are opt-in; native devices expose large values. |
| `max_compute_workgroups_per_dimension` | 65535 | Meshlet code remaps 1D→2D dispatch above this. |
| `max_immediate_size` | 0 | `IMMEDIATES` is a native feature. |

Source: `wgpu-types-29.0.4/src/limits.rs` (`Limits::defaults`, `downlevel_webgl2_defaults`);
`crates/bevy_render/src/renderer/mod.rs` (limits selection);
`crates/bevy_pbr/src/material.rs` (`MATERIAL_BIND_GROUP_INDEX = 3`);
`meshlet/resource_manager.rs` (dispatch remap).

Implications for a 600 fps world renderer:

- **Bind groups are the scarce resource.** 4 groups is the floor; group 3 is already the material group.
  Bindless (binding arrays) is how Bevy gets past per-material bind groups, but it is
  **`[partial]`**: `release-notes` "Partial Bindless" and `bevy_material` expose `bindless` as a flag with
  platform-dependent support. Check `max_binding_array_elements_per_shader_stage` at startup and have a
  fallback path.
- **Storage-buffer count is the culling budget.** The ≥10 storage-buffer / ≥12 storage-texture
  requirement for GPU occlusion culling means integrated/low-end parts silently lose the fast path.
- **Indirect argument buffers are per phase type**, so the number of indirect buffers we can have is
  bounded by our phase/pipeorganization, not by a single global limit.
- **Per-draw dispatch:** wgpu 29 has no multi-dispatch; each `dispatch_workgroups_indirect` is one
  call. Design culling as few large dispatches, not many small ones.

---

## 10. Capability summary

| Capability | Status | Notes |
|---|---|---|
| Retained render world + `RenderEntity` | `[available]` | Stable render entities; state can persist per frame. |
| Component extraction | `[available]` | `ExtractComponent`, `ExtractInstances`. |
| CPU frustum culling | `[available]` | Correct baseline; not the scale path. |
| `NoFrustumCulling` / `NoCpuCulling` | `[available]` | Opt-outs for GPU-driven entities. |
| `VisibilityRange` distance culling / LOD hiding | `[available]` | 32-view cap; hides only. |
| Automatic LOD selection / swap | `[missing]` | We implement LOD groups. |
| GPU frustum + range culling | `[available]` | Default `GpuPreprocessingMode::Culling`. |
| GPU two-phase occlusion culling | `[available]` | Opt-in; needs depth prepass; no deferred. |
| Cluster/sub-mesh culling for regular meshes | `[custom]` | Only meshlets have it built in. |
| Portal/PVS/occluder meshes | `[missing]` | Not provided. |
| Automatic batching (`GetFullBatchData`) | `[available]` | Pipeline + bindings must match. |
| Indirect draw / multi-draw | `[available / partial]` | Multi-draw needs `MULTI_DRAW_INDIRECT_COUNT`; not bindless. |
| Meshlets | `[partial]` | Experimental; Vulkan/Metal; no MSAA; opaque; offline prep. |
| Automatic instancing | `[available]` | Shared mesh + material only. |
| Arbitrary per-instance data | `[custom]` | Custom vertex buffer or storage buffer. |
| `MeshTag` per-instance channel | `[available]` | `u32` only. |
| Pipeline specialization + caches | `[available]` | Pre-warm to avoid hitches. |
| Async pipeline compile | `[partial]` | Needs `multi_threaded`; not macOS/wasm. |
| Mesh slab allocation + packing | `[available]` | Backbone of multi-draw. |
| Upload throttling | `[available]` | `RenderAssetBytesPerFrame`. |
| Asset residency / streaming / eviction | `[missing]` | We build it. |
| Virtual texturing / sparse resources | `[missing]` | Not in wgpu 29 safe API. |
| Pipelined rendering | `[available]` | Main/render overlap. |
| Parallel command recording | `[missing]` | Render schedule is single-threaded. |
| Bindless (binding arrays) | `[partial]` | Platform-dependent; "Partial Bindless". |
| Multi-dispatch | `[missing]` | One indirect dispatch per call. |

---

## 11. What this means for OpenFNV

**The good news.** Bevy 0.19.1 already contains the hard, generic parts of a modern world renderer:
a retained render world with stable entities, GPU-driven frustum/range/occlusion culling, indirect and
multi-draw batching, slab-packed meshes, and pipeline specialization. A 600 fps target is plausible for
static world geometry *without* forking the engine — we extend via custom render-graph nodes, custom
phase items, and custom draw commands, all of which are first-class extension points (see
`examples/shader_advanced/custom_phase_item.rs`, `custom_render_phase.rs`, `custom_shader_instancing.rs`).

**The biggest gaps**, in priority order:

1. **Residency and streaming are entirely missing.** There is no LRU, no budget, no eviction, no mip
   streaming, no virtual texturing. For a large world this is the single largest piece of custom
   engineering. We need a residency manager over `Assets<Mesh>`/`Assets<Image>` plus a
   distance/priority load-unload policy, and possibly a custom virtual-texture system.
2. **Per-instance data is not extensible out of the box.** Instancing is convenient but the payload is
   engine-fixed (`MeshUniform` + optional `MeshTag`). Anything richer (custom flags, material indices per
   instance, GPU-written instance records) means a custom pipeline and our own instance/storage buffers.
3. **Multi-draw is not bindless.** Draws can be merged only when pipeline and bindings agree. To reach
   600 fps with heterogeneous materials we must either lean hard on Bevy's partial bindless path (and
   its platform caveats) or build a bindless-style material table ourselves.
4. **Meshlets are the right idea but not production-ready.** Experimental, Vulkan/Metal-only, no MSAA,
   opaque-only, offline preprocessing, and no runtime LOD/streaming. High upside for dense static worlds,
   high risk to own.
5. **GPU culling has a hard hardware floor.** The occlusion path wants ≥10 storage buffers and ≥12
   storage textures per stage; low-end/integrated and DX12 fall off the fast path silently. We need to
   detect `GpuPreprocessingSupport` at startup and design fallbacks, not assume the fast path.
6. **Pipeline compilation and command recording are hitch and throughput risks.** Async compile is
   gated; the render schedule is single-threaded. We must pre-warm specialization keys and keep the key
   space small, and we cannot rely on parallel command recording.
7. **No LOD selection, portal/PVS, or occluder meshes.** `VisibilityRange` hides; it does not choose.
   Scene-level LOD, PVS, and occluder geometry are ours to build.

**Architecture recommendation implied by the above:** stay on stock Bevy; put persistent per-entity GPU
state on retained render entities; drive culling through the existing GPU preprocessing path and extend
it with our own compute passes; implement a residency layer above `RenderAssets`; and treat meshlets as
an optional, feature-flagged path behind a capability check rather than the baseline.
