# Physics and collision

Research ticket #175. A hypothesis map of Fallout: New Vegas Havok 7.1 physics and collision, and the Rapier mapping for each part. It also states, up front, where exact solver output cannot match.

No retail runtime capture was made for this page, and no `[observed]` claim is added. Every ordering, constant or configured value that came from the local decompilation is tagged `[decomp lead]` and is a hypothesis, not a requirement. The original game, GECK, format documentation and public Havok and Rapier documentation are the authorities.

The general acceptance model, tolerance ladder and evidence rules live in [Acceptance](acceptance.md). The frame clock, random service and 32-bit hazards live in [Runtime](runtime.md). Water height precedence, exterior origin shifting and cell streaming live in [World](world.md). Static NIF collision parsing and shape composition live in [NIF collision](../formats/nif-collision.md). This page links those facts instead of repeating them.

Settled Phase 2 choices live in [ADR 0009](../adr/0009-engine-parity-contract.md); the open decisions below remain research gaps.

## Source and tags

- `[documented]` — owned by GECK, fopdoc, `nif.xml`, public Havok SDK/API documentation, Rapier documentation, or a public Fallout Wiki page.
- `[observed]` — reproduced in the retail game. This page adds no new captures.
- `[decomp lead]` — a **hypothesis** from the local decompilation. The cited unit or function only locates a lead. It is not authority, evidence, copied code or implementation guidance.
- `[hypothesis]` — unconfirmed and not tied to a decompilation lead.

No public Havok 7.1 user manual was found. The public Havok material used here is a later SDK copy, not the Fallout: New Vegas build and not a Bethesda document. It is used only for API semantics and defaults that the 7.1 API also exposes. FNV's configured values are separate claims and are tagged `[decomp lead]` or `[hypothesis]`.

## Scope

Physics parity is not one claim. It splits into layers:

| Area | Original mechanism | Rapier mapping | Exactness | Slice status |
| --- | --- | --- | --- | --- |
| Static world | Fixed `bhkRigidBody` plus MOPP-accelerated meshes | Fixed body plus trimesh, convex or primitive colliders | Exact after load; bounded under motion | Implemented for the fixed subset |
| Movable props | Dynamic and keyframed `bhkRigidBody` | Dynamic and kinematic bodies | Bounded; statistical in stacks | Not in the slice |
| Player and actors | `hkpCharacterProxy` phantom and state machine | Kinematic capsule and `KinematicCharacterController` | Bounded at a matched boundary | Player only, provisional |
| Ragdolls | Per-bone bodies plus Havok constraints | Dynamic bodies plus Rapier joints | Statistical | Not in the slice |
| Projectiles | Engine bodies and ray or shape casts | Rapier bodies and scene queries | Bounded impact; exact hit or miss on a fixture | Not in the slice |
| Explosions | Engine radial query and impulse | Rapier shape query and impulses | Bounded direction and speed; statistical on piles | Not in the slice |
| Water | Height plane, actor state and buoyancy listener | Game state plus forces | Bounded; statistical for floating props | Not in the slice |
| Traps | Scripted trigger phantoms and moving bodies | Sensor colliders and bodies | Bounded to one step | Not in the slice |
| Queries | Havok ray, shape and phantom queries | Rapier query pipeline | Exact boolean; bounded hit distance | Partly in the slice |

The current slice implements fixed world collision and a kinematic player. [ADR 0006](../adr/0006-physics-and-controller.md) explicitly leaves actors, triggers, water, phantoms, ragdolls, constraints and dynamic clutter out. The mapping below is a map, not a claim that the slice already behaves this way. This page does not claim current parity for any row; it records the mapping and the gaps.

## Collision shapes and layers

### Shape mapping

The static chain and its packed, strip, convex, primitive and transform shape mapping are already described in [NIF collision](../formats/nif-collision.md). This page only adds the parts that change for non-static bodies and the parity caveats.

| NIF shape or object | Non-static use | Rapier mapping |
| --- | --- | --- |
| `bhkPackedNiTriStripsShape`, `bhkNiTriStripsShape` | Dynamic prop, ragdoll or moving mesh | `trimesh` for fidelity; convex decomposition for stability; neither is exact |
| `bhkConvexVerticesShape` | Dynamic prop or bone | `convex_hull`; the Havok radius shell is not preserved |
| `bhkBoxShape`, `bhkSphereShape`, `bhkCapsuleShape`, `bhkCylinderShape` | Props, projectiles, bones | `cuboid`, `ball`, `capsule`, `cylinder` |
| `bhkMultiSphereShape` | Bones or simple props | compound of `ball` shapes |
| `bhkListShape`, `bhkConvexListShape` | Compound body | compound collider, or several colliders on one body |
| `bhkTransformShape`, `bhkConvexTransformShape` | Bone offset | child pose in the compound |
| `bhkAabbPhantom`, `bhkSimpleShapePhantom`, `bhkCachingShapePhantom` | Trigger or query volume | sensor collider with no rigid body |
| `bhkPCollisionObject`, `bhkSPCollisionObject` | Phantom-bearing collision object | sensor collider |
| `bhkBlendCollisionObject` | Blended actor or ragdoll collision | per-bone colliders |
| `bhkCollisionObject` | Normal body attachment | rigid body |
| `bhkMoppBvTreeShape` | Acceleration wrapper | unwrap and ignore the MOPP data; Rapier builds its own BVH |

Terrain collision is not a NIF shape. It is a Rapier heightfield built from `LAND` samples; the data and seam rules live in [NIF collision](../formats/nif-collision.md#terrain) and [World](world.md). `[documented: GECK, Exterior Cells]`

Two shape facts change behaviour, not just performance:

- A dynamic Havok body may use a packed triangle mesh. Rapier permits a trimesh on a dynamic body but documents that thin, non-convex meshes can trap other objects. A convex decomposition is more stable but is a different collision surface. Neither choice is exact.
- Havok's convex shapes carry a collision radius or shell; `bhkPackedNiTriStripsShape` also carries a radius and scale. Rapier's convex hulls have no equivalent per-shape shell unless the collider uses a round shape or contact skin. Treating the radius as scale is wrong; treating it as a Rapier border radius is an approximation. `[documented: nif.xml; Rapier colliders]` `[hypothesis]` The original radius is part of the effective surface.

### The filter word, and the 44-to-32 problem

The Havok filter is one 32-bit word: layer in bits 0–6, part in bits 8–12, group in bits 16–31, with `no collision`, `MOPP scaled` and `linked group` flags in the upper byte. The decoder is in [NIF collision](../formats/nif-collision.md#filters-layers-and-materials). Do not duplicate it here.

Rapier's `InteractionGroups` has 32 membership bits and 32 filter bits. The Fallout layer enum has 44 values, 0–43. **A one-bit-per-layer mapping is impossible.** There are three practical schemes, none exact for arbitrary content:

1. Compress the 44 layers into a smaller set of interaction classes, such as world, actor, projectile, trigger, water and query. Keep the original layer value on the collider as user data for gameplay queries.
2. Use a Rapier contact or intersection hook that reads the original 32-bit filter from collider user data and applies the full layer, part and group rule in code. This preserves the matrix but moves filtering out of the broad phase.
3. Split content across several physics worlds or query pipelines with different filters. This is exact per world but changes island and contact topology.

`[documented: Rapier colliders; nif.xml; fopdoc REFR]`

The part number is a hit location. Rapier has no per-collider part number; use one collider per part and collider user data, or read the contact's collider handle and map it to the body part. The group is a linked-group or ragdoll self-collision key. Rapier's collision groups can approximate it; joints can also disable contacts between their two bodies. `[documented: Rapier joints]` `[hypothesis]` The original group is used for ragdoll self-collision and linked references; the exact grouping rule is not public.

### Layer groups that matter

The numeric enum is owned by `nif.xml` and fopdoc. The semantic names and pass rules are owned by GECK. The groups below are the ones that change physics behaviour:

| Layers | Names | Documented pass rule | Physics role |
| --- | --- | --- | --- |
| 0 | Unidentified | No rule | Treat as a data error |
| 1 | Static | Nothing passes | Fixed world surface |
| 2 | AnimStatic | Doors and animated parts; enables navmesh obstacle cutting | Fixed or kinematic body |
| 3 | Transparent | Nothing passes except projectiles; actors see through | Fixed world surface; projectiles pass |
| 4 | Clutter | Pushable; mass 96 and above is unpushable by actors | Dynamic body |
| 5–7 | Weapon, Projectile, Spell | Weapon is see-through; projectile blocks everything; spell has no public pass rule | Projectile and spell bodies; query masks |
| 8 | Biped | Everything passes except projectiles | Actor capsules and ragdoll parts |
| 9–10 | Trees, Props | World geometry | Fixed or dynamic |
| 11 | Water | A collision surface; it blocks objects and reacts as water | Do not use as the actor's swim test; see water below |
| 12 | Trigger | Activator volume | Sensor |
| 13, 17 | Terrain, Ground | Nothing passes | Landscape body or heightfield; Ground is the landscape material layer |
| 14 | Trap | Actors can see through and detect | Trap body or trigger volume |
| 15 | NonCollidable | Nothing collides | Disabled collider |
| 16, 24 | CloudTrap, GasTrap | Hazard volumes | Sensor or hazard trigger |
| 18 | Portal | Culling volume | Not physics |
| 19–20, 25 | DebrisSmall, DebrisLarge, ShellCasing | Low-priority movable debris; shell casings are pass-through for actors and projectiles | Dynamic low-priority bodies |
| 21 | AcousticSpace | Audio volume | Not physics |
| 22 | ActorZone | Actors cannot pass; everything else can | Actor-only blocker |
| 23 | ProjectileZone | Everything passes except projectiles | Projectile-only blocker |
| 26, 28 | TransparentSmall, TransparentSmallAnim | Only projectiles with `Pass Through Small Transparent` pass; actors see through | Fixed surface, conditional projectile mask |
| 27 | InvisibleWall | Projectiles cannot pass; activation and looting pass through | Query and projectile blocker |
| 29 | DeadBip | Dead bodies and projectiles cannot pass; actors can | Ragdoll and corpse collision |
| 30 | CharController | Character controller volume | Not a world surface |
| 31 | AvoidBox | AI avoidance volume | Not physics |
| 32 | Collisionbox | Nothing passes | Collision helper; needs a data check before use |
| 33–43 | Camera, door, pick, LOS, path and custom query layers | Query-only | Rapier query filters, not simulation |

`[documented: GECK, Collision layer; fopdoc REFR; nif.xml]`

Some rows are deliberately narrow. The public page says a layer has a pass rule; it does not publish the complete pairwise matrix. The actor, projectile, line-of-sight and activation masks below are hypotheses until a retail probe confirms them.

### Candidate query masks

These are the masks to test, not settled values. Each is a hypothesis.

| Query | Likely include | Likely exclude | Notes |
| --- | --- | --- | --- |
| Player movement | 1, 2, 3, 4, 9, 10, 13, 14, 17, 22, 26, 27, 28 | 5–8, 11, 12, 15, 16, 18, 19, 20, 23, 24, 25, 29–31, 33–43 | Layer 22 blocks actors only; layer 27 is an invisible wall |
| Projectile flight | 1, 2, 4, 9, 10, 13, 14, 17, 26, 27, 28, 37 | 3 (projectiles pass), 11 (water is a surface, not a pass layer), 12, 15, 16, 22, 23, 24, 29, 30, 31 | Layer 26 and 28 only pass projectiles with the small-transparent flag |
| Line of sight | Opaque world and fixed bodies | 3, 26, 28 (actors see through), 12 (trigger), 15, 22, 23, 30, 31 | The public LOS function has special cases; see below |
| Activation pick | Camera and item pick layers, plus custom pick layers | Player capsule; non-interactive world still blocks the ray | `iActivatePickLength` default 150 |
| Explosion LOS | Opaque world and fixed bodies | Transparent layers; trigger volumes; the source body | `Ignore LOS Check` bypasses |
| Water | 11 for projectiles and props | 11 for the actor controller | The actor swims by height, not by the water collider |

`[hypothesis]`

## Static and dynamic bodies

### Motion types

`nif.xml` documents the motion system. The mapping is:

| `hkMotionType` | Meaning | Rapier body |
| --- | --- | --- |
| 0 Invalid | No motion | Reject or fixed |
| 1 Dynamic | Fully simulated | Dynamic |
| 2 Sphere inertia | Dynamic with a sphere inertia tensor | Dynamic with explicit mass properties |
| 3 Sphere stabilized | Softened sphere inertia | Dynamic; no exact equivalent |
| 4 Box inertia | Dynamic with a box inertia tensor | Dynamic with explicit mass properties |
| 5 Box stabilized | Softened box inertia | Dynamic; no exact equivalent |
| 6 Keyframed | Infinite mass, user-animated | Kinematic position-based |
| 7 Fixed | Static scene element | Fixed |
| 8 Thin box | Box inertia optimized for thin boxes | Dynamic cuboid; no specialized motion |
| 9 Character | Character controller motion | Kinematic capsule plus controller, not a dynamic body |

`[documented: nif.xml, hkMotionType]` `[hypothesis]` The Rapier column is the closest stock mapping, not an equivalence.

The distinction between motion type and inertia model matters. Rapier has dynamic, fixed and two kinematic types; it does not have a "stabilized" motion or a thin-box motion. Setting explicit mass properties reproduces the inertia tensor, not the stabilization behavior.

### Quality and response

`hkQualityType` sets collision priority and penetration tolerance. Fixed and keyframed bodies do not interact with each other. Debris can interpenetrate. Critical bodies are forced not to interpenetrate. Bullet bodies are fast-moving. `[documented: nif.xml, hkQualityType]`

Rapier has no quality tier. The nearest controls are:

| Havok quality | Rapier approximation |
| --- | --- |
| Fixed, Keyframed | Fixed or kinematic; contacts follow Rapier's body-type rules |
| Debris | Dynamic with a smaller contact skin or a solver group that allows overlap |
| Moving | Dynamic with default contacts |
| Critical | Dynamic with CCD and extra solver iterations |
| Bullet | Dynamic with CCD enabled and a small collider |
| Character | Character controller |
| Keyframed report | Sensor or collision events without solver forces |

`[documented: nif.xml; Rapier rigid bodies]` `[hypothesis]` The approximations are not equivalent. A quality tier changes contact generation and TOI, not just a flag.

`hkResponseType` is simpler:

- `RESPONSE_SIMPLE_CONTACT` — normal solid collision.
- `RESPONSE_REPORTING` — detect and report, do not resolve. Rapier sensor, or a collider with solver groups that suppress forces.
- `RESPONSE_NONE` — ignore. Rapier disabled collider.

### Body properties

`bhkRigidBodyCInfo` stores the values the solver consumes. The important ones are:

| Havok field | Default in the format | Rapier mapping |
| --- | --- | --- |
| Mass | 1 kg; zero means immovable | Fixed body or explicit mass |
| Inertia tensor | Stored explicitly | `MassProperties`; Rapier otherwise derives it from the shape |
| Center of mass | Stored | `MassProperties` center |
| Linear damping | 0.1 | `linear_damping` |
| Angular damping | 0.05 | `angular_damping` |
| Friction | 0.5 | collider `friction`; combine rule differs |
| Restitution | 0.4 | collider `restitution`; Rapier default is 0.0 |
| Max linear velocity | 104.4 | Rapier global cap; no per-body equivalent |
| Max angular velocity | 31.57 | Rapier global cap plus `allow_fast_rotation` |
| Penetration depth | 0.15 | Rapier contact skin or global allowed error |
| Deactivator type | Never | `can_sleep` |
| Solver deactivation | Off | No exact equivalent |
| Motion system | Dynamic | Body type |
| Quality type | Fixed | CCD and contact policy |

`[documented: nif.xml, bhkRigidBodyCInfo]`

Two defaults are easy to miss. Rapier's restitution default is zero, while the NIF default is 0.4. Rapier's damping defaults are zero, while the NIF defaults are 0.1 and 0.05. Copying the NIF values is necessary; assuming the engine defaults match is not.

Havok's damping is described as a fraction of velocity removed per second. Rapier applies a damping coefficient in its integrator. The coefficients are not the same mathematical object, so the same number will not produce the same decay curve. This is a bounded comparison, not an exact one. `[documented: nif.xml; Rapier rigid bodies]` `[hypothesis]` The exact Havok damping update is version-specific.

### Mass, pushing and the 95/96 conflict

GECK says most layers do not resist being pushed by actors, but an object becomes unpushable by actors at mass 96, and much harder to push at 48 or above. The INI setting `fMoveLimitMass` defaults to 95 and is described as the NIF mass at which an object becomes unpushable by the player or other actors. `[documented: GECK, Collision layer; Fallout Wiki, Fallout.ini]`

The two numbers conflict. It may be a strict greater-than comparison, a float rounding boundary, or two different limits. Probe it with masses 47, 48, 95 and 96.

Rapier's character controller does not push dynamic bodies unless the caller applies impulses from the collected collisions. `[documented: Rapier character controller]` A parity implementation therefore needs a push model, not just a mass threshold. The original proxy has `characterStrength` and `characterMass`; the defaults are infinite strength and zero mass, and the game may change them. `[documented: Havok SDK, hkpCharacterProxyCinfo]` `[hypothesis]` The configured values are not recovered.

Other documented switches:

- `bDisablePlayerCollision=0` — when 1, the player ignores all collision. `[documented: Fallout Wiki, Fallout.ini]`
- `bAddBipedWhenKeyframed=1` — actors are affected by physics while keyframed. The exact meaning is undocumented; it is a probe. `[documented: Fallout Wiki, Fallout.ini]` `[hypothesis]`
- `bPreventHavokAddAll`, `bPreventHavokAddClutter` — controls whether bodies are added to Havok. The names suggest global exclusions; the semantics are unconfirmed. `[documented: Fallout Wiki, Fallout.ini]` `[hypothesis]`

## Character controller

### Model

The original player is not a dynamic rigid body. It is a character proxy: a shape phantom, usually a capsule, moved by collision queries and a small constraint solver. The proxy exposes `checkSupport`, `integrate`, a manifold, `keepDistance`, `keepContactTolerance`, `maxSlopeCosine`, friction, character strength and character mass. `[documented: Havok SDK, hkpCharacterProxy]` FNV's controller wrapper inherits the proxy and a character context; the exact wrapper layout is a decompilation lead. `[decomp lead: bhkCharacterController]` `[hypothesis]`

Rapier's `KinematicCharacterController` is also a swept-shape move-and-slide controller, but it is a different implementation: shape casts, plane constraints, autostep, snap-to-ground and a query filter. `[documented: Rapier character controller]` The two are close enough to compare, not close enough to be identical.

Havok's character utilities add a state machine to the proxy. The exact states and transition order used by FNV are a decompilation lead. `[decomp lead: character controller units]` `[hypothesis]`

### Step rules

Havok's proxy has no `maxStepHeight` parameter. `[documented: Havok SDK, hkpCharacterProxy]` A capsule can slide over a low obstacle because of its rounded bottom; whether it climbs depends on the contact normal, the max slope, the keep distance and the cast iterations. The public proxy exposes no separate step height, and the units consulted do not expose one in the wrapper. `[decomp lead: bhkCharacterController]` `[hypothesis]` Whether FNV adds a game-side step probe is unconfirmed.

Rapier's autostep is a different rule: if the obstacle is lower than `max_height`, has at least `min_width` free space on top, and the character was grounded before the obstacle, Rapier teleports the capsule on top. `[documented: Rapier character controller]` It can be disabled for dynamic bodies.

Consequences:

- A 32-unit step height in the slice is a guess, not a documented FNV value. It is provisional under [ADR 0006](../adr/0006-physics-and-controller.md).
- Rapier can step onto a surface that Havok's capsule would slide around, and the reverse, near the height and width boundaries.
- The comparison must be pass/fail on a stair fixture, not a numeric step-height equality.

### Slope rules

Havok's `m_maxSlope` is an angle. `m_maxSlopeCosine` is its cosine. If the surface is steeper than the limit, `checkSupport` returns unsupported and `integrate` adds a vertical plane that blocks movement up the slope. The default is 90 degrees, which disables the feature; the game must set a smaller value. `[documented: Havok SDK, hkpCharacterProxyCinfo]`

Rapier has two angles: `max_slope_climb_angle` and `min_slope_slide_angle`. Setting both equal makes the climb and slide boundaries coincide, which is the closest mapping to one Havok limit. `[documented: Rapier character controller]`

The FNV angle is not public. It is not a GMST in the documented setting list. Probe ramps at several angles and record the exact pass/fail boundary. The slice's 45 degrees is provisional.

### Snap and support

Havok's proxy keeps a small gap: `keepDistance` defaults to 0.05 and `keepContactTolerance` to 0.1 in the public SDK. It does not teleport the character down. Support comes from `checkSupport`, which checks the geometry immediately around the character and does not consider velocity. `[documented: Havok SDK, hkpCharacterProxyCinfo; hkpCharacterProxy]`

Rapier's `snap_to_ground` is a discrete rule: if the character starts grounded, moves slightly down, and ends within the snap distance of the ground, Rapier teleports it down. `[documented: Rapier character controller]`

These are not equivalent:

- Havok can remain supported on a step-down while the capsule is still within the keep distance; Rapier may report airborne until the snap rule fires, or snap when Havok would fall.
- A large Rapier snap distance hides small drops that Havok would simulate.
- The slice's 16-unit snap distance is provisional.

Probe a staircase down, a ledge, a steep ramp and a triangle seam. Compare grounded transitions, not just final position.

### Movement numbers

The controller consumes game settings and actor values. The documented inputs are:

| Setting | Default | Role |
| --- | --- | --- |
| `fMoveBaseSpeed` | 77 | Base walk speed |
| `fMoveRunMult` | 4.0 | Run multiplier |
| `fMoveSneakMult` | 0.57 | Sneak multiplier |
| `fMoveNoWeaponMult` | 1.1 | Holstered or unarmed multiplier |
| `fMoveOneCrippledLegSpeedMult` | 0.85 | One crippled leg |
| `fMoveTwoCrippledLegsSpeedMult` | 0.75 | Two crippled legs |
| `fMoveHeavyArmorPenalty` | 0.15 | Heavy armor penalty |
| `fMoveMediumArmorPenalty` | 0.075 | Medium armor penalty |
| `fMove2HBigPenalty` | 0.1 | Large two-handed weapon penalty |
| `fMove2HRPenalty` | 0.1 | Other two-handed weapon penalty |
| `fJumpHeightMin` | 64 | Jump height input |
| `fJumpSwimmingMult` | 2.0 | Swim jump multiplier |
| `fJumpAnimDelay` | 0.75 | INI delay before the jump animation |
| `fMoveSwimWalkBase` | 0.5 | Swim walk base |
| `fMoveSwimRunBase` | 0.5 | Swim run base |
| `fMoveSwimWalkAthleticsMult` | 0.02 | Swim walk athletics term |
| `fMoveSwimRunAthleticsMult` | 0.1 | Swim run athletics term |
| `fCharControllerWarpDistSqr` | 6000000 | INI warp threshold; semantics undocumented |

`[documented: GECK, Complete List of GameSettings; GECK, Movement Settings; Fallout Wiki, Fallout.ini]`

The speed is not one setting. The public formula combines the base speed, `SpeedMult`, armor and weapon penalties, crippled legs, sneak, holstered state, combat state and perk modifiers. `[documented: Fallout Wiki, Movement Speed Formula]` The exact formula belongs with the movement rules, not this page. The physics page owns the resulting horizontal velocity, the collision response and the step and slope limits.

The slice's current movement values are provisional under [ADR 0006](../adr/0006-physics-and-controller.md). They are not the documented GMSTs and are not parity evidence.

### Gravity and jump

There is no public `fGravity` game setting in the documented list. `fJumpHeightMin` is a height input, not an impulse. The original computes a jump velocity from the height and the effective gravity; the exact conversion is not documented. `[hypothesis]`

Probe both:

- Drop an actor from a known height and fit the fall curve.
- Jump from rest and measure the apex and the time to land.

Do not infer retail gravity from the Havok world constructor. The constructor's default is a Havok default, not necessarily the game's configured value. `[decomp lead: hkpWorldCinfo constructor]` `[hypothesis]`

## Water and traps

### Water

Water is a height plane plus a water type, not a fluid solver. The height precedence and the water type inheritance are in [World](world.md#water). Do not duplicate them here.

The water collision layer is a surface. GECK says it blocks objects and reacts like water; it is not the switch that makes an actor swim. The actor's swim state comes from the water height and the actor's position. `[documented: GECK, Collision layer; GECK, WaterType]` `[hypothesis]` The exact submersion test and the floating band are unconfirmed.

The actor's water state has these documented inputs:

- `fActorSwimBreathBase` 10 seconds, `fActorSwimBreathDamage` 0.2, `fActorSwimBreathMult` 0.5.
- The `WaterBreathing` actor value prevents drowning.
- `fSwimRadiationDamageMult` 0.1 and `fWadeRadiationDamageMult` 0.1.
- `fJumpSwimmingMult` 2.0.
- Water type damage per second, or an actor effect. Vanilla water types use radiation effects rather than the damage field.

`[documented: GECK, Complete List of GameSettings; GECK, WaterType; GECK, Stats List]`

Dynamic props in water are a separate problem. The settings named `fBuoyancyDirt`, `fBuoyancyMetal`, `fBuoyancyWood` and the other material names are the only public hint at per-material buoyancy, with `fBuoyancyMultBody` and `fBuoyancyMultExtremity` as scale terms. `[documented: GECK, Complete List of GameSettings]` The decompilation suggests a water listener applies a force from the submerged fraction and the material. `[decomp lead: water listener]` `[hypothesis]` The force formula, submersion point and damping are not public. Rapier has no buoyancy; a body in water needs an explicit force each step.

The setting `fExplosionWaterRadiusRatio=0.1` suggests the underwater blast radius is scaled; the consumer is unconfirmed. `[documented: GECK, Complete List of GameSettings]` `[hypothesis]` Treat it as a probe.

The physics mapping is therefore:

- Actor: kinematic controller, swim state, height test, reduced or neutral gravity, jump multiplier, drowning and radiation timers. No rigid body and no fluid.
- Prop: dynamic body plus an explicit buoyancy force and drag. This can be bounded, not exact.
- Projectile: include the water layer, apply a water impact effect and stop or slow according to the projectile type. The layer is a surface, not a pass-through.

### Traps

Most traps are activators with scripted trigger volumes. Tripwires, pressure plates and bear traps use a trigger volume, usually a phantom on layer 12. Swinging traps are built from dynamic bodies and constraints. Mines are placed projectiles. `[documented: GECK, Collision layer; GECK, Explosion; GECK, Projectile; Fallout Wiki, Fallout: New Vegas traps]` `[decomp lead]` `[hypothesis]` The layer and constraint layout are data facts to verify per model.

The physics mapping is:

| Trap kind | Physics part | Rapier part |
| --- | --- | --- |
| Tripwire, pressure plate, bear trap | Trigger phantom, layer 12 | Sensor collider; overlap events |
| Cloud trap, gas trap | Hazard volume, layers 16 and 24 | Sensor or trigger volume |
| Swinging log, I-beam, engine block | Dynamic bodies and constraints | Dynamic bodies and joints |
| Mine | Placed projectile with proximity or timer | Dynamic body or static placed body; trigger query |
| Rigged gun or terminal | Scripted activation | Game rule, not physics |

`[documented: GECK, Collision layer]` `[hypothesis]` The exact layer of every trap volume and the pass rule for layer 14 need a data and oracle check.

Trap damage, disarm chance and Light Step are gameplay, not solver behaviour. The physics page only owns the trigger overlap and the moving body. Exact trigger timing can differ by one physics step because the actor capsule and the phantom volume are different shapes.

## Projectiles and explosions

### Projectile types

`PROJ` documents five types. `[documented: GECK, Projectile; fopdoc PROJ]`

| Type | Behaviour | Rapier mapping |
| --- | --- | --- |
| Missile | Travels forward; gravity field applies; can be hitscan | Dynamic or kinematic body plus a swept shape or CCD |
| Lobber | Thrown, bounces; uses bouncy multiplier | Dynamic ball or body with restitution |
| Beam | Hits instantly regardless of speed | Ray cast |
| Flame | Missile that is not stopped by actors | Shape cast that ignores actor colliders |
| Continuous Beam | Likely unused development leftover | Ignore unless data proves otherwise |

The projectile fields that change physics are speed, gravity, range, impact force, hitscan, `Pass Through Small Transparent`, and the bouncy multiplier. The explosion fields are separate.

### Flight

A missile with gravity is a ballistic body. It needs the same gravity as the actor world and a swept query or CCD so it cannot tunnel through a thin wall. `[documented: GECK, Projectile; Rapier rigid bodies]`

A lobber is a dynamic body. Its bounce comes from restitution and the bouncy multiplier. Havok's restitution and Rapier's restitution combine differently, so the same number does not guarantee the same bounce. `[documented: nif.xml; Rapier colliders]` `[hypothesis]` The bouncy multiplier is applied to the body restitution, not to the collider pair.

A hitscan projectile is a ray. The hit is found immediately, but damage is delayed by distance divided by speed. `[documented: GECK, Projectile]` This is a game rule, not physics. It means a visible tracer and a damage event can be in different frames.

A beam is a ray with no flight time. A flame is a missile that passes through actors; use a filter that excludes the biped layer for the flame's flight query, then apply the flame effect separately.

`Impact Force` is the projectile's push on the body it hits. The field is documented; its unit, its falloff and whether it is an impulse or a force are not. `[documented: GECK, Projectile]` `[hypothesis]` Map it to an impulse at the hit point and calibrate it against a known mass.

### Explosions

An explosion has force, damage, radius, image-space radius, an orientation rule, radiation, knockdown and an optional placed impact object. `[documented: GECK, Explosion; fopdoc EXPL]`

The flags that change physics are:

- `Always Uses World Orientation` — align the blast to the ground.
- `Ignore LOS Check` — do not block damage by a line-of-sight ray.
- `Push Explosion Source Ref Only` — push only the source, used by destruction data.
- `Ignore Imagespace Swap` — presentation only.

`[documented: GECK, Explosion; fopdoc EXPL]`

The original explosion behaves as a radial query plus an impulse and a damage pass. `[hypothesis]` Rapier's nearest primitives are:

- `intersect_shape` with a ball of the explosion radius to find bodies and colliders.
- `cast_ray` or `cast_shape` for the LOS test.
- `apply_impulse_at_point` for dynamic bodies.
- A separate gameplay damage pass for actors, knockdown, radiation and enchantment.

`[documented: Rapier scene queries; Rapier rigid bodies]`

The force falloff is not public. The documented settings `fExplosionMaxImpulse=8000`, `fExplosionForceMultLinear=1`, `fExplosionForceMultAngular=1`, `fExplosionForceClutterUpBias=0.5` and `fExplosionForceKnockdownMinimum=0.15` constrain it, but the formula is a hypothesis. `[documented: GECK, Complete List of GameSettings]` `[hypothesis]`

The explosion orientation changes the impulse direction. A beam explosion is normal to the surface it hits; a missile explosion is at right angles to its angle of incidence; a world-oriented explosion is aligned to the ground. `[documented: GECK, Explosion]` This is a concrete, testable rule and should be reproduced before the falloff is tuned.

`fExplosionLOSBuffer=6` and `fExplosionLOSBufferDistance=24` suggest a buffer around corners or a raised ray origin. `[documented: GECK, Complete List of GameSettings]` `[hypothesis]` The geometry is undocumented; probe a target behind a low wall.

Explosion knockdown has a documented formula:

`Knockdown Chance = (Health Damage * fKnockdownDamageMult + fKnockdownDamageBase) / (fKnockdownAgilMult * (Agility * 10) + fKnockdownAgilBase)`

`[documented: GECK, Explosion Knockdown Formula]` This is a combat rule, not a solver rule. It belongs with combat parity, but the physics page should expose the damage and the hit set it consumes.

### Timing

The original can emit a projectile hit, an explosion and script effects around one hit. The public `OnHit` block does not define a single cross-effect frame order. `[documented: GECK, OnHit]` Capture the observable event stream; do not infer the order from the solver.

Rapier's contact events and query results are available after the step. If damage is applied in the same step as the physics query, the event order will differ. Compare event order at a named boundary, not at an arbitrary frame.

## Raycasts and line of sight

### Query primitives

Rapier provides ray casts, shape casts, point projection, shape intersection and query filters. `[documented: Rapier scene queries]` The original uses the same family of queries through Havok. The physical results should agree on large, opaque geometry; they will not agree on triangle edges, thin shapes or filtered layers.

Use the query filter that belongs to the gameplay question:

- Activation pick: camera or eye ray, item and camera pick layers, `iActivatePickLength=150`.
- Projectile hit: projectile mask, plus the small-transparent rule.
- Line of sight: actor eye to target, with the FOV rule.
- Explosion LOS: blast point to actor, with the optional buffer.
- Camera collision: camera sphere cast, not the player capsule.

`[documented: GECK, Complete List of GameSettings]` `[hypothesis]` The exact masks are listed as candidate masks above.

### Line-of-sight rules

GECK's `GetLineOfSight` is not a plain occlusion ray. `[documented: GECK, GetLineOfSight]`

- It can only be called on actors.
- A non-player actor only accepts another actor as the target. A non-actor target returns false.
- The player's call uses the camera, not the player character. In third person it can see objects behind the player.
- The field of view is plus or minus 95 degrees from the observer's forward axis.
- A disabled target returns false.
- Trigger volumes and collision volumes can return true when they are in the field of view, even though they are not visible.
- Transparent and transparent-small layers are see-through for actors.

The physical implementation therefore needs more than `cast_ray`: a field-of-view test, a target validity test, a special case for the player camera, and a filter that treats transparent and trigger content correctly. `[hypothesis]` The exact occlusion set for the LOS layer and invisible walls is unconfirmed.

### Exactness

Ray and LOS parity is achievable as a boolean on a fixture set. It is not achievable as an exact hit point on arbitrary triangle meshes:

- The ray origin differs: eye, camera, muzzle, explosion point or projectile centre.
- The target shape differs: actor capsule, ragdoll bone, render bounds or collision mesh.
- The filter differs: transparent, trigger and invisible-wall rules are special cases.
- The triangle mesh differs: MOPP source triangles versus Rapier's trimesh, plus degenerate triangle removal.
- The query timing differs: before or after the step.

Compare hit/miss and the owning reference first, then hit distance with a bounded tolerance.

## Islands, sleep and stepping

### Havok islands and deactivation

Havok groups touching bodies and constraints into simulation islands. Fixed bodies live in a fixed island. Islands merge and split as contacts change, and deactivation is decided per island. `[documented: Havok SDK, hkpWorldCinfo]`

The public SDK documents the deactivation model:

- A body is deactivated if it stays inside a sphere of radius `m_deactivationReferenceDistance` for about 20 frames, or four times that radius for about 80 frames.
- It is checked every fourth frame for the high-frequency test and every sixteenth frame for the low-frequency test.
- `m_enableDeactivation` defaults to true.
- `m_enableSimulationIslands` defaults to true.
- `m_minDesiredIslandSize` defaults to 64.

`[documented: Havok SDK, hkpWorldCinfo]`

The local decompilation reports the retail Havok 7.1 world constructor using the same island size of 64, four solver iterations, one solver microstep, a collision tolerance of 0.1 and a solver damping of 1.0 rather than the later SDK default 0.6. `[decomp lead: hkpWorldCinfo constructor]` `[hypothesis]` These are configured values, not proof of retail behaviour.

### Rapier islands

Rapier also groups bodies into islands. A Rapier island is a connected component of the touching-contact and joint graph. Sleep is decided per island: an island falls asleep when every body has been sleep-eligible long enough, and wakes as a unit. `[documented: Rapier, IslandManager]`

The differences that matter:

- Havok's deactivation has explicit high and low frequency windows and a reference distance. Rapier uses a per-island sleep-eligibility timer.
- Havok can keep sparse islands larger for multithreading. Rapier merges eagerly and splits lazily.
- A fixed body in Havok has a special fixed island. Rapier treats fixed bodies as non-sleeping supports.
- The solver order inside an island is implementation-specific. Two engines will diverge even with the same island membership.

Exact sleep and wake frames are not a reasonable parity target. Compare the settled set after a fixed observation window, and the fact that a force wakes the whole connected group.

### Stepping

The game clock and the physics clock are different. [Runtime](runtime.md#fixed-and-variable-update) maps the frame clock, the variable delta and the physics accumulator. Do not duplicate that model here.

**Status: hypothesis.** The physics substep model below is a decompilation lead.

The physics-specific facts are:

- The physics accumulator caps at 166.67 ms. `[decomp lead: bhkWorld::SetDeltaTime]`
- In one mode it uses a base step times a time multiplier and runs at most three substeps.
- In another it uses a 1/120 s threshold and divides the accumulator across at most three steps.
- A quick-simulate call limits it to one step.
- A single-step mode runs one step of the full delta.
- A chase mode moves the step size toward the accumulator. `[decomp lead: bhkWorld::SetDeltaTime]`

The documented INI defaults are contradictory:

- `fMaxTime` is 0.016 in one public table and 0.0137652 in the GECK INI page.
- `iSimType` is 1.
- `iMinNumSubSteps` is 8 and `fTimePerSubStep` is 0.008 in the Fallout Wiki table.

`[documented: GECK, INI Settings; Fallout Wiki, Fallout.ini]` `[hypothesis]` The mapping between these settings and the decompilation's modes is not established. `iSimType=1` may select the adaptive path, but that is a lead, not a confirmed rule. `[decomp lead: bhkWorld::SetDeltaTime]`

The slice uses a fixed 60 Hz step under [ADR 0006](../adr/0006-physics-and-controller.md). That is a deliberate divergence from a variable or substepped original. It is acceptable only if every physics scenario is compared at matched boundaries and the known difference is recorded.

### World origin and precision

[World](world.md#grid-array-rotation) records that the exterior world is moved to the current grid centre; the stated reason is to keep Havok broadphase coordinates small. Rapier uses absolute f32 positions in the physics world. If OpenFNV keeps world coordinates without an origin shift, collision and contact precision will differ at large cell coordinates.

A parity harness should compare poses in cell-local or origin-shifted coordinates, and record the shift. Two runs with different shifts are not the same scenario.

### Determinism

Rapier is locally deterministic by default: the same build, same initial conditions and same insertion order produce the same result on the same machine. Cross-platform determinism requires the `enhanced-determinism` feature and IEEE-754-compliant floating point. `[documented: Rapier determinism]`

Even with `enhanced-determinism`, Rapier is not deterministic against Havok. The solver, contact generation, integration, constraint rows and floating-point order are different. The retail executable is 32-bit; the decompilation reports SSE solver paths. The 32-bit hazards are in [Runtime](runtime.md#64-bit-hazards). `[decomp lead]` `[hypothesis]` The INI default `iNumHavokThreads=1` reduces but does not prove determinism. `[documented: Fallout Wiki, Fallout.ini]` `[hypothesis]` Random debris and projectile spread add another non-deterministic input, mapped in [Runtime](runtime.md#random-numbers).

## Ragdoll constraints

### Data

A skeleton NIF carries a `bhkBlendCollisionObject` on the bones. Each bone is a `bhkRigidBody` with a capsule, sphere or convex shape. The constraints are `bhkRagdollConstraint`, `bhkLimitedHingeConstraint`, `bhkHingeConstraint`, `bhkPrismaticConstraint`, `bhkBallAndSocketConstraint` and `bhkStiffSpringConstraint`, sometimes wrapped in `bhkMalleableConstraint`. `[documented: nif.xml; GECK, Ragdoll Template]`

Ragdoll templates are `.rdt` files with `bhkRagdollTemplate` and `bhkRagdollTemplateData` blocks. They override mass, restitution, friction, radius, material and constraints per bone. `[documented: GECK, Ragdoll Template]` GECK also says ragdoll templates do not work correctly in Fallout 3 and New Vegas. `[documented: GECK, Armor]` Do not assume the overrides are active. The failure mode is a probe and an open decision.

`.psa` files are `bhkPoseArray` payloads used for ragdoll death poses. [Formats and DLC](formats-dlc.md) owns that fact.

### Constraint mapping

| Havok constraint | Fields | Rapier mapping |
| --- | --- | --- |
| Ball and socket | Two pivots | `SphericalJoint` |
| Hinge | Two pivots, one axis | `RevoluteJoint` |
| Limited hinge | Hinge plus min and max angle | `RevoluteJoint` with limits |
| Prismatic | Two pivots, axis, limits | `PrismaticJoint` with limits |
| Stiff spring | Two pivots, fixed length | `SpringJoint` with a rest length; softer than Havok's rigid distance |
| Ragdoll | Twist, plane and motor axes; cone, plane and twist limits; max friction | `GenericJoint` with angular limits, or a custom constraint; no exact cone-twist joint |
| Malleable | A wrapped constraint plus strength | Wrapped joint plus a strength or break threshold |
| Breakable | A wrapped constraint plus a break impulse | Joint removal after a measured impulse; no built-in break |

`[documented: nif.xml; GECK, BhkRagdollConstraint; Rapier joints]` `[hypothesis]` The Rapier column is the closest stock mapping, not an equivalence.

### Limits and motors

A Havok ragdoll constraint allows a cone around the twist axis, two plane angles and a twist range. The allowed volume is a main cone with two orthogonal cones subtracted. `[documented: nif.xml, bhkRagdollConstraintCInfo]` Rapier's `GenericJoint` limits are per-axis angular limits. A box in three Euler angles is not the same region as a cone with subtracted cones. Near the limits, a ragdoll will take a different pose even when both joints are "at the limit."

Havok ragdoll constraints also have `Max Friction` and an optional motor. The GECK page describes the friction as stiffness; a motor disables it. `[documented: GECK, BhkRagdollConstraint]` Rapier motors are PD controllers with stiffness, damping and a maximum impulse. `[documented: Rapier joints]` The parameters are not interchangeable.

GECK says ragdoll restitution is near nonfunctional in New Vegas. `[documented: GECK, Ragdoll Template]` Using the stored restitution as a Rapier restitution would add bounce the original does not have. Treat it as a known divergence or set it to zero after a probe.

### Death and settle

On death, the animated or keyframed bodies become dynamic and the constraints take over. The original can keep the pre-death velocity. `[hypothesis]` The exact activation frame, the momentum transfer and the pose blend are not public.

Exact ragdoll poses cannot match. The comparison must be statistical:

- Center of mass within a bounded distance.
- Bone directions within a bounded angle.
- No self-intersection beyond a bounded penetration.
- Settle time and final contact set.
- No limb separation beyond a joint gap.

The acceptance tolerances are in [Acceptance](acceptance.md#tolerances); the physics-specific starter values are below.

## Observable tolerances

Use the general ladder in [Acceptance](acceptance.md#tolerances). The channels below are the physics-specific additions. All values are starter values and must be calibrated with the acceptance procedure.

| Channel | Exact | Bounded | Statistical |
| --- | --- | --- | --- |
| Static collider pose | 0.01 game units, 0.0001 rad | 0.5 game units, 0.01 rad | — |
| Dynamic body at rest | — | 0.5 game units, 0.01 rad after settle | Distribution over 20 drops |
| Character endpoint | — | 0.5 game units at a matched boundary | Distribution over routes |
| Walk or run speed | — | 1 percent over one second | — |
| Slope limit | Pass/fail at fixture angles | Plus or minus 2 degrees | — |
| Step height | Pass/fail at fixture heights | Plus or minus 2 game units | — |
| Grounded transition | — | One fixed step | Airborne-frame count |
| Projectile impact | Hit or miss on a fixture | Point within 1 game unit per 1000 units travelled; time within one step | Impact distribution |
| Explosion impulse | — | Direction within 5 degrees; speed within 10 percent | Impulse distribution |
| Ray or LOS | Boolean on a fixture | Hit distance within 0.5 game units | — |
| Ragdoll settle | — | Center of mass within 10 game units; bone direction within 10 degrees | Pose distribution |
| Sleep or wake | — | Settled set after 2 seconds | Wake-frame distribution |
| Penetration | — | At most 1 game unit | Maximum distribution |

The position and rotation floors come from [Acceptance](acceptance.md#tolerances). The physics additions are hypotheses until an oracle run calibrates them. A tolerance is never widened to make a red run green.

## Where exact solver output cannot match

This is the direct answer to the ticket. The following cannot be exact, even with a perfect data reader and a correct layer map:

1. **Contact impulse sequences.** Havok and Rapier both use iterative projected solvers, but the constraint rows, ordering, warm-starting, stabilization and contact reduction differ. Two boxes resting on a floor can have the same pose and different contact impulses. A stack diverges after a few steps.
2. **Contact manifolds.** Havok uses a collision tolerance of 0.1 Havok units and its own manifold reduction. Rapier uses predictive contacts, a geometric slop, contact clustering and a friction model with different defaults. The number and position of contact points differ, especially on triangle meshes, edges and compound shapes.
3. **Integration and substeps.** The original uses a variable or adaptive physics delta with up to three substeps and a 166.67 ms cap. Rapier uses a fixed step in the slice. The same input can produce different trajectories after one frame, not just after a minute.
4. **Shape approximation.** MOPP source triangles, packed sub-shapes, convex radii and Havok's shape margins are not the same as a Rapier trimesh, convex hull and contact skin. A dynamic packed mesh forced into a convex decomposition changes the surface; keeping the trimesh changes stability.
5. **Ragdoll limits.** Havok's cone, plane and twist limits are not Rapier's per-axis angular limits. The feasible joint volume differs near the limit, so the ragdoll takes a different pose.
6. **Joint motors and friction.** Havok position and velocity motors, max friction and malleable strength are not Rapier PD motors and joint limits. The same numeric parameter does not produce the same force.
7. **Islands and sleep.** Havok's high and low frequency deactivation, reference distance and sparse islands are not Rapier's per-island sleep timer. A body can be awake in one engine and asleep in the other, which changes whether a later force moves it.
8. **CCD and TOI.** Havok uses TOI thresholds and quality types; Rapier uses motion clamping, automatic CCD against fixed bodies and per-body CCD against dynamic bodies. A fast projectile can hit at a different time or miss a thin wall in one engine.
9. **Floating point and build.** The retail build is 32-bit; the decompilation reports SSE solver paths. Rapier runs on 64-bit Rust with a different math library. `[decomp lead]` `[hypothesis]` `enhanced-determinism` makes Rapier reproducible across platforms; it does not make Rapier equal to Havok.
10. **Random inputs.** Debris, fragment spread, flame scatter and some projectile effects consume the game random service. Its algorithm and streams are unconfirmed in [Runtime](runtime.md#random-numbers). Even a perfect solver cannot reproduce an unknown random draw.
11. **World origin and scale.** Havok coordinates are moved with the exterior grid; Rapier uses f32 world positions. A different origin shift changes rounding and contact order. Rapier's metre-tuned tolerances also need a `length_unit` that matches the game unit scale, where one Havok unit is seven game units; otherwise every normalized threshold is at the wrong size. `[documented: Rapier integration parameters; NIF collision]` See [units and coordinates](../formats/nif-collision.md#units-and-coordinates).

What can be exact or bounded:

- **Exact after load:** collider count, body type, layer value, filter word, shape kind, mass, friction, restitution, static pose, water height and enabled state.
- **Exact on a fixture:** ray hit/miss, LOS boolean, activation target, trigger enter/exit set, blocked or unblocked route, slope pass/fail at a chosen angle, step pass/fail at a chosen height.
- **Bounded:** a single body's rest pose, a character endpoint at a matched boundary, a projectile impact point, an explosion impulse direction, a ray distance.
- **Statistical:** stacks, ragdoll poses, debris fields, multi-body explosions, sleep and wake frames, repeated projectile scatter.

A release that claims physics parity must say which of these four classes each scenario uses. "It feels the same" is not a physics result.

## Candidate checks before design

Each probe is small and produces one observable.

1. **Slope boundary.** Place ramps at 35, 40, 45, 50 and 55 degrees. Walk up and stand still. Record the pass/fail and slide direction. Confirms the max slope and the slide rule.
2. **Step boundary.** Use steps of 8, 16, 24 and 32 game units. Walk into each at walk and run speed. Confirms the effective step height and whether speed changes it.
3. **Step down and snap.** Walk down a staircase with 8 and 16 unit risers. Record airborne frames and the vertical trajectory. Confirms the keep-distance and snap behaviour.
4. **Ledge and seam.** Walk off a ledge and across a triangle seam. Record the grounded transition and any jitter. Confirms support and contact stability.
5. **Water entry.** Walk into water at a known height. Record the frame the swim state starts, the floating height and the exit frame. Confirms the actor water test and the water layer exclusion.
6. **Water prop.** Drop a wooden crate and a metal barrel into water. Record the sink or float behaviour. Confirms the buoyancy material settings.
7. **Projectile impact.** Fire a missile at a wall at several ranges. Record the impact point and the damage frame. Confirms the flight and the hitscan timing.
8. **Lobber bounce.** Throw a grenade at a known surface. Record the first three bounce positions. Confirms restitution and the bouncy multiplier.
9. **Explosion impulse.** Place a light crate at a fixed distance from a blast. Record its velocity and direction. Confirms the force falloff and orientation.
10. **Explosion LOS.** Put a target behind a low wall and a target in the open. Compare damage. Confirms the LOS buffer and `Ignore LOS Check`.
11. **LOS layers.** Test an actor behind transparent geometry, a trigger volume, an invisible wall and a line-of-sight layer. Record the boolean. Confirms the LOS mask and the special cases.
12. **Activation pick.** Test an item behind an invisible wall and behind transparent glass. Record the crosshair target. Confirms the pick mask.
13. **Mass threshold.** Push or shoot objects with masses 47, 48, 95 and 96. Record whether the actor moves them. Confirms the 95/96 conflict.
14. **Ragdoll drop.** Drop a human ragdoll from a fixed pose onto a flat floor. Record the settle pose, joint gaps and self-intersections. Confirms the constraint mapping and the restitution divergence.
15. **Sleep and wake.** Let a stack settle, then hit one body. Record when the stack moves. Confirms the island wake rule.
16. **Layer matrix.** Put one fixture on each relevant layer. Send an actor, a projectile, a ragdoll and a camera ray at it. Record pass, block and detect. Confirms the pairwise matrix that the layer page does not publish.
17. **Substep count.** Hold a known input and record the position after one frame at 30, 60 and 120 fps. Confirms whether the original adapts or substeps and whether the slice's fixed step is within a bounded comparison.

## Open decisions

1. **Physics rate.** Is a fixed 60 Hz Rapier step acceptable for all physics acceptance, or must the original variable and substepped model be reproduced? If fixed, every scenario must state the known difference.
2. **World scale.** Does the Rapier world use game units with `length_unit` set to the game-units-per-metre scale, or convert to metres at the seam? The answer changes every normalized tolerance.
3. **Layer representation.** Which of the three 44-to-32 schemes is the long-term design: compressed classes, a custom filter hook, or separate worlds? The choice affects broad-phase cost and exactness.
4. **Dynamic content scope.** Are movable clutter, keyframed doors, swinging traps and dynamic debris in scope for the first physics parity milestone, or only fixed world plus the player?
5. **Character limits.** What are the retail step height, max slope and keep or snap distance? No public values were found; they need a probe.
6. **Gravity and jump.** What is the effective retail gravity, and how is `fJumpHeightMin` converted to an impulse? The public settings do not settle it.
7. **Water model.** Is actor swimming a pure state machine with no buoyancy, or is there a buoyancy force on the controller? What is the exact submerged test?
8. **Prop buoyancy.** Are the `fBuoyancy*` material settings applied to dynamic props in water, and with what falloff and drag?
9. **Projectile exactness.** Does projectile parity require the impact point, or only hit/miss and the damage frame? The former is bounded, the latter can be exact on a fixture.
10. **Explosion model.** Is the radial impulse a custom falloff, a Rapier impulse per body, or a gameplay damage rule with no physical push? The public `Force` field and the impulse settings do not define the curve.
11. **Ragdoll fidelity.** Is the target a qualitative settle and no separation, or a pose distribution against the original? The stock Rapier joint set cannot reproduce the Havok cone-twist limit exactly.
12. **Ragdoll templates.** GECK says `.rdt` templates do not work correctly in FNV. Do we reproduce the failure, ignore the overrides, or implement the data as intended? This needs an oracle check.
13. **Sleep semantics.** Is exact sleep and wake timing observable enough to test, or only the settled set and the wake response?
14. **Determinism feature.** Is `enhanced-determinism` enabled for repeatable CI, knowing it does not buy Havok equality? Which physics scenarios are `exact`, `bounded` or `statistical`?

## Sources

### Public documentation

- GECK: [Collision layer](https://geckwiki.com/index.php/Collision_layer) — layer names and documented pass rules.
- GECK: [Complete List of GameSettings](https://geckwiki.com/index.php?title=Complete_List_of_GameSettings) — movement, water, buoyancy, explosion and pick defaults.
- GECK: [Movement Settings](https://geckwiki.com/index.php/Movement_Settings) — speed multipliers.
- GECK: [Explosion](https://geckwiki.com/index.php/Explosion), [Explosion Knockdown Formula](https://geckwiki.com/index.php?title=Explosion_Knockdown_Formula), [Projectile](https://geckwiki.com/index.php/Projectile), [OnHit](https://geckwiki.com/index.php/OnHit) — projectile, explosion and hit effects and rules.
- GECK: [GetLineOfSight](https://geckwiki.com/index.php/GetLineOfSight) — actor and camera semantics, field of view and special cases.
- GECK: [WaterType](https://geckwiki.com/index.php/WaterType) — damage and actor effects.
- GECK: [Stats List](https://geckwiki.com/index.php/Stats_List) — `WaterBreathing` and other actor values.
- GECK: [BhkRagdollConstraint](https://geckwiki.com/index.php?title=BhkRagdollConstraint), [BhkStiffSpringConstraint](https://geckwiki.com/index.php?title=BhkStiffSpringConstraint), [Ragdoll Template](https://geckwiki.com/index.php?title=Ragdoll_Template), [Armor](https://geckwiki.com/index.php/Armor) — ragdoll limits and templates.
- GECK: [INI Settings](https://geckwiki.com/index.php?title=INI_Settings) — `[HAVOK]` defaults.
- Fallout Wiki: [Fallout.ini](https://fallout.wiki/wiki/Fallout.ini) — `[HAVOK]` defaults and the `fMaxTime` conflict.
- Fallout Wiki: [Movement Speed Formula](https://fallout.wiki/wiki/Movement_Speed_Formula) — speed inputs.
- Fallout Wiki: [Fallout: New Vegas traps](https://fallout.fandom.com/wiki/Fallout:_New_Vegas_traps) — trap kinds and trigger mechanisms.
- fopdoc: [REFR](https://tes5edit.github.io/fopdoc/FalloutNV/Records/REFR.html) — `XTRI` layer values; [PROJ](https://tes5edit.github.io/fopdoc/FalloutNV/Records/PROJ.html); [EXPL](https://tes5edit.github.io/fopdoc/FalloutNV/Records/EXPL.html).
- `nif.xml` from niftools/nifxml — `Fallout3Layer`, `HavokFilter`, `hkMotionType`, `hkQualityType`, `hkResponseType`, `bhkRigidBodyCInfo`, `bhkRagdollConstraintCInfo` and the constraint blocks.
- Havok SDK, public 2013 header copy: [hkpWorldCinfo.h](https://raw.githubusercontent.com/sigmaco/havok-2013/master/Physics2012/Dynamics/World/hkpWorldCinfo.h) — island, deactivation, solver, collision tolerance and TOI documentation and defaults.
- Havok SDK, public 2013 header copy: [hkpCharacterProxy.h](https://raw.githubusercontent.com/sigmaco/havok-2013/master/Physics2012/Utilities/CharacterControl/CharacterProxy/hkpCharacterProxy.h) and [hkpCharacterProxyCinfo.h](https://raw.githubusercontent.com/sigmaco/havok-2013/master/Physics2012/Utilities/CharacterControl/CharacterProxy/hkpCharacterProxyCinfo.h) — proxy model, keep distance, slope, friction, strength and mass.
- Havok: [How Havok's Constraint Solver Works](https://www.havok.com/blog/how-havoks-constraint-solver-works-pgs-baumgarte) — PGS and Baumgarte solver family.
- Rapier: [Character controller](https://rapier.rs/docs/user_guides/rust/character_controller), [Colliders](https://rapier.rs/docs/user_guides/rust/colliders), [Rigid bodies](https://rapier.rs/docs/user_guides/rust/rigid_bodies), [Joints](https://rapier.rs/docs/user_guides/rust/joints), [Scene queries](https://rapier.rs/docs/user_guides/rust/scene_queries), [Integration parameters](https://rapier.rs/docs/user_guides/rust/integration_parameters), [Determinism](https://rapier.rs/docs/user_guides/rust/determinism).
- Rapier API: [`IslandManager`](https://docs.rs/rapier3d/0.36.0/rapier3d/dynamics/struct.IslandManager.html), [`SpringJoint`](https://docs.rs/rapier3d/0.36.0/rapier3d/dynamics/struct.SpringJoint.html), [`ColliderBuilder`](https://docs.rs/rapier3d/0.36.0/rapier3d/geometry/struct.ColliderBuilder.html).

### Repository documents

- [NIF collision](../formats/nif-collision.md) — static shape chain, filter decoder, transform composition and Havok scale.
- [Runtime](runtime.md) — frame delta, physics accumulator, RNG, process lists and 32-bit hazards.
- [World](world.md) — water height, exterior grid and origin shift.
- [Acceptance](acceptance.md) — oracle, scenario layers, tolerances and gates.
- [ADR 0006](../adr/0006-physics-and-controller.md) — fixed step, kinematic capsule, layer scheme and slice scope.
- [Formats and DLC](formats-dlc.md) — `.psa` pose arrays.

### Decompilation leads

Paths are relative to the decompilation root. They locate a lead only; their code, identifiers, comments and structure are not copied.

- `staging/blk_00c60000_o2.cpp` — `bhkWorld::SetDeltaTime` (accumulator cap, substep modes).
- `havok/physics/dynamics/world/hkpworldcinfo.cpp` — world constructor defaults (gravity, solver iterations, microsteps, collision tolerance, island size, solver damping).
- `bshavok/bhkcharactercontroller*` — character controller wrapper and state fields.
- `fallout_shared/havok/teswaterlistener.cpp` — water and buoyancy listener.
