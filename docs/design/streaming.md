# Cell streaming

Cell changes must not stall the frame. The static scene and the static physics
world are prepared on named worker threads and applied under small main-thread
budgets. The spans in [diagnostics](diagnostics.md) expose both sides.

## Shared caches and models

`AssetSource` opens every archive once and keeps its file handles open under a
lock. Reads return shared `Arc<[u8]>` buffers from a bounded cache, so repeated
cells do not reopen or re-decompress the same asset. Concurrent reads for one key
share a single in-flight load, and non-`NotFound` archive errors are counted
separately from misses. `AssetSource::cache_metrics` reports the configured
bounds, residency, coalescing, misses and read errors.

Model parsing and static collision extraction live in `openfnv-models`, below
the Bevy renderer. A shared bounded `ModelCache` parses each NIF once into its
render scene and local collision shapes; scene and collision workers receive the
same `Arc<ModelCache>`. Concurrent requests for one model path share a single
parse. `openfnv-render` re-exports the shared placement and collider types
instead of owning a second parser or cache. The cache's limit, residency and
coalescing are exposed through `ModelCacheMetrics` rather than public constants.

## Scene worker

`SceneService` owns one worker and a bounded cache of prepared chunks. Each
cell chunk is keyed by its cell FormID and a digest of its terrain layers and
shared west/south boundary owner data, while persistent-reference chunks are
keyed by reference FormID. A terrain neighbour entering or changing in the
window changes the affected cells' digest and rebuilds those chunks. A window is a
deterministic center-out list of cell chunks (nearest grid distance first, ties
in world order) followed by persistent references that fall outside the loaded
cell lists, also ordered from the centre outward. The worker snapshots the
world-derived window under a short read lock, then decodes NIF/DDS assets and
prepares materials without holding the shared world lock. Because the list is
center-out, both worker preparation and main-thread spawning reach the cell
under the player first after fast traversal.

The main thread keeps unchanged chunks visible and spawns only entering chunks.
Terrain quadrants spawn `TerrainMaterial` entities with their layer textures;
static meshes keep `WorldMaterial`. Unchanged chunks keep their existing
entities and assets, so moving a cell or changing the exterior radius does not
rebuild or duplicate the rest of the window. Entering chunks become visible as
they finish in center-out order and fade their building/object materials in over
0.35 seconds while the object LOD underlay stays visible; the cell is only
treated as full-detail once its chunk fade reaches full alpha, so the LOD
segment hides on the same frame. Leaving chunks stay on screen until every
entering chunk has spawned, then fade out over 0.5 seconds over the object LOD
underlay before they are hidden and released under the retire budget. Terrain
meshes keep their existing immediate visibility; the handover fade applies to
building and object materials. Retire queues are bounded; excess hidden chunks
are released immediately rather than growing without bound.

Each placed model mesh carries its model-local bound radius and placement origin.
The per-frame fade system applies the `BSFadeNode` distances from `lod`: a newly
spawned node snaps directly to visible or hidden on its first update, matching
the retail fade-node snap, while later distance changes fade small bounds with
hysteresis or larger bounds over the configured fade times, toggling entity
visibility at zero alpha. Visible faded children stay `Visibility::Inherited`
rather than `Visibility::Visible`, so hiding or retiring their chunk root hides
every static in the chunk instead of leaving old geometry drawn over its
replacement. Terrain meshes
do not carry a model fade; they follow the loaded cell window and terrain LOD
stream. Region-imposter meshes skip the distance fade and stay hidden unless
their reference is in the current cell's active region imposter set; an
imposter visibility system fades them in and out over the same short handover
times alongside the chunk fade system.

## Terrain LOD stream

The terrain LOD worker selects the retail quadtree for the active exterior worldspace from its `.DLODSettings` file and the player position, then prepares only the selected retail LOD NIFs, morph heights and diffuse, normal and noise textures. Selected nodes are keyed by worldspace, level and cell coordinates in a second bounded cache of prepared chunks; its configured limit is reported by the cache metrics. The main thread compares a cheap view key, recomputes the selection only when position, window, settings or worldspace inputs change, and submits work only when the selected nodes or blocks change. `DlodSettings` parsing bounds levels and quadtree traversal caps selected-node and recursion work.

The main thread keeps the current LOD window visible until every entering node of the next window has spawned under the frame budget, then switches the visible set together. Quarters replacing a previously visible parent start a one-second fade from their corner of the parent's diffuse and normal maps to their own textures; parent texture images stay resident until that fade finishes. Already loaded coarsest-level chunks remain hidden while split. Unchanged nodes keep their entities and assets, and leaving nodes hide and retire incrementally. Interiors and worldspaces without a `.DLODSettings` file request an empty view so the previous LOD chunks retire.

`Fallout - Misc.bsa` joins the base archives searched by absolute archive paths, while model and texture lookups keep their existing archive order.

## Distant object block stream

The same terrain LOD worker selects the distant-object blocks around the player: every level-4 node of the worldspace quadtree within `lod.block_load_distance`, using its ordinary model inside `lod.block_load_distance_low` and its `.high` model beyond it to match retail visibility and cost. `lod.use_distant_object_blocks` and `lod.display_lod_buildings` gate the stream, and `lod.display_lod_land` gates terrain LOD node selection. Selection is nearest-first so nearby surroundings prepare and spawn before horizon blocks. Prepared blocks are cached by worldspace, node and model level in a bounded cache and streamed independently of terrain leaves. Every drawable shape keeps its own prepared material and atlas, and each `BSSegmentedTriShape` segment becomes its own mesh entity using that shape's material; unsegmented shapes stay one unmasked entity. The main thread hides segments only for cells whose full-detail scene chunk is fully opaque, rather than as soon as the cell enters the loaded window or starts fading in, and updates that visibility after the scene stream applies its chunks so LOD stays beneath full detail without holes or overlap. All shape materials in a block share the block fade, fading in over 0.35 seconds when a block appears and out over 0.5 seconds before its assets are released, including ordinary/`.high` swaps and range exits; the visible set still swaps only after the new target finishes spawning. Missing blocks and blocks without a high model are cached as empty and skipped.

## Scene budgets

The main thread applies at most eight meshes per frame and releases four assets
per frame. The first scene uses 64 meshes per frame so startup is not blank. A
scene root hides the whole window at once; the children are despawned under the
retire budget. The constants are deliberately small because the Bevy command
flush scales with queued spawns, not with the time spent queueing them. Raise
them only with a trace that shows the flush is not stalling.

## Collision worker

`CollisionService` shares the same model cache and owns a bounded per-cell
`CollisionCache`. It snapshots terrain heights and static model placements under
a short world read lock, then extracts world-space colliders only for cells or
persistent references not already cached outside the lock, and builds a complete
`PhysicsWorld` from cached shapes, terrain, and enabled persistent references
such as load doors. Rejected Rapier terrain and static shapes are counted and
logged. On completion the session swaps the world in one frame and
re-adds the character at its current centre. The old world stays in use until
the new one is ready. A load-door teleport holds the character at the
destination until the swap, so it cannot fall through an unloaded interior
floor.

Static collision geometry no longer depends on the Bevy renderer: render and
collision both consume `openfnv-models`' shared parsed models and transform
helpers.

## Jobs, cancellation and backpressure

Scene, collision, terrain LOD and save workers construct through `bon` builders.
Required inputs such as thread names, worker closures and shared handles are
enforced at compile time; optional job tuning comes from `JobPolicy::default()`.
`SceneService`, `CollisionService` and `TerrainLodService` accept a deliberate
`JobPolicy` override through their builders, and `SaveCatalog` owns its
`SaveCatalogPolicy::default()`. Raw tuning constructors stay private or
crate-private.

Scene and collision workers use the shared `KeyedService` on top of
`openfnv-core`'s bounded `JobService`. Each service has one named worker thread,
a single-slot latest-request-wins mailbox and a bounded response queue. A newer
cell/radius request cancels the running job through a cooperative
`CancelToken`, overwrites any queued request, and increments the generation.
Workers check cancellation between chunks, cells, references and mesh
preparations instead of completing stale windows.

Failures use the typed `WindowError` and follow the service policy's retry
limit while the generation is still current. The service reports `JobPhase`,
generation, retry count and the latest error through `status()`. Direct
`submit` returns the assigned generation and `submit_if_changed` returns it only
when accepted; request payloads are shared rather than cloned for retries, and
dropping a service cancels queued and running work and joins its worker thread.
Deferred cell windows use the same bounded worker pattern on a named
`openfnv-deferred-cells` thread; the frame thread only queues requests, polls
completed results and compares a payload revision to invalidate scene or
collision windows. Exterior windows also materialise the west, south and
south-west neighbours of every cell in the window, so terrain boundary owners
needed by the rendered cells are available before scene chunks are keyed;
crossing a cell boundary does not change a visible chunk's boundary digest and
rebuild nearby objects. Deferred payload decoding checks cancellation between
records so a superseded cell window stops promptly instead of delaying the
latest request. Scene and collision requests wait while the active deferred
window is still loading, so cell transitions and load doors never swap in an
empty window. Script preloading is limited to start-game-enabled quest scripts,
while startup also materialises the far-side cells of load doors that entry
spawn may follow so the spawn pose matches the eager world.

## Request rules

- A request channel holds one pending request. If the worker is busy and the
  channel is full, the request is dropped and retried next frame.
- A response is applied only when its generation matches the latest accepted
  request and its cell matches the player's current cell.
- The worker logs a batch result once per request: chunk, mesh, texture or body
  count, plus the number of chunks in the window.
- Hot per-frame work is a trace span, never an info or debug log.
- Cache bounds are private to their owning cache and reported through metrics:
  `max_entries` alongside current residency, hits, misses and evictions. Fixed
  values stay private or behind owner methods rather than free public constants;
  type-owned associated constants are limited to immutable identities.

## Cache and residency metrics

`AssetCacheMetrics` (`AssetSource::cache_metrics`), `ModelCacheMetrics`
(`ModelCache::metrics`), `CollisionCacheMetrics` (`CollisionCache::metrics`)
and the shared `ChunkCacheMetrics` expose entries, configured bounds, hits,
misses and evictions. Scene and collision builds emit one `cache residency`
trace event with `chunk_entries`, `chunk_max_entries`, `chunk_hits`,
`chunk_misses`, `chunk_evictions`, `asset_entries`, `asset_bytes`,
`asset_max_entries`, `asset_max_bytes`, `asset_hits`, `asset_misses`,
`asset_evictions`, `asset_coalesced`, `asset_missing`, `asset_read_errors`,
`model_entries`, `model_max_entries`, `model_hits`, `model_misses`,
`model_evictions` and `model_coalesced`. The trace layer also keeps later
`span.record` field updates, and `tools/trace_report.py` prints recorded span
fields and the latest instant metric events.

`decode_cell_payload` and `apply_cell_payload` record record, reference and
landscape work so a trace shows lazy loader decoding and applied payload counts;
`loaded_cell_count` and `pending_cell_records` report resident and queued work.
The unit budget tests assert deterministic work counts alongside generous
wall-clock ceilings on synthetic grids; retail runs remain optional and are
measured with `tools/trace_report.py`.
