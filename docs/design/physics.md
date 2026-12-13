# Physics

This design follows [ADR 0012](../adr/0012-physics-backend-and-character-contract.md) and the Havok inventory in #8. Rapier is the solver; the Gamebryo contract stays ours.

## Crate and modules

`openfnv-physics` wraps Rapier behind project types. The world, game and host stay Rapier-free.

| Module      | Job                                             |
| ----------- | ----------------------------------------------- |
| `step`      | Original time accumulator and substepping       |
| `filter`    | Packed layer, part and group filter             |
| `shape`     | `bhk*` shapes to colliders                      |
| `world`     | Per-cell and exterior worlds, batched mutation  |
| `character` | Kinematic controller and Gamebryo state machine |
| `body`      | Rigid bodies, keyframing, constraints           |
| `query`     | Rays, shape casts and phantoms with identity    |
| `save`      | Saved body, ragdoll and collision-layer state   |

## Current slice

`openfnv-physics` currently implements the fixed-step clock, the packed filter decision, a Rapier world with static and dynamic boxes, terrain triangle meshes and a kinematic capsule character. The NIF reader extracts the static `bhkCollisionObject` -> `bhkRigidBody` chain for convex hulls and packed triangle meshes, unwrapping MOPP. The physics world turns a world-space hull or mesh into a fixed Rapier collider. The app builds them from the `STAT`/`MSTT` NIFs of the 5 by 5 exterior cell window, scales Havok dimensions by seven and adds them to the session; a collider cache keeps parsed models across cell changes. Tests pin a character landing on a hull and on a mesh. `SCOL` collections expand their part placements onto the same collider path; Box, sphere and capsule shapes sample into convex hulls on the same path. A `bhkRigidBodyT` offset composes under the target node transform, with its Havok translation scaled to game units. Wrapper and list shapes follow. The public surface is Z-up like the game; Rapier's Y-up space is an implementation detail. Shape conversion for `bhk*`, the full character state machine, joints and queries follow in the order below.

## Fixed step

- Accumulate frame delta and clamp the accumulator to 166.67 ms.
- Run at most three steps; quick-sim runs at most one.
- The nominal quantum is time scale times the step base; the character support solve uses 1/60 s.
- Scale solver tau, damping and substeps with the step size, as the original world does.
- Do not step with raw variable frame time.

## Collision filter

The packed word is:

| Bits  | Field     |
| ----- | --------- |
| 0–6   | layer     |
| 8–12  | body part |
| 16–31 | group     |

The decision is group equality first, then the layer table fallback, including linked-group, no-collision and biped rules. Gameplay reads the layer and part back, so a plain collision mask is not enough.

## Character

Rapier provides move-and-slide. The project adds:

- support normal, supported and true state, and the state id
- step, snap and slope policy
- gravity, fall start height and time
- pitch and roll
- impulse response and hit damage
- flying and swimming modes
- chase-biped and avoid-box modes when their first consumer lands

## Terrain and character

Each cell's 33 by 33 height grid becomes one fixed triangle mesh at the cell's world origin, and the session adds the meshes of the 5 by 5 exterior window. Crossing a grid border rebuilds the window: terrain and static bodies are replaced, and the capsule keeps its position but loses its velocity. Each vertex is `(grid_x * 4096 + column * 128, grid_y * 4096 + row * 128, height)` and the triangles use the same winding as the render mesh. The game frame maps to Rapier as `(x, z, -y)` and back.

The decomp builds a jump height from `fJumpHeightMin` times actor scale, with the swimming multiplier, and the character controller stores a request flag and height for the jumping state to consume. The first skeleton latches the input request until a fixed step and applies a fixed upward speed. Settings-driven height, actor scale and the full jumping state are tracked in [#134](https://github.com/harzowl/openfnv/issues/134).

The character is a capsule driven by Rapier's kinematic move-and-slide. Each move applies gravity, normalises the wish direction to the configured walk speed, casts the capsule and stores the corrected translation as the body's next kinematic position. The controller reports the support state and the character keeps an upward velocity for jumps. Snap-to-ground is disabled until the oracle records the original snap policy; the controller offset is one world unit. The default capsule is 128 units tall, with a 40-unit cylinder half-height and a 24-unit bottom radius; the wider bottom sphere slides over terrain triangle seams. The eye sits 120 units above the feet (56 above the capsule centre), the walk is 180 units/s, the jump reaches the 64-unit `fJumpHeightMin` default and gravity is 800 units/s². These are first-skeleton values, not measured parity values.

## Shapes and identity

`bhk*` box, sphere, capsule, convex vertices, multi-sphere, list, transform, convex transform, convex list, packed triangle strips, NiTriStrips mesh, heightfield, plane and triangle convert into Rapier colliders. MOPP data is decoded or replaced by a BVH rebuilt from source triangles. Sub-shape identity is stable so materials, sounds and impact effects resolve.

## Worlds and queries

Each loaded cell owns a world; the exterior has its own. Add and remove in batches and toggle worlds without waking or teleporting bodies. Queries carry the packed filter and return hit fraction, normal, sub-shape and root collidable identity.

## Acceptance

The oracle supplies the retail trace. Scenarios:

1. Walk and run on flat ground.
2. Slopes, stairs, step-up and snap-down.
3. Fall, land, swim and fly state transitions.
4. Collision-filter matrix across layer, part and group.
5. Body drop, stack, keyframed motion and a constraint.
6. Ray and shape queries with identity.
7. Save and reload body state.
8. Replay determinism for the same binary.

Tolerances are recorded per scenario from the first oracle run. They are not invented up front. A 3D or visual comparison is diagnostic under ADR 0007.

## Divergences to measure

- contact generation and softening
- solver constants and stacking
- character proxy response and support solve
- contact ordering and callback payload
- ragdoll and IK, which are later slices

## Implementation order

1. Step clock and world lifecycle.
2. Filter and query identity.
3. Shape conversion from NIF collision blocks.
4. Character state machine on Rapier move-and-slide.
5. Rigid bodies and constraints.
6. Save and reload.
7. Ragdolls.
