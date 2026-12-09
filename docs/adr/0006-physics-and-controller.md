# 0006: Physics and player controller

## Status

Accepted.

## Context

The slice needs to walk on terrain and static meshes. `bevy_rapier3d` 0.37 targets Bevy 0.20; this project is pinned to Bevy 0.19.1, so the physics backend is `rapier3d` 0.36 directly. Physics and rendering must share one coordinate frame.

## Decision

- One `GamePhysics` resource owns Rapier's `PhysicsWorld`. Physics runs in `FixedUpdate` in Bevy space, converted at the same seam as rendering.
- `PhysicsConfig { hz }` sets the fixed rate, default 60. `Time<Fixed>` uses that rate and `integration_parameters.dt` is `1.0 / hz`. A runtime change rebuilds both; it is not a per-frame adjustment.
- The player is a kinematic capsule with Rapier's `KinematicCharacterController`. `move_shape` resolves the desired translation. Gravity and jump live in the player's vertical velocity; grounded state comes from the controller.
- Collision layers are `CollisionLayer::{World, Player}`, mapped to Rapier `InteractionGroups`. World colliders are members of `WORLD`; the player is a member of `PLAYER` and filters against `WORLD`. The original Havok layer stays on the collider for later actor and trigger masks.
- Static collision comes from two sources: the `LAND` heightfield for terrain, and NIF collision for placed objects. Packed and strip triangle data become trimeshes, convex vertices become convex hulls, and boxes, spheres, capsules, and cylinders map to Rapier primitives. Compound shapes keep their local transforms. MOPP is ignored; Rapier builds its own BVH.
- Actors, triggers, water, phantoms, ragdolls, constraints, and dynamic clutter are out of scope.
- `MovementConfig` is one resource in game units and seconds: speeds, jump, gravity, capsule size, eye height, step height, snap distance, and slope limit. The defaults are provisional; `GMST` parsing replaces them later.
- `openfnv-engine` owns `GamePhysics`, collider building, and the low-level `move_character` call. `openfnv-game` owns `Player`, `MovementConfig`, and the movement system. The app maps input to `MoveIntent`.
- `F3` toggles `PhysicsDebug`. When enabled, collider AABBs are drawn with gizmos and position, velocity, and grounded are logged at a low rate. The in-game overlay reads the same resource when the renderer lands.

## Consequences

The fixed step is deterministic and configurable at startup. The player never becomes a dynamic body, so it cannot be pushed by physics it does not control. Collision debug is opt-in and cheap when off. Movement numbers have one home and a clear path to `GMST`.
