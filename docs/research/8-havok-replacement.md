# Havok replacement options

Research ticket: [#8](https://github.com/harzowl/openfnv/issues/8).

## Scope and method

This document inventories the physics surface Fallout: New Vegas 1.4.0.525 uses and compares three ways to replace Havok: Rapier 0.36.1, Jolt, and a custom solver. It does not choose a backend. It defines the contract a replacement must satisfy and the tests that would prove it.

The reference checkout contains both Havok's own source and the game's Gamebryo/`bhk*` glue. This inventory treats the `hk*` classes as middleware behaviour, the `bhk*` classes as the integration contract the game actually calls, and the `BGS*`/actor/projectile classes as game rules that must survive a backend swap. The reference is used to establish behaviour, not as a source tree; no decompiled code or Havok source is reproduced here [O3][R0]. The target for this ticket is Havok 7.1 [I1]; the reference's Havok tree exposes the matching 7.x class set [R1].

The retail game is the oracle. A reference reading is a hypothesis until the oracle or public documentation confirms it [O1]. All retail captures, saves and traces stay outside the repository [O5].

## Decision this unblocks

This ticket does not pick a physics backend. It unblocks a follow-up **backend decision and prototype ticket** by fixing:

- the game-visible physics contract that any backend must implement;
- the axes on which the candidates differ: licence, determinism, character-controller fidelity and effort;
- the differential tests that decide whether a candidate is good enough.

The follow-up decision should be made only after a spike runs the character, ragdoll and query scenarios below against a real backend. A backend that cannot reproduce the character state machine and the packed collision filter, or that cannot be shipped under the project's licence and `unsafe` rules, is out regardless of raw solver quality.

## Havok surface inventory

### What is middleware and what the reference exposes

| Layer | Examples | What it owns | Consequence for OpenFNV |
| --- | --- | --- | --- |
| Havok runtime (middleware) | `hkpWorld`, `hkpRigidBody`, `hkpCollisionDispatcher`, `hkpGroupFilter`, `hkpCharacterProxy`, `hkpCharacterContext`, `hkpConstraintInstance`, `hkaRagdollInstance`, `hkpVehicle*`, `hkpMoppBvTreeShape`, `hkpWorldRayCast*` | Broadphase, narrowphase, contact generation, solver, constraint solving, character proxy integration, ragdoll pose transport, MOPP traversal, query traversal | Must be replaced by original code or a licensed engine; Havok source must not be translated [O3] |
| Gamebryo `bhk*` glue (reference-visible) | `bhkWorld`, `bhkRigidBody`, `bhkCollisionObject`, `bhk*Shape`, `bhk*Constraint`, `bhkCharacterController`, `bhkRagdollController`, `bhkPhantom`, `BhkPickData` | The API the game calls: world lifetime, body creation, filter encoding, shape construction, character movement, ragdoll drive, ray/shape queries, contact listeners | This is the contract an OpenFNV physics crate must expose or emulate |
| Game rules (reference-visible) | `BGSRagdoll`, `BGSBodyPart(Data)`, `BGSDebris`, `BGSExplosion`, `FOCollisionListener`, water/trap listeners, projectiles, `MobileObject`, `Actor` | Damage, impact sounds, materials, water, traps, VATS/LOS, dismemberment, ragdoll feedback, IK, debris spawning | Must match the retail oracle independent of the backend |

Sources: middleware and glue classes [R1][R2][R3][R4][R7][R8][R9]; boundary policy [O3].

The reference therefore exposes the *shape of the contract* but not a specification of Havok's internals. Solver constants, contact softening, MOPP encoding and the exact character proxy response are middleware behaviour that can only be established from the retail oracle, public formats, or public Havok documentation.

### Surface table

| Area | Game-visible contract | Backend must provide | Source |
| --- | --- | --- | --- |
| Collision shapes | Box, sphere, capsule, convex vertices, multi-sphere, list, transform/convex-transform, convex-list, MOPP BV tree, packed triangle strips, NiTriStrips mesh, heightfield, plane, triangle | Build the same shape volume, support compound/list transforms, traverse static triangle/MOPP data, report stable sub-shape identity for material lookup | [N1][N2][N3][N4][N5][R2] |
| Collision filters | One 32-bit filter per world object: 7-bit layer, 5-bit body part, 16-bit group; query filters; biped layers; per-layer gameplay scaling | Reproduce group equality/fallback semantics and layer/part identity, not just a 32-group mask | [R11][R8] |
| World and streaming | One physics world per loaded cell plus an exterior world; MOPP terrain placement; world origin; enable/disable and batched add/remove | Per-cell worlds or equivalent partitioning; batched mutation; world activation without waking or teleporting bodies | [R9][R1] |
| Rigid bodies | Motion type, mass, friction, restitution, linear/angular velocity, centre of mass, activation/deactivation, keyframed poses, contact callbacks | Dynamic, fixed and keyframed bodies; sleep/wake; impulse and velocity application; contact events | [R2][R8] |
| Constraints | Ball-and-socket, hinge, limited hinge, fixed, prismatic, ragdoll, stiff spring, malleable, breakable, generic, wheel; motors on limited hinges; ragdoll joint limits | Equivalent joints with limits, motors, breakage and ordering stable enough for ragdolls | [R5][R4] |
| Character controller | Swept proxy/phantom, state machine, gravity, slope limit, support normal, step/snap, pitch/roll, chase-biped mode, avoid box, fly and swim modes, fall start/time, hit damage | A move-and-slide character with vertical state, surface normal, slope/step/snap policy, impulse response and game hooks | [R3][R13] |
| Ragdolls | Bone rigid bodies and constraints, drive-to-pose feedback, pose matching, foot/look/grab IK, penetration recovery, dismemberment, saved bone transforms | Ragdoll instance, motorised joints, pose matching, collision-aware IK, serialization | [R4][R12] |
| Vehicles | Havok vehicle classes are present in the middleware tree; no game-side vehicle path is visible in the reference | Nothing for parity unless an oracle scenario proves otherwise | [R15][R1] |
| Queries | World ray, shape ray, linear cast, closest/all collectors, phantom penetration, LOS/VATS/camera/decal/projectile/telekinesis/trap/water queries | Query API with filters, hit fraction, normal, sub-shape identity, root collidable and rigid body/phantom identity | [R7][R14] |
| Debris | `BGSDebris` record of model/chance/flags; `BSTempEffectDebris` scene object with lifetime; body-part gore and explosion debris | Spawn/select/lifetime and visual behaviour; no evidence of a debris rigid body | [R6] |
| Events and response | Contact added/removed, entity activation, phantom enter/leave; impact sound, material lookup, damage, water and trap activation | Callback ordering and payload sufficient for gameplay; contact impulse/friction data | [R8] |
| Save/load | Saved Havok blob per reference, saved ragdoll bone data, saved collision layer, cell world/MOPP pointer | Stable serialization of bodies, constraints, ragdolls and filters across save/load | [R12] |
| Fixed-step integration | Frame delta accumulated and clamped; fixed quanta; max three steps (one in quick-sim); adaptive/variable/smoothed modes; solver scaling per step | Fixed-step scheduler with the same accumulation policy and equivalent substepping | [R10] |

### Collision shapes

The engine registers the Gamebryo shape family: box, sphere, capsule, convex vertices, multi-sphere, list, transform, convex transform, convex list, MOPP BV tree, packed triangle strips, NiTriStrips mesh, heightfield, plane and triangle [N1][R2]. The NIF authoring path exposes box, sphere, capsule, convex-hull and MOPP mesh collision [N5].

MOPP is Havok-proprietary compressed BV data [N2]. A replacement can parse the MOPP payload or rebuild a BVH from the underlying triangles, but it cannot assume the MOPP tree is a generic format. `bhkPackedNiTriStripsShape` is a Bethesda custom packed triangle collection [N3], and `bhkListShape` has its own material/sound caveats [N4]. The replacement therefore needs a content conversion layer, not a one-to-one shape enum.

The game also creates shapes at runtime: a box shape for primitive bounds, a sphere for summoned-creature probes, and capsules for bipeds [R2]. Those are small and can map directly to a backend primitive.

### Collision filters

The game packs a filter into one 32-bit word. Layer is the low seven bits, body part is bits 8-12, and group is the high sixteen bits [R11]. The reference also exposes linked-group, no-collision and MOPP-scaled flags, and derives "biped layer" from layer 8 or 29 [R11][R8].

Havok's group filter compares the 16-bit group and the lower layer/subgroup bits, then falls back to a 32-entry layer table [R11]. The game creates new system groups dynamically for projectiles, magic effects and boundary walls, so group equality is not a static 32x32 table [R11]. Gameplay also reads specific layers directly: impulse scaling uses layers 8, 10, 14, 20 and 29; telekinesis accepts layers 4 and 5; queries use layers 0x24, 0x25, 0x27 and 0x29 [R8][R11].

A backend must preserve both the collision decision and the layer/part values that gameplay reads. A generic collision-group mask is not sufficient on its own because it cannot express "same 16-bit group, otherwise layer table" without a custom filter callback.

### World, streaming and stepping

Each loaded cell owns a `bhkWorld`; exterior space has its own world [R9]. World creation installs a trap listener, acoustic-space listener, contact listener and entity listener, sets the world origin, and places the cell MOPP terrain [R9]. Cells detach Havok when unloaded and re-enable it when attached [R9].

The world batches additions, removals, constraints, phantoms and actions. `StepSimulation` first drains batched entities and constraints, updates actions, scales solver information, advances the frame-time marker, then calls the Havok step repeatedly until the marker is reached [R1][R10]. The game can disable a world, stop processing, or refresh it without destroying the bodies [R1][R9].

### Fixed-step integration

The game does not step Havok with the raw frame delta. It accumulates elapsed time, clamps the accumulator to 166.67 ms, chooses a maximum of three physics steps, and divides the accumulated time into equal quanta [R10]. A quick-sim flag lowers the cap to one step; a "simulate every frame" flag prevents the sub-step early-out [R10]. The update mode can be fixed-quantum, adaptive, variable, or a smoothed/chase mode [R10].

The nominal quantum is a global time scale multiplied by a step base; the character proxy uses a hard-coded 1/60 s reference step for its support solve [R3][R10]. The world also scales solver tau, damping and the number of substeps to the current step size [R10]. A replacement that steps with variable frame time, or that ignores the three-step cap, will diverge in exactly the scenarios the parity harness measures.

### Rigid bodies and constraints

`bhkRigidBody` exposes position, rotation, mass, centre of mass, motion type, linear/angular velocity, activation, keyframing and action/constraint lists [R2]. It also maps a Havok body back to the scene object and to the owning reference [R2][R8].

The NIF constraint surface includes ball-and-socket, hinge, limited hinge, fixed, prismatic, ragdoll, stiff spring, malleable, breakable, generic and wheel constraints [R5]. The game drives limited-hinge motors on biped limbs to pose arms and legs [R5]. Breakable constraints and ragdoll constraints come from NIF/record data; a replacement must load and solve them even if gameplay only reads the result [R5][R4].

### Character controller

`bhkCharacterController` combines a character proxy, a character-context state machine, a character listener and surface info [R3]. The game uses it for the player, NPCs and some projectiles. The controller exposes:

- position, linear velocity, gravity, scale and acrobatics;
- a collision filter set by layer and group;
- support normal, supported state, true state and state id;
- move, move-immobile, chase-biped, avoid-box and quick-simulate modes;
- pitch/roll calculation and application;
- fall start height/time and hit-damage query;
- projectile and flying/swimming flags [R3][R13].

The game reads state ids 0, 2, 4 and 5. State 4 is the flying state, and state 5 is handled with water height and is the swimming path [R13]. State 2 is compared on the navmesh/landing path, where the code resets the true state after the move [R13]. Movement is resolved against the cell world, with navmesh and water height correction, then written back to the reference [R13].

The controller is not a rigid body. It is a swept/phantom proxy with a support solve and a state machine [R3]. That matters for replacement: a generic kinematic character controller can move and slide, but it does not automatically provide the support normal, the true-state distinction, pitch/roll, chase-biped or the game's swim/fly modes.

### Ragdolls

A ragdoll is not only a death animation. `BGSRagdoll` is a form with feedback gains, foot IK, look IK, grab IK, pose matching, skeleton id and a body-part-data pointer [R4]. `BGSBodyPartData` owns fifteen body parts and the ragdoll form [R4]. A ragdoll template in the NIF carries constraint names, constraint types, mass, restitution, friction, radius and material [R4].

At runtime `bhkRagdollController` drives `hkaRagdollInstance`: it updates rigid bodies, drives to a pose, applies feedback, runs foot/look/grab IK, does pose matching, detects penetration, and syncs the result back to the scene graph [R4]. Living actors use the same controller for hit reactions, foot IK and look IK, not just death [R4]. Saved ragdoll bone transforms live in `ExtraRagDollData`, and `ExtraSavedHavokData` stores a Havok state blob per reference [R12].

This is the hardest fidelity surface after the character controller. A backend with joints but no ragdoll driver leaves OpenFNV to rebuild the drive-to-pose controller, the IK solvers, the feedback gains and the body-part mapping.

### Vehicles

The reference's Havok tree contains the full `hkpVehicle*` family: engine, transmission, steering, suspension, brake, aerodynamics, wheel collide and vehicle instance [R1]. The game code paths visible in the reference do not reference a vehicle instance or a vehicle constraint [R15]. The NIF surface contains `bhkWheelConstraint`, but that is a joint class, not a vehicle system [R5].

Until an oracle scenario shows a driveable vehicle, vehicles are out of the parity surface. They remain relevant only as a reason to prefer a backend that already has a vehicle controller, not as a requirement.

### Queries

`BhkPickData` combines a world-ray input (from, to, filter info) with an output (hit normal, hit fraction, shape keys, root collidable) and optional closest/all collectors [R7]. The game uses it for:

- line of sight and VATS visibility;
- camera collision and camera casting;
- decal projection and impact placement;
- projectile, arrow and missile sweeps;
- telekinesis targeting;
- trap and water raycasts;
- magic summon linear casts and explosion phantom penetrations [R7][R14].

Queries use the same packed filter word as collision [R7][R11]. A replacement must return the root collidable or body/phantom identity, because gameplay maps that back to a reference, a material and an impact effect [R7][R8].

### Debris and effects

`BGSDebris` is a record of model path, chance and flags [R6]. `BSTempEffectDebris` is a temporary scene object with a model, a filename, a debris counter and a delete flag [R6]. Body parts can carry an explosion-special debris model, and explosions spawn debris [R6].

The debris path is a visual/temporary-effect path, not a rigid-body path: the debris record and temp-effect classes expose no shape or body field [R6]. The physics-relevant part is the explosion impulse and the body-part gore selection, not debris collision.

### Events, response and save state

`FOCollisionListener` is the contact sink. It filters contacts by group and biped part, computes material-dependent impact data, applies impulse thresholds, plays impact sounds and forwards damage to the actors [R8]. `TESHavokUtilities` maps a collidable to a reference, sums scene-graph mass and scales gameplay impulses by collision layer and minimum mass [R8].

Water, traps and acoustic spaces use phantom/entity listeners [R9][R8]. Save state includes the saved Havok blob, ragdoll data and collision layer [R12]. A replacement that simulates correctly but loses contact ordering, material identity or saved body state will fail gameplay parity.

## Candidate comparison

### Criteria

The comparison uses four axes from the ticket: licence, determinism, character-controller fidelity and effort. Performance is treated as a measured property of the chosen backend, not a marketing claim. No head-to-head benchmark is part of this ticket; the differential harness must produce one.

### Summary

| Criterion | Rapier 0.36.1 | Jolt | Custom solver |
| --- | --- | --- | --- |
| Licence | Apache-2.0 [P6], on the project's allowlist [O4] | MIT [J2], on the project's allowlist [O4] | Project code under GPL-3.0-or-later [O3] |
| Language and integration | Pure Rust, same workspace, Bevy-friendly [P6] | C++17 with a Rust FFI/binding layer; crosses the `unsafe` boundary [O2] | Pure Rust, no FFI [O2] |
| Local determinism | Default local determinism [P1] | Deterministic with fixed call order and same binary [J1] | Whatever the implementation proves |
| Cross-platform determinism | `enhanced-determinism` feature; no `simd8` with it; `parallel` is allowed [P1] | `CROSS_PLATFORM_DETERMINISTIC` CMake option, about 8% slower; same source/defines [J1] | Must be designed and tested; no external guarantee |
| Character controller | Kinematic move-and-slide; no rotation; slopes, autostep, snap, filters, impulse solving [P2] | `Character` (rigid-body, translation only) and `CharacterVirtual` (sliding, stairs, stick, moving platforms, local frame) [J1] | Can match the contract exactly, at full implementation cost |
| Ragdolls | Joints and motors only; no ragdoll driver [P5] | `RagdollSettings`/`Ragdoll` and joint motors [J1] | Must build the whole ragdoll stack |
| Vehicles | Ray-cast vehicle controller [P2] | `VehicleConstraint` [J1] | Must build if ever needed |
| Shapes | Balls, cuboids, capsules, cylinders, cones, convex hulls/meshes, trimeshes, heightfields, compounds, round shapes [P3] | Sphere, box, capsule, tapered capsule, cylinder, convex hull, triangle, plane, compound, mesh, heightfield, decorators [J1] | Must build every shape used by FNV |
| Queries | Ray, shape cast, nonlinear cast, point projection, intersection, filters [P4] | Broadphase/narrowphase queries, cast ray/shape, filters [J1] | Must build |
| Filter mapping | 32-bit membership/filter plus custom pair filters; packed layer/part/group needs a custom hook [P3] | Object layers plus `GroupFilter`/`GroupFilterTable`, shape filters [J3] | Can implement the packed filter directly |
| Effort | Medium-high: pure Rust, but rebuild character, ragdoll driver, filter and MOPP conversion | High initial: FFI, build, bindings; then medium: reuse character/ragdoll/vehicle | Very high: broadphase, narrowphase, solver, constraints, queries, character, ragdoll |
| Main risk | Gameplay fidelity gaps around state machine, ragdoll and filters | FFI/`unsafe` policy, build and ABI maintenance; determinism discipline | Undefined scope and schedule; highest chance of never reaching parity |

### Licence

Rapier 0.36.1 is published as Apache-2.0 [P6]. Apache-2.0 is already on the project's dependency allowlist, which exists to keep dependencies compatible with GPL-3.0-or-later [O4][O3]. It is a pure-Rust dependency and fits the workspace's no-`unsafe` default [O2].

Jolt is MIT-licensed [J2]. MIT is also on the allowlist [O4]. The licence is compatible; the integration is not free, because Jolt is C++ and the project denies `unsafe` by default, requiring an explicit, reviewed exception for any FFI boundary [O2]. A Jolt choice also adds a C++ build and a binding layer to the supply chain.

A custom solver is original project code under GPL-3.0-or-later [O3]. It has no third-party licence constraint, but it must still be written without copying Havok or decompiled code [O3].

Havok itself is not a candidate. It is proprietary, licensed per project and platform, and the repository may not contain or link the retail Havok binaries [H1][H2][O3].

### Determinism

Havok claims cross-platform deterministic output, with the guarantee scoped to the SDK and dependent on a deterministic host engine [H1]. The game supplies a fixed-step accumulator and clamps the step count, which is the host-side part of that contract [R10].

Rapier is locally deterministic by default: same machine, same Rapier version, same compiler, same initial conditions and same insertion order [P1]. Cross-platform determinism needs the `enhanced-determinism` feature, an IEEE-754-2008-compliant target, and nalgebra math functions for initial values; `enhanced-determinism` cannot be combined with `simd8`, while `parallel` produces the same results as sequential [P1]. That is a workable policy for OpenFNV if the project accepts a fixed feature set and a fixed step.

Jolt is deterministic when API calls happen in the same order and the same binary runs the simulation [J1]. Cross-platform determinism needs `CROSS_PLATFORM_DETERMINISTIC`, the same source and defines, precise floating-point flags, no standard trig functions and no `std::sort` [J1]. Jolt documents that this costs about 8% performance [J1]. It also provides state save/restore for rollback [J1].

A custom solver has no inherited guarantee. The project would have to define its floating-point policy, avoid platform libm in simulation, fix iteration and ordering, and prove it with repeat and cross-platform traces [O1]. The project's parity rule is behavioural, not bit-identical to Havok: the original and OpenFNV must agree on the same scenario [O1]. Exact Havok trajectory replication is not a reasonable acceptance criterion for any replacement; stable, bounded, reproducible behaviour is.

### Character-controller fidelity

Havok's character surface in this game is a proxy with a support solve and a state machine, plus game-specific modes [R3][R13]. The game depends on support normals for pitch/roll, on the true/supported state split, on chase-biped movement, on avoid boxes, on swim and fly states, and on fall damage data [R3][R13].

Rapier's `KinematicCharacterController` is a move-and-slide solver. It handles obstacles, slopes, autostep, snap-to-ground, filtering and collision impulses, but it explicitly does not support rotational movement [P2]. The game must supply gravity, the desired translation, the character state machine, support-normal aggregation, pitch/roll, swim/fly and chase-biped. Rapier is a good movement primitive, not a drop-in `bhkCharacterController`.

Jolt's `CharacterVirtual` is closer: sliding, moving platforms, enhanced steep-slope detection, stair stepping, ground sticking, a local coordinate frame, a contact listener and an optional inner rigid body [J1]. Its `Character` is a translation-only rigid body for simple AI [J1]. Neither provides the game's state ids, support-normal semantics, pitch/roll, swim/fly or chase-biped. Jolt supplies more of the low-level behaviour, but the game layer remains OpenFNV's work.

A custom controller can match the contract by construction, but it must reproduce a closed middleware proxy whose response is not publicly specified. The oracle would be the only source of truth, and the test matrix below would be large.

### Effort

Rapier has the lowest integration cost: pure Rust, ordinary Cargo dependency, no FFI, direct Bevy interop, optional serialization and a mature query/joint API [P6][P7][P3][P4][P5]. The hidden cost is the game layer: packed filter hook, MOPP/triangle conversion, character state machine, ragdoll driver, IK and save state. That is medium-high, not small.

Jolt has the highest initial cost: a C++ dependency, a build system, a binding layer, an `unsafe` boundary and ABI/version maintenance [O2][J2]. In exchange it provides a mature character, ragdoll, vehicle and constraint stack, plus object-layer/group filtering and state save/restore [J1][J3]. If the project accepts FFI, Jolt reduces the amount of physics code OpenFNV must write; if it does not, Jolt is not viable.

A custom solver has the highest total cost. It must build broadphase, narrowphase for every FNV shape, a stable iterative solver, joints with motors and breakage, character proxy, ragdoll driver, queries, CCD, sleeping, filtering and serialization. It is the only option that can be shaped exactly around the game's filter and character contract, but it has the longest path to a playable cell and the largest correctness surface.

### Performance

Havok markets performance and cross-platform predictability, and exposes continuous collision detection, per-cell broadphase worlds and batched mutation [H1][R9][R1]. Those are the behaviours to measure, not a benchmark claim to copy.

Rapier exposes `parallel` and `simd8`, but `simd8` is a separate determinism domain from `enhanced-determinism` [P1][P7]. Jolt is built around a job system and documents stable 60 Hz stepping with one collision step [J1]. A custom solver has no performance story until it is measured.

The comparison should be settled with the harness scenes below: static cell geometry, many dynamic props, many characters, many ragdolls and query-heavy gameplay. Frame time and worst-case spike matter more than average throughput because the game couples physics to a fixed step [R10].

## Differential test proposal

### Evidence model

Every scenario has one retail run and one OpenFNV run. Both emit the same JSON-lines trace: tick index, body/reference id, position, rotation, linear/angular velocity, motion state, character state/support normal, contact events, query hits and gameplay events [O1][O5]. The comparator reads hashes and typed fields, not hand-copied values [O5]. Raw captures stay outside the repository; committed tests use synthetic fixtures or expectations expressed in project data [O1][O5].

Acceptance has three tiers:

1. **Exact** for structural facts: sub-shape/material identity, filter accept/reject, query hit identity, event ordering, serialization round trips.
2. **Bounded** for continuous state: position, rotation, velocity and bone transforms, with tolerances fixed by a follow-up baseline ticket.
3. **Invariant** for behaviour: no NaN, no tunnelling, no sleeping while moving, no body left outside the world, no unreachable save state.

### Test families

| Family | Scenario | What it proves | Source |
| --- | --- | --- | --- |
| Shape conformance | Load every FNV shape variant from synthetic NIF fixtures; compare AABB, volume proxy, support point and ray hit against the retail trace | The replacement builds the same volume, not just a similar enum | [N1][N2][N3][R2] |
| Filter matrix | For every layer/part/group pair used by the game, fire a probe collision and a filtered query; compare accept/reject and the gameplay layer read | The packed filter and its group fallback are reproduced | [R11] |
| Static world | Spawn a capsule in a cell room, walk a 20-waypoint route; repeat on slopes of 20, 45 and 60 degrees, stairs of 0.1, 0.3 and 0.5 m, and a 0.5 m step-down | Slope, step, snap and support behaviour | [R13][P2][J1] |
| Character states | Jump, fall 0.5/2/10 m, land, crouch, enter water, swim, fly, ride a moving platform, open a door | State ids, support normal, true/supported split, fall data, swim/fly | [R3][R13] |
| Character interaction | Walk into a crate, a corpse and an NPC; push, climb and get stuck; repeat with avoid-box enabled | Impulse response, avoid box, chase-biped and stuck recovery | [R13] |
| Rigid bodies | Drop box/sphere/capsule/convex from 0.5/2/10 m; ramp friction and restitution; stack ten boxes; explode a pile | Gravity, contact, friction, restitution, sleeping and impulse scaling | [R2][R8] |
| Constraints | Pendulum hinge, limited-hinge motor at several target angles, breakable constraint at threshold, ragdoll joint limits | Limits, motors, breakage and joint ordering | [R5][R4] |
| Ragdoll | Kill an actor; record 300 ticks of bone transforms; repeat with a hit reaction, foot IK on a slope, look IK and grab IK; save/load mid-ragdoll and continue | Drive-to-pose, feedback, IK, penetration, dismemberment and save state | [R4][R12] |
| Queries | Fire a grid of rays through a cell; compare first hit fraction, normal, reference and material; repeat for LOS, VATS, camera, decal, projectile, telekinesis and trap/water listeners | Query traversal, filters and hit identity | [R7][R14] |
| Debris | Kill a severable body part and explode a debris-bearing object; record model choice, count, scale and lifetime | Debris selection and lifetime without inventing collision | [R6] |
| Fixed step | Feed frame deltas 0, 8, 16.6, 33.3, 100 and 200 ms; vary quick-sim, timescale 0.5/2 and pause; compare step count and final pose | Accumulator, cap, substep and solver scaling | [R10] |
| Save/load | Save and load a cell with a moving body, an active ragdoll and a filtered query target; compare the next 60 ticks | Body/constraint/ragdoll/filter serialization | [R12] |
| Determinism | Run each scenario twice on one machine, then on x86-64 and AArch64; hash the trace | Local and cross-platform determinism policy | [P1][J1][O1] |
| Performance | 10k static colliders, 1k dynamic props, 100 characters, 100 ragdolls, 1k queries per tick; record frame time and worst spike | The backend fits the fixed-step budget | [R10][H1] |

### Scenario details that matter

- **Retail anchoring.** Each trace field must map to a retail observation: actor position/rotation, character state, support normal, ragdoll bone transform, hit reference, impact sound id or save blob [O1]. A test written without an anchor is not evidence [O1].
- **Fixed tick.** Both sides must run the same fixed quanta. The retail accumulator clamps at 166.67 ms and caps at three steps [R10]. A test that feeds one large frame and compares a single step is testing the wrong thing.
- **Ordering.** Add/remove order, constraint creation order and contact callback order must be fixed. Rapier requires identical insertion order for determinism [P1]; Jolt requires identical API order [J1]. The harness should log the order and fail on a mismatch before comparing physics.
- **Filters.** The test must exercise group equality, group-zero fallback, layer pairs, part/biped reads and query filters, not just "does it collide" [R11].
- **Ragdoll timing.** Ragdoll tests must start from the same animation pose and the same drive gains, because `BGSRagdoll` stores feedback and IK data per form [R4].
- **Save state.** The retail save carries a Havok blob and ragdoll data [R12]. A backend that cannot serialize equivalent state fails save compatibility even if live simulation matches.

### Acceptance gates for a backend spike

1. Every shape and filter fixture passes its structural checks.
2. The static-world, character-state and query scenarios stay inside the baseline tolerance for the full trace, not just the final pose.
3. The ragdoll scenario produces stable bone transforms and no explosion/NaN for 300 ticks.
4. A save/load round trip resumes within tolerance.
5. Two runs on the same machine hash identically; the chosen determinism policy is documented and tested on the second architecture.
6. The performance scene stays inside the frame budget with no unbounded spike.

A candidate that fails 1, 3 or 4 is not a viable replacement regardless of its solver quality.

## Open questions

1. Which `bhk*Shape` variants actually appear in vanilla FNV assets, and in what proportion? A read-only asset census is needed before committing to a shape-conversion layer [N1][N5].
2. Which constraints appear in vanilla NIFs, and which are only present in records or unused classes? The reference exposes the loaders; the asset census decides priority [R5].
3. What is the retail default physics update mode, step base and time scale? The reference exposes the modes and the accumulator, but the setting values must be captured from the oracle or public configuration [R10].
4. Does retail run Havok single-threaded, continuous, or multithreaded? The game maps a setting to the simulation type; the actual setting value is not established [R1][R10].
5. What is the full layer/part/group table used by vanilla content and gameplay? The reference shows hard-coded layers for impulse scaling, telekinesis and queries; the rest needs a census [R11][R8].
6. Is any game path using Havok vehicles, or is `hkpVehicle*` dead middleware? The visible game code has no reference; an oracle scenario would settle it [R15].
7. Is debris ever collidable, or is it always a temporary visual object? The record and temp-effect classes expose no body; a retail observation should confirm [R6].
8. What tolerance counts as parity for character trajectories, ragdolls and stacked bodies? This must be fixed after a baseline capture, not guessed [O1].
9. Does OpenFNV need cross-platform bit determinism, or only repeatable local simulation for saves and tests? The answer decides whether Rapier's `enhanced-determinism` or Jolt's cross-platform mode is mandatory [P1][J1].
10. Will the project accept a C++ FFI dependency under its `unsafe` policy? If not, Jolt is excluded before technical evaluation [O2].
11. Can OpenFNV legally parse and convert MOPP data and packed Havok shapes without translating Havok code? This is a format/legal question, not a physics one [N2][O3].
12. How much of Havok's solver substep scaling and contact softening is observable in gameplay? If it is only visible in extreme stacks, the replacement can use a simpler stable solver [R10].
13. Does gameplay depend on exact contact callback order for sounds, damage and trap/water activation? The listener code suggests ordering matters; the oracle should test it [R8].
14. Which shape-key-to-material mapping is required for impact sounds and decals, and can it survive a MOPP-to-BVH conversion? [R7][R8]
15. How should per-cell worlds and world origins interact with a floating origin or large-world strategy? Havok uses per-cell worlds and a world origin; a backend with a single world needs an equivalent partition [R9].
16. Is save-game compatibility in scope for the Havok blob, or only for OpenFNV's own saves? The retail save stores a Havok blob and ragdoll data [R12].
17. Which Havok 7.1 behaviours have public documentation rather than only reference or oracle evidence? The 7.1 SDK documentation is not publicly hosted; the class contract here comes from the reference, so any unconfirmed API detail remains a hypothesis [R0][O1].

## Sources

- [I1] OpenFNV issue #8, "Research Havok replacement options": https://github.com/harzowl/openfnv/issues/8
- [R0] OpenFNV reference policy: [docs/parity/reference.md](../parity/reference.md)
- [R1] Reference reading: `bhkWorld`, `hkpWorld`, world batching, step simulation and the Havok vehicle/middleware class tree. See [docs/parity/reference.md](../parity/reference.md).
- [R2] Reference reading: `bhkRigidBody`, `bhkCollisionObject`, `bhkWorldObject`, `bhkEntity`, shape construction and body accessors.
- [R3] Reference reading: `bhkCharacterController`, `bhkCharacterProxy`, `hkpCharacterContext`, `hkpCharacterProxy`, `bhkCharacterListener`, `hkpSurfaceInfo`, character constants and support solve.
- [R4] Reference reading: `BGSRagdoll`, `BGSBodyPart(Data)`, `bhkRagdollController`, `hkaRagdollInstance`, `bhkRagdollTemplateData`, `RagdollAnimationData`, `RagdollFeedbackProfile`, actor ragdoll drive/IK paths.
- [R5] Reference reading: `bhk*Constraint` classes, constrained-body loading, limited-hinge motor use on biped limbs.
- [R6] Reference reading: `BGSDebris`, `BSTempEffectDebris`, body-part debris/gore fields, explosion debris spawn.
- [R7] Reference reading: `BhkPickData`, world/shape ray casts, linear casts, closest/all collectors, phantom penetration; query call sites.
- [R8] Reference reading: `FOCollisionListener`, `TESHavokUtilities`, impact/material/impulse paths, entity/trap/water/acoustic listeners.
- [R9] Reference reading: `TESObjectCELL` Havok initialisation, per-cell world creation, MOPP placement, listener registration, world origin, attach/detach.
- [R10] Reference reading: fixed-step delta accumulation, update modes, quick-sim cap, `StepSimulation`, solver scaling and character reference step.
- [R11] Reference reading: packed filter accessors, group filter behaviour, layer values used by gameplay and queries, biped layer predicate.
- [R12] Reference reading: `ExtraSavedHavokData`, `ExtraRagDollData`, `ExtraCollisionData`, `ExtraHavok`, save/load paths.
- [R13] Reference reading: `MobileObject` movement, character state ids, swim/fly/water handling, pitch/roll, chase-biped and support normal.
- [R14] Reference reading: LOS/VATS, camera caster, decal caster, projectile/arrow/missile, telekinesis and magic query paths.
- [R15] Reference reading: search of game-side code for `hkpVehicle`/vehicle-instance use; no game-side vehicle path was found.
- [N1] NifTools, NIF File Format Documentation, `bhkShape` and its child classes: https://www.niftools.org/nifxml/bhkShape.html
- [N2] NifTools, `bhkMoppBvTreeShape` (Bethesda extension of `hkpMoppBvTreeShape`, Havok-proprietary MOPP code): https://www.niftools.org/nifxml/bhkMoppBvTreeShape.html
- [N3] NifTools, `bhkPackedNiTriStripsShape` (Bethesda custom packed triangle strips): https://www.niftools.org/nifxml/bhkPackedNiTriStripsShape.html
- [N4] NifTools, `bhkListShape` (material/sound caveats, packed strips warning): https://www.niftools.org/nifxml/bhkListShape.html
- [N5] Blender NifTools add-on, collision object mapping for Oblivion, Fallout 3 and Fallout NV (box, sphere, capsule, convex vertices, MOPP): https://blender-niftools-addon.readthedocs.io/en/latest/user/features/collisions/collision_objects.html
- [H1] Havok Physics product page: cross-platform deterministic claim, character controllers, queries, continuous collision detection, performance claims, licensing: https://www.havok.com/havok-physics/
- [H2] Havok home page and FAQ: commercial licensing, evaluation, licensing scoped by project and platform: https://www.havok.com/
- [P1] Rapier user guide, Determinism (local vs cross-platform, `enhanced-determinism`, `simd8`, `parallel`): https://rapier.rs/docs/user_guides/rust/determinism
- [P2] Rapier user guide, Controllers (kinematic character, no rotational movement, vehicle controller): https://rapier.rs/docs/user_guides/rust/character_controller/
- [P3] Rapier user guide, Colliders (shape list, compound, collision/solver groups, custom hooks): https://rapier.rs/docs/user_guides/rust/colliders/
- [P4] Rapier user guide, Scene queries (ray, shape cast, nonlinear cast, projection, intersection, filters): https://rapier.rs/docs/user_guides/rust/scene_queries/
- [P5] Rapier user guide, Joints (fixed, spherical, revolute, prismatic, motors): https://rapier.rs/docs/user_guides/rust/joints/
- [P6] crates.io, `rapier3d` 0.36.1 metadata (Apache-2.0, edition, rust-version, features): https://crates.io/api/v1/crates/rapier3d/0.36.1
- [P7] docs.rs, `rapier3d` 0.36.1 feature flags (`enhanced-determinism`, `simd8`, `parallel`, `serde-serialize`): https://docs.rs/crate/rapier3d/0.36.1/features
- [J1] Jolt Physics, Architecture (bodies, shapes, constraints, character controllers, simulation step, deterministic simulation, save state): https://raw.githubusercontent.com/jrouwe/JoltPhysics/master/Docs/Architecture.md
- [J2] Jolt Physics, MIT licence: https://raw.githubusercontent.com/jrouwe/JoltPhysics/master/LICENSE
- [J3] Jolt Physics, Collision Filtering (object layers, broadphase layers, group filter, shape filter): https://raw.githubusercontent.com/jrouwe/JoltPhysics/master/Docs/Architecture.md
- [O1] OpenFNV parity rules: [docs/parity/README.md](../parity/README.md)
- [O2] OpenFNV contributing rules (dependency licence policy, `unsafe` policy): [CONTRIBUTING.md](../../CONTRIBUTING.md)
- [O3] OpenFNV legal notice (GPL-3.0-or-later, no game DLLs, reference is not a source tree): [LEGAL.md](../../LEGAL.md)
- [O4] OpenFNV dependency licence allowlist: [deny.toml](../../deny.toml)
- [O5] OpenFNV oracle run rules (headless, muted, captures outside the repository): [docs/parity/oracle-runs.md](../parity/oracle-runs.md)
