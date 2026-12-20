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

`openfnv-physics` currently implements the fixed-step clock, the packed filter decision, a Rapier world with static and dynamic boxes, terrain triangle meshes and a kinematic capsule character. The NIF reader extracts the static `bhkCollisionObject` -> `bhkRigidBody` chain for convex hulls, analytic spheres and capsules, and packed triangle meshes, unwrapping MOPP. The physics world turns each shape into the matching fixed Rapier collider rather than sampling primitives into hulls.

The app builds them from the placed NIF models of the exterior cell window sized by `graphics.grids_to_load` — including statics, movable statics, doors, furniture, activators, terminals, placeable water and item or clutter models — scales Havok dimensions by seven and adds them to the session; a collider cache keeps parsed models across cell changes. Tests pin a character landing on a hull and on a mesh.

`SCOL` collections expand their part placements onto the same collider path; box shapes become convex hulls, and sphere and capsule shapes keep analytic Rapier primitives on the same path. A `bhkRigidBodyT` offset composes under the target node transform, with its Havok translation scaled to game units. Wrapper and list shapes follow. The public surface is Z-up like the game; Rapier's Y-up space is an implementation detail.

Static colliders built from placed references keep the reference FormID as their owner. `ray_hit` returns the first hit's owner and distance, `sphere_sweep` returns every touched collider nearest first with its contact point, and `refresh_queries` brings the query broad-phase up to date without advancing simulation. Shape conversion for `bhk*`, the full character state machine, joints and remaining queries follow in the order below.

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

Each cell's 33 by 33 height grid becomes one fixed triangle mesh, and the session adds the meshes of the exterior window sized by `graphics.grids_to_load`. Crossing a grid border rebuilds the window: terrain and static bodies are replaced, and the capsule keeps its position but loses its velocity.

Terrain vertices are stored relative to the cell bounds centre, and static NIF hulls and meshes use the same local-bounds-centre storage on a fixed body at that centre. Keeping shape vertices near their body origin preserves shape-cast precision in exterior cells far from the world origin; world placement stays on the body transform. The triangles use the same winding as the render mesh. The game frame maps to Rapier as `(x, z, -y)` and back.

The decomp builds a jump height from `fJumpHeightMin` times actor scale, with the swimming multiplier, and the character controller stores a request flag and height for the jumping state to consume. The session latches a jump request until a fixed step consumes it and uses the configured height, actor scale and swimming state to compute the upward speed.

The character is a capsule moved by explicit shape-cast sweeps against Rapier's query pipeline. Each move applies gravity, normalises the wish direction to the configured ground speed, gathers nearby contact planes and sweeps the capsule along the desired movement. Nearby engine contacts are gathered per collider mesh triangle within a contact reach, then combined with cast hits into one plane set.

The remaining movement is projected onto the nearest movement satisfying every plane, so a capsule pressed between two faces of the same mesh stops instead of alternating between faces. A blocking hit stops the capsule 0.35 units short of the surface, corrects any existing overlap back to the skin and retries up to eight times. Steep face normals also add a horizontal plane so the capsule cannot climb them.

This avoids the target-distance shell state that can lose a wall cast after floating-point rounding leaves the capsule just inside the shell. The original Havok character proxy integrates velocity against a contact manifold and solver planes over repeated casts; this sweep keeps the wall-slide contract while staying on Rapier's query API.

Low ledges up to the configured step height are probed as steps with clearance set to the step height divided by the maximum-slope tangent; slopes up to 47 degrees climb and steeper faces slide. Contact reach is `0.15 * 6.999_125_7` game units and the contact skin is `0.05 * 6.999_125_7`. The ground-snap probe is still a provisional half-step value tracked in [#134](https://github.com/harzowl/openfnv/issues/134).

The session sizes the capsule from the player skeleton's `BSBound` when the model loads, falling back to the engine's built-in humanoid half extents `[23.0, 17.5, 64.0]` times actor scale. The capsule radius is half the sum of the horizontal extents, the total height is twice the vertical extent, and the vertical extent is the capsule centre's height above the feet. The retail skeleton's `BSBound` has half extents 23.10 by 17.64 by 66.22, so the radius is 20.37 and the actor is 132.44 units tall.

The actor position is the feet, so spawn and `XTEL` teleport put the capsule centre at `feet + center_height`. The eye sits at 120 units above the feet scaled by the actor.

Ground speed comes from the loaded GMSTs: `fMoveBaseSpeed` default 77, `fMoveRunMult` default 4 and `SpeedMult` 100, giving 308 units/s. Jump height comes from `fJumpHeightMin` default 64 times actor scale, multiplied by `fJumpSwimmingMult` default 2 while the controller is swimming; the upward speed is `sqrt(2 * |gravity| * height)`. World gravity is the Havok world's `98.1 * 6.999_125_7 = 686.61` game units/s². The maximum walkable slope is 47 degrees (cosine `0.681_998_4`), the step height is 31 units scaled by the actor, and the session enters the swimming state when the water covers at least 0.7 of the actor's height.

## Player movement sources

- `PlayerMover::Update` (0x009e9e50) supplies animation displacement and calls `MobileObject::Move` (0x0092f260). The character controller owns the vertical state; the mover does not integrate gravity itself.
- `GamePlayFormulas::GetActorWalkSpeed` (0x00647d10) computes `SpeedMult * 0.01 * fMoveBaseSpeed` and applies armor, weapon, leg-condition and sneak modifiers. `GetActorRunSpeed` multiplies the walk result by `fMoveRunMult`.
- `MobileObject::Jump` passes `fJumpHeightMin * actor scale` to `bhkCharacterController::Jump` (0x00c6d4b0). `fJumpHeightMin` defaults to 64 in the engine; `fMoveBaseSpeed` 77 and `fMoveRunMult` 4 are the `FalloutNV.esm` GMST values.
- `Actor::GetActorHeight` (0x008853a0) is the actor bound's maximum Z minus its minimum Z, times actor scale. The player skeleton's `BSBound` supplies the capsule box.
- `TESObjectDOOR::QueueDoorTeleport` (0x00518b70) copies the `XTEL` position and rotation unchanged. `PlayerCharacter::PositionPlayer` (0x0093c200) sets that pose and the controller receives the position as its fall start height. There is no forward step and no half turn. The session mirrors the reference yaw and pitch into the player look basis because the two bases turn in opposite directions.

The temporary debug sprint and fly controls are tracked for removal in [#239](https://github.com/harzowl/openfnv/issues/239). They are not parity behaviour.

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
