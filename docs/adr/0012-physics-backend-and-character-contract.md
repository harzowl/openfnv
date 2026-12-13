# 0012 Physics backend and character contract

- **Status:** Accepted
- **Date:** 2026-12-13

## Context

The retail game uses Havok 7.1 through Gamebryo `bhk*` glue. The research in #8 inventories the contract: shapes and the packed collision filter, per-cell worlds, rigid bodies and constraints, the character proxy and state machine, ragdolls, queries, contact events, saved body state and the fixed-step accumulator.

Havok itself is middleware and must not be translated. The replacement must reproduce the observable contract while remaining pure Rust, licence-compatible and inside the `unsafe` policy.

## Decision

- Use `rapier3d` directly, without a Bevy physics plugin. Pin the current stable release and enable its enhanced-determinism feature. Do not enable SIMD8 with it.
- Keep Rapier behind `openfnv-physics`. The core, world and game crates see our collider, body, character and query types, not Rapier types.
- Reproduce the original fixed step: accumulate elapsed time, clamp to 166.67 ms, run at most three steps, with the quick-sim cap of one step and the same time-scale/base quantum. The character support solve uses the 1/60 s reference step. ADR 0004 remains the clock authority.
- Keep the packed 32-bit collision filter: 7-bit layer, 5-bit body part, 16-bit group. Implement Havok's group-equal-or-layer-table decision in our filter, not as a plain Rapier collision-group mask. Gameplay reads layers and parts directly, so both the decision and the values survive.
- Convert the `bhk*` shape family into Rapier colliders, including box, sphere, capsule, convex vertices, lists, transforms, packed triangle strips and MOPP meshes. MOPP trees may be decoded or replaced by a BVH rebuilt from the source triangles; sub-shape identity stays stable for material and impact lookup.
- Use one physics world per loaded cell plus an exterior world. Batch additions and removals; enable and disable worlds without teleporting or waking bodies.
- Build the character controller on Rapier's kinematic move-and-slide, then implement the Gamebryo contract ourselves: support normal, supported and true state, state ids, step and snap, slope limit, gravity, fall start, pitch/roll, impulse response, flying and swimming.
- Use Rapier joints and motors for rigid bodies and constraints. Ragdoll drive-to-pose, feedback, foot/look/grab IK and pose matching are a later slice; Rapier has no ragdoll driver.
- Implement ray, shape-cast and phantom queries with the packed filter, hit fraction, normal, sub-shape identity and root collidable identity, so gameplay can map a hit back to a reference and material.
- Vehicles are outside the parity surface until an oracle scenario proves a driveable path. Debris is a visual temporary-effect path, not a rigid-body path.
- Acceptance compares observable state, not bit-identical simulations. The scenarios are flat walking, slopes, stairs and step/snap, falling, swimming, flying, the collision filter matrix, body drops and stacks, constraints, queries and save/load of body state.
- The first physics milestone is walking through the first exterior cell with collision. The retail oracle supplies positions, states and timings; tolerances are recorded per scenario.

## Alternatives

- Jolt through FFI. It has a richer character and ragdoll stack, but crosses the `unsafe` boundary and adds a C++ toolchain and binding maintenance.
- A custom solver. It could match the contract exactly but costs a full collision and constraint engine before the first walkable cell.
- Rapier's generic kinematic controller unchanged. It lacks the support/true-state distinction, flight, swimming, chase-biped and the original impulse response.
- Rapier collision groups alone. They cannot express the 16-bit group-equal rule and the layer fallback.

## Consequences

The backend is pure Rust and licence-compatible, with deterministic stepping available. The project owns the character state machine, filter decision, shape conversion, query identity, world partitioning and save mapping. Havok contact softening, solver constants and character response will differ in detail; each divergence is measured by the oracle rather than hidden. Ragdolls and vehicles remain later slices.
