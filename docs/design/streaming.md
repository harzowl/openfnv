# Cell streaming

Cell changes must not stall the frame. The static scene and the static physics
world are prepared on named worker threads and applied under small main-thread
budgets. The spans in [diagnostics](diagnostics.md) expose both sides.

## Shared caches and models

`AssetSource` opens every archive once and keeps its file handles open under a
lock. Reads return shared `Arc<[u8]>` buffers from a bounded cache, so repeated
cells do not reopen or re-decompress the same asset. `AssetSource::cache_metrics`
reports the configured bounds and current residency.

Model parsing and static collision extraction live in `openfnv-models`, below
the Bevy renderer. A shared bounded `ModelCache` parses each NIF once into its
render scene and local collision shapes; scene and collision workers receive the
same `Arc<ModelCache>`. `openfnv-render` re-exports the shared placement and
collider types instead of owning a second parser or cache. The cache's limit and
residency are exposed through `ModelCacheMetrics` rather than public constants.

## Scene worker

`SceneService` owns one worker and a bounded cache of prepared chunks. Each
chunk is keyed by cell FormID or persistent-reference FormID and
contains the prepared meshes and decoded textures for that unit. A window is a
deterministic list of cell chunks followed by persistent references that fall
outside the loaded cell lists.

The main thread keeps unchanged chunks visible and spawns only entering chunks.
Unchanged chunks keep their existing entities and assets, so moving a cell or
changing the exterior radius does not rebuild or duplicate the rest of the
window. The old visible chunks stay on screen until every entering chunk has
spawned; then leaving chunks are hidden and released under the retire budget.

Each placed model mesh carries its model-local bound radius and placement origin.
The per-frame fade system applies the `BSFadeNode` distances from `lod`: small
bounds snap with hysteresis and larger bounds fade material alpha over the
configured fade times, toggling entity visibility at zero alpha. Terrain meshes
do not carry a model fade; they follow the loaded cell window and terrain LOD
stream.

## Terrain LOD stream

The terrain LOD worker selects the retail quadtree for the active exterior worldspace from its `.DLODSettings` file and the player position, then prepares only the selected retail LOD NIFs, morph heights and diffuse, normal and noise textures. Selected nodes are keyed by worldspace, level and cell coordinates in a second bounded cache of prepared chunks; its configured limit is reported by the cache metrics.

The main thread keeps the current LOD window visible until every entering node of the next window has spawned under the frame budget, then switches the visible set together. Quarters replacing a previously visible parent start a one-second fade from their corner of the parent's diffuse and normal maps to their own textures; parent texture images stay resident until that fade finishes. Already loaded coarsest-level chunks remain hidden while split. Unchanged nodes keep their entities and assets, and leaving nodes hide and retire incrementally. Interiors and worldspaces without a `.DLODSettings` file request an empty view so the previous LOD chunks retire.

`Fallout - Misc.bsa` joins the base archives searched by absolute archive paths, while model and texture lookups keep their existing archive order.

## Distant object block stream

The same terrain LOD worker selects the distant-object blocks around the player: every level-4 node of the worldspace quadtree within `lod.block_load_distance`, using its ordinary model inside `lod.block_load_distance_low` and its `.high` model beyond it. Prepared blocks are cached by worldspace, node and model level in a bounded cache and streamed independently of terrain leaves. Each `BSSegmentedTriShape` segment becomes its own mesh entity; the main thread updates their visibility as the player's loaded cell square moves, hiding segments over loaded full-detail cells, and retires leaving blocks and their assets under a small frame budget. Missing blocks and blocks without a high model are cached as empty and skipped.

## Scene budgets

The main thread applies at most eight meshes per frame and releases four assets
per frame. The first scene uses 64 meshes per frame so startup is not blank. A
scene root hides the whole window at once; the children are despawned under the
retire budget. The constants are deliberately small because the Bevy command
flush scales with queued spawns, not with the time spent queueing them. Raise
them only with a trace that shows the flush is not stalling.

## Collision worker

`CollisionService` shares the same model cache and owns a bounded per-cell
`CollisionCache`. It extracts world-space colliders only
for cells or persistent references not already cached, then builds a complete
`PhysicsWorld` from cached shapes, terrain, and enabled persistent references
such as load doors. On completion the session swaps the world in one frame and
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
generation, retry count and the latest error through `status()`.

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
`asset_evictions`, `model_entries`, `model_max_entries`, `model_hits`,
`model_misses` and `model_evictions`. The trace layer also keeps later
`span.record` field updates.

`load_cell_payload` records `cells`, `loaded_cells` and `pending_records` so a
trace shows both lazy loader work and resident cell payload count. The unit
budget tests cover startup, cell switching and average frame-step time on
synthetic grids; retail runs remain optional and are measured with
`tools/trace_report.py`.
