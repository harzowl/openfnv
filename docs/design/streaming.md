# Cell streaming

Cell changes must not stall the frame. The static scene and the static physics
world are prepared on worker threads and applied under small main-thread
budgets. The spans in [diagnostics](diagnostics.md) expose both sides.

## Scene worker

`SceneService` owns one worker thread per app. It keeps a `SceneCache` across
requests, so a model is parsed once. It receives the center cell and returns a
`PreparedScene` containing:

- decoded texture images;
- Bevy mesh data;
- materials without texture handles, plus the texture index.

The worker sends a generation with every response. The renderer ignores a
response whose generation is older than the latest accepted request, so rapid
cell changes cannot apply stale geometry.

The old scene stays visible while the worker builds and spawns the new one.
The new root stays hidden while its meshes are spawned; when it is complete it
becomes visible in one command and the old root is hidden and queued for
budgeted release.

## Scene budgets

The main thread applies at most eight meshes per frame and releases four assets
per frame. The first scene uses 64 meshes per frame so startup is not blank. A scene root hides the whole window at once; the children are
despawned under the retire budget. The constants are deliberately small because
the Bevy command flush scales with queued spawns, not with the time spent
queueing them. Raise them only with a trace that shows the flush is not
stalling.

The scene is parented under one root entity, so hiding a retiring window is one
visibility change rather than one per mesh.

## Collision worker

`CollisionService` owns a second worker with its own `ColliderCache`. It builds
a complete `PhysicsWorld` for the new window: terrain, static hulls and static
trimeshes, including enabled persistent references such as load doors. On
completion the session swaps the world in one frame and re-adds the character at its current centre. The old
world stays in use until the new one is ready. A load-door teleport holds the
character at the destination until the swap, so it cannot fall through an
unloaded interior floor.

The collision build does not share the scene worker because the two caches fill
different data and the physics world is only consumed by the host.

## Request rules

- A request channel holds one pending request. If the worker is busy and the
  channel is full, the request is dropped and retried next frame.
- A response is applied only when its generation matches the latest accepted
  request and its cell matches the player's current cell.
- The worker logs a batch result once per request: cell, mesh or body count.
- Hot per-frame work is a trace span, never an info or debug log.

## Next steps

The current worker rebuilds the whole exterior window sized by `graphics.grids_to_load` on every center or window change. The
next step is a per-cell cache and a nearest-first prefetch of the next ring, so
one-cell moves add the entering cells and retire the leaving ones. The old
project's measured path is in issue #247.
