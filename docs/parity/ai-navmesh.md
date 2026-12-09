# AI, process lists and navmesh

Research ticket #177. A hypothesis map of actor AI in Fallout: New Vegas: package records and selection, the package types, detection and social behaviour, combat goals, navmesh records and patches, path building and smoothing, doors and jumps, and how those fit the process lists.

The local decompilation is an information aid for finding how something was done, not authority. Its codebase cleanliness and structure can be inaccurate or assumed. This page uses it only to get close to a behaviour; every lead must be confirmed against the retail oracle and public documentation. Its code, identifiers, comments, structure and assets are never copied. Nothing here is established original behaviour unless tagged `[documented]` or `[observed]`.

No retail runtime trace was made for this page. Every `[decomp lead]` is a hypothesis; the candidate checks name probes where one exists. A public default is not an observation of what the running game does with it.

Frame order, process-list tiers and the AI thread pipeline are owned by [Runtime](runtime.md#process-lists). Cell grouping, reference lifetime and navmesh record ownership are owned by [World](world.md) and [Formats and DLC](formats-dlc.md). Collision, actor movers and the physics step are owned by [Physics](physics.md) (#175). This page records only the AI-side facts and the consequences for parity.

Settled Phase 2 choices live in [ADR 0009](../adr/0009-engine-parity-contract.md); the open decisions below remain research gaps.

## Sources and tags

- `[documented]` — owned by GECK, fopdoc, the Fallout Wiki or a public format spec.
- `[observed]` — reproduced in the retail game. This page has no new oracle captures, so the tag appears only where an existing observation is cited.
- `[decomp lead]` — a **hypothesis** from the local decompilation. The cited unit and function locate a lead. Never authority, evidence, copied code or a design requirement.
- `[hypothesis]` — unconfirmed and not tied to a decompilation lead.

Decompilation-lead shorthand used below:

| Key | Unit |
| --- | --- |
| `PL` | `fallout/ai/processlists.cpp` |
| `HP` | `fallout/ai/highprocess.cpp` |
| `MHP` | `fallout/ai/middlehighprocess.cpp` |
| `LP` | `fallout/ai/lowprocess.cpp` |
| `AP` | `fallout/ai/actorpackage.cpp` |
| `PKG` | `fallout/ai/sandboxpackage.cpp`, `patrolpackage.cpp`, `escortpackage.cpp`, `guardpackage.cpp` |
| `NAV` | `fallout_shared/pathfinding/navmesh.cpp` |
| `PB` | `fallout_shared/pathfinding/pathbuilder.cpp` |
| `PS` | `fallout_shared/pathfinding/pathsmootherpov.cpp` |
| `PH` | `fallout_shared/pathfinding/pathfind.cpp` |
| `DH` | `fallout/ai/movement/detailedactorpathhandler.cpp` |
| `CMB` | `fallout/ai/combat/combatmanager.cpp`, `combatgroup.cpp`, `combatgoal.cpp`, `combatplan.cpp` |
| `H` | `include/TESPackage.h`, `include/NavMesh.h`, `include/PathBuilder.h`, `include/PathSmootherPOVSearch.h` |

## Where AI sits in the process lists

The four process levels and their update sites are mapped in [Runtime](runtime.md#process-lists). For AI the only additional facts are which work each level is allowed to do.

| Level | Membership, public description | AI consequence |
| --- | --- | --- |
| High | Actors in the loaded interior cell, or the loaded exterior grid around the player. | Full package selection, detection, combat, path building and movement. Processed every frame on the AI path. `[documented: GECK Wiki, No Low Level Processing; Fallout Wiki, Processing Levels]` |
| Middle-high | Actors in recently visited cells still buffered in memory. | Reduced package and script processing. Detection, combat and movement are not per-frame. `[documented: Fallout Wiki, Processing Levels]` `[decomp lead: PL, ProcessLists::UpdateMiddleHighList]` |
| Middle-low | Actors in unvisited interiors reachable by a teleport door from the loaded grid, according to JIP LN. The Fallout Wiki calls this level always empty. | Coarse processing; raises an actor out of low without making it fully active. `[documented: JIP LN NVSE, GetActorsByProcessingLevel; Fallout Wiki, Processing Levels]` `[decomp lead: PL, ProcessLists::UpdateLowListProcessLists]` |
| Low | All remaining actors, often thousands. | Coarse package and script ticks. Travel and some package types stall or never finish while unloaded. `[documented: GECK Wiki, Category:Packages — unloaded actors may not run their packages; Fallout Wiki, Processing Levels]` |

The public cadence figures conflict with the tier clocks in [Runtime](runtime.md#process-lists). JIP LN documents middle-high at roughly 18 seconds and low at roughly 120 seconds; the decompilation lead uses 0.15, 0.30 and 1.0 game hours. This page does not choose between them.

The actor flag **No Low Level Processing** stops AI updates unless the actor is inside the loaded area defined by `uGridsToLoad`. Quest items and persistent references update more often. `[documented: GECK Wiki, Category:NPC]`

The per-frame AI order — package update, detection, movement, combat phases, path tasks and navmesh obstacle update — is in [Runtime](runtime.md#ai-and-combat) and [Runtime](runtime.md#pathing). Do not duplicate that order here. The AI-side consequence is that a package change can be observed before the same frame's movement and combat work, and that path tasks run during rendering rather than at the end of the frame. `[decomp lead: HP, HighProcess::Update; MHP, MiddleHighProcess::CheckforNewPackage; ALT, AILinearTaskThreadManager::AIThreadCombined]`

## Package records and the package stack

A `PACK` record carries the editor data for one package. fopdoc gives the subrecord set:

| Subrecord | Meaning |
| --- | --- |
| `EDID` | Editor ID. |
| `PKDT` | General flags, package type, Fallout behaviour flags and type-specific flags. |
| `PLDT` / `PLD2` | Location: type, FormID or object type, radius. |
| `PSDT` | Schedule: month, day of week, date, start hour, duration. |
| `PTDT` / `PTD2` | Target: type, FormID or object type, count or distance. |
| `CTDA` | Conditions that must all be true. |
| `IDLF`, `IDLC`, `IDLT`, `IDLA`, `IDLB` | Idle animation flags, count, timer and list. |
| `CNAM` | Combat style form. |
| `PKED`, `PKE2`, `PKFD`, `PKPT`, `PKW3`, `PUID`, `PKAM`, `PKDD` | Eat marker, escort distance, follow start radius, patrol flags, use-weapon data, use-item marker, ambush marker, dialogue data. |
| `POBA`, `INAM`, `TNAM` and embedded script | On-begin, on-end and on-change marker, idle, topic and script. |

`[documented: fopdoc, PACK]`

### Type values

The on-disk type values in `PKDT` are documented by fopdoc:

| Value | Type | Value | Type |
| --- | --- | --- | --- |
| 0 | Find | 9 | Ambush |
| 1 | Follow | 10 | Flee Not Combat |
| 2 | Escort | 11 | ?? — a cast-magic type is a lead at this position |
| 3 | Eat | 12 | Sandbox |
| 4 | Sleep | 13 | Patrol |
| 5 | Wander | 14 | Guard |
| 6 | Travel | 15 | Dialogue |
| 7 | Accompany | 16 | Use Weapon |
| 8 | Use Item At | | |

`[documented: fopdoc, PACK — Type Values]` The cast-magic candidate for value 11 is a decompilation lead. `[decomp lead: H, PTYPE]`

The runtime package-type enum is larger. It includes explore/find, combat, combat-low, alarm, flee, trespass, spectator, greet, get-up, do-nothing, in-game dialogue, surface, search-for-attacker, avoid-radiation, explosion and grenade reactions, steal and pickpocket warnings, movement-blocked, sandman and cannibal. `[decomp lead: H, PTYPE]` The correspondence between the editor's on-disk numbering and the runtime numbering is unresolved; in particular the runtime's type 0 is explore while the on-disk type 0 is Find.

### Selection and stack

An actor's AI Packages tab is an ordered list. When the actor needs a package, the list is searched from the top; the first package whose schedule and conditions are valid is selected. `[documented: GECK Wiki, AI Packages Tab; How Are Packages Evaluated]`

A package's schedule is an implicit condition: it can only start inside its scheduled window. Conditions are evaluated in order and all must pass. The schedule is in one-hour blocks, and duration is in game hours. `[documented: GECK Wiki, Category:Packages — Schedule Tab; fopdoc, PACK — PSDT]`

Selection is re-run when:

- the current package completes;
- the actor is forced with `EvaluatePackage` / `evp`;
- `ResetAI` clears combat, pathing and packages and re-evaluates;
- the player waits or fast-travels;
- an internal timer expires or the game hour changes. `[documented: GECK Wiki, How Are Packages Evaluated; EvaluatePackage; ResetAI]`

The public page says packages “seem to be re-evaluated every 10 seconds”. The decompilation lead uses a 20-second package timer plus a game-hour check and a force flag. `[decomp lead: HP, HighProcess::CheckForNewPackage; MHP, MiddleHighProcess::CheckforNewPackage]` This is a concrete parity question, not a detail to paper over.

A script package added with `AddScriptPackage` takes precedence over the normal list until it is done or removed. Only one script package can be active per actor; a second call replaces the first. Unless it is `Must Complete` or `Must Reach Location`, it is dropped at the next normal re-evaluation. `[documented: GECK Wiki, AddScriptPackage; RemoveScriptPackage]`

The decompilation lead describes an additional run-once package slot that can interrupt the normal package and is stored on the process, and a package context that keeps the current package, its data and a procedure index. `[decomp lead: AP, ActorPackageContext; HP, GetRunOncePackage / GetOneTimePackage]` Treat this as a hypothesis about the runtime stack, not as a required design.

### Package flags

The general flags in `PKDT` cover selection, movement and social behaviour. The documented names:

| Group | Flags |
| --- | --- |
| Completion | Must Reach Location, Must Complete, Continue If PC Near, Once Per Day |
| Doors | Lock Doors At Start, Lock Doors At End, Lock Doors At Location, Unlock Doors At Start, Unlock Doors At End, Unlock Doors At Location |
| Movement | Always Run, Always Sneak, Allow Swimming, Allow Falls, No Idle Anims, Head-Tracking Off |
| Combat | Defensive Combat, No Combat Alert, Pretend In Combat, Continue During Combat, Weapons Unequipped, Weapon Drawn |
| Services and behaviour | Offers Services, Skip Fallout Behaviour, Script Package, No Warn/Attack Behaviour |

`[documented: GECK Wiki, Category:Packages — Flags Tab; fopdoc, PACK — General Flag Values]`

`Once Per Day` is a 24-hour block that starts when the package is first selected, not a calendar day. `[documented: GECK Wiki, Category:Packages]`

The Fallout behaviour flags gate social behaviour: Hellos To Player, Random Conversations, Observe Combat Behavior, Reaction To Player Actions, Friendly Fire Comments, Aggro Radius Behavior, Allow Idle Chatter and Avoid Radiation. `[documented: fopdoc, PACK — Fallout Behaviour Flags; GECK Wiki, Category:Packages]` The GECK notes that these behaviours are expensive when many actors are nearby, so they are not free ambience. `[documented: GECK Wiki, Category:Packages]`

### Schedules

`PSDT` stores a month, a day-of-week selector, a date, a start hour and a duration. The GECK edits these as “Any” or a specific value; the schedule cannot be finer than one hour. `[documented: fopdoc, PACK — PSDT; GECK Wiki, Category:Packages — Schedule Tab]`

Schedule evaluation uses game time, not real time. `SetPackDuration` changes the current package's remaining duration in game minutes, which is the documented way to run a package for less than an hour. `[documented: GECK Wiki, SetPackDuration]`

### Sandbox, patrol, follow, escort and guard

| Type | Selection and target | Movement and behaviour | Completion and known quirks |
| --- | --- | --- | --- |
| Sandbox | A start location and radius, or a wander location. Allowed behaviours are eating, sleeping, conversation, idle markers, furniture and wandering. | Builds a list of nearby usable objects, scores them, and weights the score by an action-type probability. The probability for the type just chosen drops to zero and the others rise, so the actor does not repeat the same kind of action immediately. | Sleep and meal times are rolled at package start and recalculated once per day. Uses `fSandboxSleep*`, `fSandboxBreakfast*`, `fSandboxLunch*`, `fSandboxDinner*` and `fSandboxMealDuration*`. `[documented: GECK Wiki, Sandbox Package]` |
| Patrol | Linked references from the actor or a near reference. A repeatable patrol starts at the closest point; a non-repeatable patrol starts at the first point. | Moves along the linked points; each point can carry a wait time, an idle, a heading and an arrival script. | Repeatable patrols loop or reverse. Non-repeatable patrols end at the last point and restart from the first if still valid. Fallout: New Vegas never re-evaluates the stack once a patrol begins; a script `EvaluatePackage` is the documented workaround. `[documented: GECK Wiki, Patrol Package]` |
| Follow | A specific actor and a follow distance. Optional start and end locations. | Travels to the start location, then stays within the follow distance. With `Pretend In Combat` or `Continue During Combat`, copies the leader's sneak state within `fCombatFollowSneakFollowRadius` (default 512). | Only `Must Complete` and `Must Reach Location` are valid with an end location; the package is done only when the end location is reached. `[documented: GECK Wiki, Follow Package]` |
| Escort | A specific actor or object, a destination, a distance and an optional search location. | For an actor target, travels within the distance and moves toward the destination, waiting if the target falls behind. For an object, searches for it if allowed, carries it to the destination and drops it. | For a non-player actor target it puts a special follow package on the target. `[documented: GECK Wiki, Escort Package]` |
| Accompany | A specific actor and an accompany distance. | Paths to the target's destination rather than behind the target, so the formation is looser than Follow. | `Must Complete` and `Must Reach Location` are invalid. `[documented: GECK Wiki, Accompany Package]` |
| Guard | A reference to guard, a guard radius, an optional guard location and radius, and a warn-behaviour switch. | Moves to the guard location, then warns intruders with the `GuardTrespass` topic. After `fAITrespassWarningTimer` (default 5 seconds) it warns again or attacks, up to `iGuardWarnings`. Owners, faction owners, allies and friends are exempt. | `Must Complete` is invalid. `Continue During Combat` keeps the actor near the guard location during combat; without it the actor fights normally. `[documented: GECK Wiki, Guard Package]` |

The other editor package types are Find, Eat, Sleep, Wander, Travel, Use Item At, Use Weapon, Ambush, Dialogue and Flee Not Combat. Their shared location and target data are the `PLDT` and `PTDT` structures above. `[documented: fopdoc, PACK; GECK Wiki, Category:Packages]`

## Detection, alert and social behaviour

### Detection value

`[documented: GECK Wiki, Category:Detection; Fallout Wiki, Detection Formula]`

```
Detection Value = fSneakBaseValue + Sound Factor + Visual Factor
                + ((Detector Skill Factor - Target Skill Factor) * fSneakSkillMult)
```

Distance attenuation applies to all three factors:

```
((fSneakMaxDistance - distance) / fSneakMaxDistance) ^ fSneakDistanceAttenuationExponent
```

| Setting | Default | Effect |
| --- | --- | --- |
| `fSneakBaseValue` | -35.0 | Flat modifier. |
| `fSneakSkillMult` | 0.5 | Skill difference multiplier. |
| `fSneakMaxDistance` | 2500.0 | Maximum detection distance; multiplied by `fSneakExteriorDistanceMult` outdoors. |
| `fSneakDistanceAttenuationExponent` | 2.0 | Falloff exponent. |
| `fSneakExteriorDistanceMult` | 2.0 | Exterior distance multiplier. |
| `fSneakSoundLosMult` | 0.1 | Sound attenuation without line of sight. |
| `fSneakSoundsMult` | 1.6 | Overall sound multiplier. |
| `fSneakBootWeightBase` | 12.0 | Base armour noise. |
| `fSneakBootWeightMult` | 0.5 | Armour-weight noise multiplier. |
| `fSneakRunningMult` | 1.5 | Running noise multiplier. |
| `fSneakActionMult` | 2.0 | Action-noise multiplier. |
| `fSneakLightMoveMult` | 0.01 | Visibility increase while moving. |
| `fSneakLightRunMult` | 0.2 | Visibility increase while running. |
| `fSneakLightMult` | 1.4 | Ambient-light multiplier. |
| `fSneakStealthboyMult` | 0.0 | Visibility multiplier with chameleon or invisibility. |
| `fSneakPerceptionSkillMin` / `Max` | 10.0 / 90.0 | Perception mapped to a skill range. |
| `fSneakAlertMod` | 0.2 | Perception bonus in the Alert state. |
| `fSneakSleepBonus` | -0.2 | Perception penalty while sleeping. |
| `fSneakCombatMod` | -0.4 | Perception penalty against a target while fighting someone else. |

New Vegas adds level and armour terms to the target's Sneak skill: `iSneakLevelBonus`, `iSneakStartBonus`, `iSneakStartBonusLevelPenatly`, `iMediumArmorStealthPenalty` and `iHeavyArmorStealthPenalty`. Blindness is fixed at zero in New Vegas, so the blindness factor has no effect. `[documented: GECK Wiki, Category:Detection]`

### Detection states

Actors are always in one of four states:

| State | Meaning |
| --- | --- |
| Normal | Default; no hostile target and no active alert. |
| Alert | Aware of a detection event. Weapon out and increased Perception. May search toward the event. |
| Combat | At least one hostile actor is in the target list. |
| Lost | Combat was entered, then every target became undetected. Searches last-known locations until redetection or timeout. |

`[documented: GECK Wiki, Category:Detection — Detection States]`

Transitions, with the documented thresholds:

- Normal to Alert: a hostile crosses the alert threshold (`fSneakNoticedMin`, default -20), generates a detected event, or damages the actor.
- Normal to Combat: a hostile becomes detected directly without an Alert step.
- Alert to Combat: any hostile is detected.
- Alert to Normal: the alert list empties.
- Combat to Lost: every target is below zero detection and its target timer has expired.
- Lost to Combat: any target is detected again.
- Combat to Normal: no targets and no alert events.
- Lost to Normal: all targets stay below the alert threshold and the alert timer expires.

`[documented: GECK Wiki, Category:Detection — State Transitions]`

A target that falls below -20 detection starts a removal timer. When it expires, the target is removed unless the actor is still searching for it or still fighting someone else. `[documented: GECK Wiki, Category:Detection — Target List]`

### Detection events

A detection event carries an owner, an action rating and a location. Projectile impacts, explosions and `CreateDetectionEvent` generate one; damage also puts an event at the attacker's location. Actors outside `fSneakMaxDistance` ignore it, as do actors already in Combat and actors not hostile to the owner. Detecting an event above `fSneakNoticedMin` puts the actor into Alert. `[documented: GECK Wiki, Category:Detection — Detection Events]`

### Aggression, assistance and confidence

| Attribute | Values | Effect |
| --- | --- | --- |
| Aggression | Unaggressive 0, Aggressive 1, Very Aggressive 2, Frenzied 3 | When the actor initiates combat. Friends and allies are never attacked. Frenzied actors never form combat groups. |
| Assistance | Helps Nobody 0, Helps Allies 1, Helps Friends 2 | Whether the actor joins allies and friends in combat. |
| Confidence | Cowardly, Cautious, Average, Brave, Foolhardy | Threshold against the threat ratio; decides avoidance outside combat and fleeing inside it. |
| Energy | 0–100 | How often a sandbox actor moves to a new location. |
| Responsibility | 0–100 | Karma reaction in Fallout 3-style speech checks; the Fallout Wiki marks it unused in New Vegas. |
| Mood | Facial expression. | |

`[documented: GECK Wiki, AI Data Tab; Confidence]`

Aggro Radius Behaviour makes an actor warn and then attack any neutral or enemy inside its radius, with immediate combat inside half the radius. The GECK warns that it should be disabled when a creature has a package stack and replaced by a Guard package, or the stack may stop evaluating. `[documented: GECK Wiki, AI Data Tab]`

Confidence is compared with a threat ratio built from health, armour and DPS. In combat the ratio is for the whole combat group unless the actor is flagged to flee on personal survival. `[documented: GECK Wiki, Confidence]`

### Combat search

Alert and Lost searches are run by the combat group, not by one actor. The group determines a search area, then splits the navmesh it cannot see. One complete search is normal before dropping combat (`iCombatTargetLostRemoveSearchCount`). A target that was never detected can be dropped after `fCombatSearchTargetHiddenRemoveTime` (10 seconds) inside the first `fCombatSearchTargetHiddenMaxTime` (20 seconds). `[documented: GECK Wiki, Combat Search]`

The search is centred differently for an almost-detected actor, an almost-detected event, a detected event and a Lost target. `[documented: GECK Wiki, Combat Search]`

### Social behaviour

Social output is driven by package behaviour flags and by the default dialogue topics:

- Hellos To Player, Random Conversations, Observe Combat Behavior, Reaction To Player Actions, Friendly Fire Comments and Idle Chatter are package flags. Observe Combat Behavior makes a non-participant run from nearby combat and can interrupt the package. `[documented: fopdoc, PACK — Fallout Behaviour Flags; GECK Wiki, Category:Packages]`
- Sandbox, Guard, Eat and Patrol can initiate random conversations. `[documented: GECK Wiki, Category:Packages]`
- The Detection tab supplies barks for every state and transition: `NormalToAlert`, `AlertToCombat`, `NormalToCombat`, `AlertToNormal`, `CombatToNormal`, `CombatToLost`, `LostToNormal`, `LostToCombat`, `AlertIdle` and `LostIdle`. `[documented: GECK Wiki, Detection Tab; Category:Detection]`
- The Combat tab supplies `Attack`, `PowerAttack`, `Hit`, `Flee`, `AvoidThreat`, `GuardTrespass`, `HealthHalf`, `HealthQuarter`, `Death`, `Yield` and the response topics. Attack and PowerAttack share a random per-actor timer; AvoidThreat uses a per-group timer; Hit has no timer but is gated by damage and a random chance. `[documented: GECK Wiki, Combat Tab]`
- The Conversation tab supplies `HELLO`, `IdleChatter` and `GOODBYE` for random conversations. `[documented: GECK Wiki, Conversation Tab]`
- `fAIGreetingTimer` defaults to 20 seconds. `[documented: GECK Wiki, Complete List of GameSettings]`

These are observable and cheap to check: the barks are the social layer's output, while the detection state machine above is its input.

## Combat goals and tactics

The public combat controls live in the Combat Style (`CSTY`) form. The simple tab carries cover search radius, take-cover chance, wait and fire timers, ranged range multipliers, semi-auto delay multipliers, weapon restrictions, targeting FOV, combat radius and explosive-weapon permissions. The advanced tab carries the melee block/attack/power-attack decisions and the maneuver dodge/idle decisions. `[documented: GECK Wiki, Combat Style; fopdoc, CSTY]`

Cover choice is re-rolled every 10 seconds; the cover form fields decide whether the actor takes cover and how long it waits or fires. `[documented: GECK Wiki, Combat Style — Cover]`

Fleeing is a three-step search: a nearby teleport door, then cover between `fCombatFleeMinCoverDistance` and `fCombatFleeMaxCoverDistance`, then a straight run of `fCombatFleeNormalDistance`. The actor waits at the flee spot until damaged, approached within `fCombatFleeBoostConfidenceTargetRadius`, or healed; the first two boost confidence for the rest of the fight. `[documented: GECK Wiki, Combat Flee; Confidence]`

Combat group strategies are `FALLBACK`, `ADVANCE`, `FLANK` and `AMBUSH`. `ForceGroupStrategy` sets one; the INI setting `bDisableCombatGroupStrategies` defaults to 1, so group strategies are off unless a setting or script enables them. `[documented: GECK Wiki, ForceGroupStrategy; GECK Wiki, INI Settings — Combat]`

The decompilation groups the internal combat decision into goals, plans, procedures, group strategies, target maps and threat maps. The concept groups are:

| Layer | Concepts | Lead |
| --- | --- | --- |
| Goal | stay in the combat area, use or activate a combat item, flee, avoid threats, reach a destination, guard, cluster, advance, ambush, fall back, flank, find target, flush target, kill target, hide from target | `[decomp lead: CMB, CombatGoal]` |
| Plan | ordered action list generated for a goal, with a current action and a combat location | `[decomp lead: CMB, CombatPlan; CombatPlanner]` |
| Procedure | attack ranged, attack melee, attack low, attack grenade, be in cover, engage target, evade, hide, move, search, switch weapon, use combat item, activate object | `[decomp lead: CMB, CombatProcedure*]` |
| Group | advance, ambush, fall back, flank | `[decomp lead: CMB, CombatGroupStrategy*]` |

Every row is a hypothesis about internal structure, not a public contract. The observable inputs and outputs are the Combat Style fields, the detection state, the combat search and the actor's movement. The internal goal names must never become product identifiers merely because they appear in the reference.

Damage, weapon spread, armour and projectile physics belong to the combat page (Phase 3), not here. This section only maps the AI-side selection that chooses a combat behaviour.

## Navmesh records

### `NAVM`

A navmesh is a `NAVM` record grouped under its cell. `[documented: GECK Wiki, Form Type IDs — NAVM 0x43; formats/cell-records.md]`

| Subrecord | Contents |
| --- | --- |
| `EDID` | Editor ID. |
| `NVER` | Version, `uint32`. |
| `DATA` | Cell FormID, vertex count, triangle count, external-connection count, `NVCA` count, door count. |
| `NVVX` | Vertex array: three `float32` per vertex. |
| `NVTR` | Triangle array: three vertex indices, three edge-neighbour indices, one `uint32` flags field. |
| `NVCA` | Unknown `int16` array; fopdoc suggests triangle IDs. |
| `NVDP` | Door array: door `REFR` FormID, triangle index, two unused bytes. |
| `NVGD` | Grid: divisor, bounds, then triangle indices per grid cell. |
| `NVEX` | External connections: four unknown bytes, another `NAVM` FormID or null, triangle index. |

`[documented: fopdoc, NAVM]`

Triangle flags that are public:

| Bit | Meaning |
| --- | --- |
| `0x00000001` | Triangle edge 0 is external. |
| `0x00000002` | Triangle edge 1 is external. |
| `0x00000004` | Triangle edge 2 is external. |
| `0x00000040` | Preferred pathing. |
| `0x00000200` | Water. |
| `0x00000400` | Contains a door. |

The remaining bits are undocumented in fopdoc. `[documented: fopdoc, NAVM — Flag Values]`

`NVGD` stores a grid divisor, the mesh bounds and a triangle index per grid cell, so a point can be narrowed to a triangle without scanning the whole mesh. `[documented: fopdoc, NAVM — NVGD]`

`NVEX` is how one navmesh points at a neighbouring mesh and the triangle on the far side. A null navmesh FormID is allowed. `[documented: fopdoc, NAVM — NVEX]`

### `NAVI`

The navmesh info map is a single `NAVI` record. It holds one `NVMI` entry per navmesh and `NVCI` connection lists.

| Subrecord | Contents |
| --- | --- |
| `NVER` | Version. |
| `NVMI` | Four unknown bytes, `NAVM` FormID, location FormID (`CELL` or `WRLD`), grid X, grid Y, unknown bytes. |
| `NVCI` | A navmesh FormID, a list of connected navmesh FormIDs, and door `REFR` FormIDs. |

`[documented: fopdoc, NAVI]`

The runtime also keeps a per-navmesh info object with a parent space, approximate location, preferred percentage, adjacent and preferred-adjacent lists, connected doors and bounds. `[decomp lead: H, NavMeshInfo]` That is a lead for what `NAVI` becomes after load, not a second on-disk format.

### Cover and other edge data

Triangle flags carry the coarse properties, but cover is edge data with a height and a type. The GECK exposes Max Cover, open-edge-no-cover, wall cover and ledge cover, plus height bands from about 64 to 255 units. Only two edges of a triangle can carry cover. `[documented: GECK Wiki, Navmesh Creation Workflow — Cover; UESP, Skyrim NVNM Field]`

fopdoc records `NVCA` as unknown and possibly triangle IDs. A sibling engine's `NVNM` documents the analogous array as the list of cover triangles. `[documented: fopdoc, NAVM — NVCA; UESP, Skyrim NVNM Field]` For Fallout: New Vegas this is a hypothesis until an independent decode of a shipped `NAVM` proves the mapping.

The editor's finalize pass creates the door portals and cell-edge links. A door without a green triangle nearby is not usable by AI. Adjacent exterior navmeshes must share vertices and edges, including height, or actors cannot cross the cell boundary. `[documented: GECK Wiki, Navmesh Creation Workflow — Finalizing; Finalize Cell NavMeshes]`

## Navmesh patches and runtime changes

“Patching” a navmesh has two different meanings and both matter for parity.

### Record overrides

Plugins override `NAVM` records by FormID like any other record. The winning override is the last one in load order, and the `NAVI` map must describe the winning meshes. A plugin that edits navmeshes and ships without a matching info map can leave stale cross-cell and door links. `[documented: fopdoc, NAVM; formats-dlc.md]` `[hypothesis]`

Hypothesis: the GECK regenerates the info map when the edited cells are finalized and saved. The exact regeneration trigger needs a clean plugin test. `[hypothesis]`

A `NAVM` uses the generic record flags: `0x20` deleted and `0x800` initially disabled. `[documented: fopdoc, record flags]` Deleted navmeshes are widely reported to crash the game, while initially-disabled ones usually fail more quietly but still break any plugin that relies on the mesh. `[hypothesis]` The runtime's exact handling of a deleted `NAVM` versus an initially-disabled one is unresolved and must be tested with a minimal plugin.

The cell grouping rules are in [Formats and DLC](formats-dlc.md) and [formats/cell-records.md](../formats/cell-records.md). This page does not restate the group traversal.

### Runtime cuts

Objects flagged as obstacles cut the navmesh at runtime. `bUseObstacleAvoidance` enables this. `[documented: GECK Wiki, INI Settings — Pathfinding]`

Doors cut the navmesh and update the cut as the door animates. `bCutDoors` enables the update; with it off the door is still cut at its initial position. Sliding doors do not use navmesh obstacles, so AI tries to walk through them even when closed or ajar. `[documented: GECK Wiki, INI Settings — Pathfinding; Door]`

The runtime keeps closed-door information per triangle and a door-portal list per navmesh. The path handler has separate states for approaching, opening, waiting and passing a door, and a path filter rejects a path segment through the wrong side of a closed door. `[decomp lead: H, NavMeshClosedDoorInfo; DH, DetailedActorPathHandler::UpdateDoorState, ClosedDoorPathFilter]`

Preferred triangles, water triangles and no-large-creature triangles change path cost or passability:

- Preferred pathing makes actors try those triangles more than others; the GECK notes it is bugged in combat and can make melee actors take long routes. `[documented: GECK Wiki, Navmesh Creation Workflow — Preferred Pathing]`
- Water triangles are usable by actors with the Swims flag and avoided by actors without it. `[documented: GECK Wiki, Navmesh Creation Workflow — Water]`
- No Large Creatures triangles are avoided by actors considered large under `fPathingLargeActorRadius`. `[documented: GECK Wiki, Navmesh Creation Workflow — No Large Creatures; INI Settings]`

## Path building and smoothing

A path request carries an origin, a destination, an actor radius, a goal Z delta, a target radius, an allow-incomplete flag, a face-target flag and a goal angle. It also carries permissions for doors and jumping. `[documented: GECK Wiki, SDT Pathing — Pathing Request]` `[decomp lead: H, PathingRequest]`

The public INI settings name the stages:

| Setting | Default | Stage |
| --- | --- | --- |
| `bUseStraightLineCheckFirst` | 1 | Try a direct line before building a graph path. |
| `bUseRayCasts` | 1 | Use raycasts for the straight or partial path. |
| `bUseOldPathSmoothing` | 0 | Use the older smoother instead of the current one. |
| `bUseAlternateSmoothingForPrime` | 1 | Alternate smoothing for large actors. |
| `fPOVSmootherAvoidNodeCost` | 7 | Cost multiplier for avoid nodes in the smoother. |
| `bUseObstacleAvoidance` | 1 | Let obstacle objects cut the mesh. |
| `bBackgroundPathing` | 1 | Build paths on a background thread. |
| `bBackgroundNavmeshUpdate` | 1 | Update navmesh cuts on a background thread. |
| `fRepathingWaitDistance` | 20 | Distance before a stale path is rebuilt. |
| `fFindClosestEdgesRadius` | 512 | Radius for snapping a point to a navmesh edge. |
| `fAvoidanceDetectionTime` | 0.5 | Actor avoidance detection time. |
| `fAvoidanceTimeCheck` | 0.75 | Avoidance re-check interval. |
| `fAvoidanceDefaultWaitTime` | 5 | Default avoidance wait. |
| `bUseActorAvoidance` | 1 | Enable actor-actor avoidance. |

`[documented: GECK Wiki, INI Settings — Pathfinding/Pathing]` The settings names and defaults are public; the stage descriptions are our reading of those names.

The decompilation lead for the graph stage:

1. Fast path: check the straight line first, using raycasts when enabled. If the segment is clear, return it without a graph search.
2. Graph: A* over navmesh triangles and their shared edges, crossing into other navmeshes through external connections and door portals.
3. Cost: preferred triangles, water, no-large-creature triangles, static avoid nodes and dynamic avoid nodes all adjust the edge cost.
4. Smoothing: a second A* over portal points of visibility, with the funnel-style geometry checks, produces the final corner points. `fPOVSmootherAvoidNodeCost` scales avoid-node cost.
5. Fallback: if smoothing fails, rebuild the path or fall back to a less smooth path. `[decomp lead: PB, PathBuilder::BuildPath; PS, PathSmootherPOVSearch::SmoothPath; PH, Pathing::BuildTeleportDoorPath]`

The public INI names confirm the features and their defaults. The algorithm and its ordering are hypotheses from the decompilation, not documented behaviour.

The built path has two forms: a list of spaces for a teleport-door route, with door links and start/end points, and a node list for normal movement. `[decomp lead: H, PathingPath; PathingSolution]`

### Movement

The mover consumes the node list. The path handler advances the current node, turns toward it, chooses a move mode and steers the actor; the mover integrates the resulting velocity against collision. Move mode is selected from the package's Always Run, Always Sneak and combat state, then from the actor's movement data. Avoidance can slow, stop or re-route the actor, and a blocked or stale path triggers a repath after `fRepathingWaitDistance`. Doors, falls and swimming are states inside the same handler. `[decomp lead: DH, DetailedActorPathHandler; H, ActorMover]`

The collision, slope, step and mover integration belong to [Physics](physics.md) (#175). This page records only which path node and which movement state the AI asks for. `[hypothesis]` The exact split between path-handler steering and mover integration needs a retail trace.

## Doors and jumps

### Doors

A load door is a `DOOR` reference with a teleport link to another door reference. The link is bidirectional and each door has a teleport marker that sets the arrival position and facing. Linking doors requires re-finalizing the navmesh in both cells. `[documented: GECK Wiki, Door; Reference — Teleport]`

A `NAVM` stores its door links in `NVDP`: door reference, triangle and two unused bytes. The `NAVI` map also carries door references in its connection data. `[documented: fopdoc, NAVM — NVDP; fopdoc, NAVI — NVCI]`

AI door behaviour is gated by:

- the **Can't Open Doors** creature flag;
- the package door flags: Lock/Unlock Doors At Start, At End and At Location;
- **Sliding Door**, which skips the navmesh obstacle;
- **Minimal Use**, which stops NPCs using a door as a shortcut;
- **Automatic Door**, which activates on proximity using `fAutoDoorActivateDistance`. `[documented: GECK Wiki, Door; Category:Creatures]`

The path handler's door state and the closed-door path filter are decompilation leads. The observable checks are whether an actor opens a door before crossing, whether it waits for the animation, and whether it refuses a path through a closed door when it cannot open it. `[decomp lead: DH, DetailedActorPathHandler::UpdateDoorState]`

### Jumps and falls

The navmesh editor marks drop-down edges as safe jump-down points. The top and bottom edge are connected, drawn in pink, and AI may jump down anywhere the marker exists even if the fall would hurt. The lower edge should be in front of the top edge or the actor can get stuck. `[documented: GECK Wiki, Navmesh Creation Workflow — Drop Downs]`

`Allow Falls` is the package gate: without it an actor will not jump off an elevation that would cause damage. `[documented: GECK Wiki, Category:Packages — Flags Tab]`

The path handler tracks a fall time, treats a short fall as part of normal movement, and changes state above a threshold. The lead's thresholds are around 0.4 and 0.65 seconds. `[decomp lead: DH, DetailedActorPathHandler — fall time]` Those numbers are unverified and must not become constants without an oracle check.

Swimming uses the same split: water triangles are passable only with the actor's Swims flag and the package's `Allow Swimming` flag. `[documented: GECK Wiki, Navmesh Creation Workflow — Water; Category:Packages]`

## Candidate checks before design

Each probe is small and produces one expected value.

1. **Package order.** Give an actor two always-valid packages with distinct idles. Confirm the first is selected, then force `evp` and confirm re-selection.
2. **Schedule boundary.** Give a package an 08:00 start and one-hour duration, advance game time, and record the exact switch. Confirms game-hour scheduling and the one-hour block.
3. **Re-evaluation cadence.** Keep a package valid, change a condition mid-run, and measure the delay before the actor changes behaviour. Distinguishes the documented “about 10 seconds” from the lead's 20-second timer.
4. **Script package.** Add a script package, call `evp`, let it finish, and confirm it overrides the list and then disappears. Repeat with `Must Complete`.
5. **Patrol re-evaluation.** Start a patrol, make a higher-priority package valid, and confirm the documented New Vegas behaviour that the patrol does not re-evaluate without a script `evp`.
6. **Sandbox choice.** Place food, a bed, furniture, idle markers and another actor. Record the chosen actions over several cycles and confirm the probability reset for the just-chosen type.
7. **Follow distance and sneak.** Measure the maintained distance and the range at which a follower copies the leader's sneak state. Confirms `fCombatFollowSneakFollowRadius`.
8. **Guard warning.** Walk into the guard radius and record the warning count, the delay and the transition to combat. Confirms `fAITrespassWarningTimer` and `iGuardWarnings`.
9. **Detection thresholds.** Set Sneak and light level, then measure the detection value at which the actor enters Alert and Combat. Confirms `fSneakNoticedMin` and the state transitions.
10. **Detection event.** Fire a loud and a silent weapon nearby and compare the alert radius and state. Confirms the action rating and `fSneakMaxDistance`.
11. **Navmesh decode.** Independently parse one shipped `NAVM`: vertex count, triangle count, edge indices, flags, `NVDP`, `NVGD` and `NVEX`. Confirms the fopdoc layout and the unresolved `NVCA`.
12. **Info map.** Decode `NAVI` and confirm that each `NVMI` points at the right cell and grid, and that `NVCI` lists the same door references as the navmeshes. Confirms the map is usable for cross-cell routing.
13. **Preferred and water.** Run the GECK path test with and without preferred triangles, and with an actor that can and cannot swim. Confirms the cost and passability rules.
14. **Door portal.** Remove the green door triangle, then test an actor crossing. Confirm AI cannot use the door. Repeat with a sliding door and a closed non-sliding door.
15. **Drop-down.** Mark a drop-down edge and confirm the actor jumps instead of taking the long route. Repeat without `Allow Falls` and with a damaging height.
16. **Smoother toggles.** Toggle `bUseStraightLineCheckFirst`, `bUseRayCasts`, `bUseOldPathSmoothing` and `fPOVSmootherAvoidNodeCost`, then compare the node lists. Confirms which stage produced the path.

## Open decisions

- **Package type mapping.** The on-disk `PACK` type numbers and the runtime package-type numbers do not line up. Which mapping does the loader use, and is type 11 cast magic? `[hypothesis]`
- **Re-evaluation interval.** Public documentation says about 10 seconds; the lead says a 20-second timer plus a game-hour check. Which is observable in retail, and does it vary by process level? `[hypothesis]`
- **Schedule semantics.** Does the schedule compare only the game hour, or the full month/day/date/time tuple? What happens across a save/load or a wait? `[hypothesis]`
- **Unloaded package execution.** Which package types actually progress while an actor is Low or Middle-Low? The GECK documents that unloaded actors may not run packages at all, and that Travel stalls without the player nearby. `[hypothesis]`
- **Middle-low membership.** JIP LN documents teleport-reachable interiors at middle-low; the Fallout Wiki calls the level always empty. Which description matches retail, and does an actor ever return to Low? `[hypothesis]`
- **Run-once and script packages.** Is the run-once slot a real third layer above the script package, or an implementation detail of one-time procedure dispatch? `[hypothesis]`
- **`NVCA`.** Is it the cover-triangle list, a triangle adjacency cache, or something else? An independent decode of a shipped mesh is required. `[hypothesis]`
- **Undocumented triangle flags.** The meaning of every flag outside `0x1`, `0x2`, `0x4`, `0x40`, `0x200` and `0x400` is unknown. `[hypothesis]`
- **Cross-cell routing.** Does the runtime use `NVEX` on the meshes, `NAVI` connection lists, or both? What happens when they disagree? `[hypothesis]`
- **Deleted and disabled navmeshes.** The runtime behaviour of a deleted `NAVM`, an initially-disabled `NAVM` and a stale `NAVI` needs a minimal-plugin test. `[hypothesis]`
- **Path cost weights.** The relative cost of preferred, water, no-large-creature and avoid nodes is not public. The smoother's avoid cost is named but not the graph cost. `[hypothesis]`
- **Door state machine.** The number of door states, the wait for the animation and the interaction with locked doors and package lock/unlock flags are unconfirmed. `[hypothesis]`
- **Fall and jump thresholds.** The lead's 0.4 and 0.65 second fall thresholds need an oracle check, including damage and landing animation. `[hypothesis]`
- **Combat goals.** The internal goal, plan and procedure set is a decompilation lead. Which parts are observable enough to require parity, and which are free to redesign? `[hypothesis]`
- **Group strategies.** `bDisableCombatGroupStrategies` defaults to 1. Is that the retail default in all configurations, and does any quest or package re-enable it? `[hypothesis]`
- **Social timers.** The barks are documented by topic, but the per-group and per-actor timers and their defaults need a retail capture. `[hypothesis]`
- **Save state.** Which parts of the package stack, detection state, path, door state, navmesh obstacles and closed-door cuts are saved? `[hypothesis]`

## Sources

Decompilation leads. Unit paths are relative to its source root and locate a behaviour only; none is a name to copy into code:

- `fallout/ai/processlists.cpp` — process-list tiers, middle-high and low updates, actor scripts and timers.
- `fallout/ai/highprocess.cpp` — `HighProcess::Update`, package evaluation timer, package dispatch, door locking, detection, movement goals.
- `fallout/ai/middlehighprocess.cpp` — `MiddleHighProcess::CheckforNewPackage`, target refresh, package re-evaluation.
- `fallout/ai/lowprocess.cpp` — low-process package evaluation and actor updates.
- `fallout/ai/actorpackage.cpp` — package context, package data, procedure index and type changes.
- `fallout/ai/sandboxpackage.cpp`, `patrolpackage.cpp`, `escortpackage.cpp`, `guardpackage.cpp` — package-type behaviour; follow handling is in `highprocess.cpp`.
- `fallout/ai/combat/combatgoal.cpp`, `combatplan.cpp`, `combatgroup.cpp`, `combatmanager.cpp` — goal, plan, group strategy and manager leads.
- `fallout_shared/pathfinding/navmesh.cpp` — navmesh triangles, edges, door portals, closed doors, obstacles and grid lookup.
- `fallout_shared/pathfinding/pathbuilder.cpp` — straight path, graph path, smoothing call and fallbacks.
- `fallout_shared/pathfinding/pathsmootherpov.cpp` — point-of-visibility smoother, avoid nodes and cost.
- `fallout_shared/pathfinding/pathfind.cpp` — teleport-door path and route helpers.
- `fallout/ai/movement/detailedactorpathhandler.cpp` — node following, door state, closed-door filter, fall time.
- `include/TESPackage.h`, `include/NavMesh.h`, `include/PathBuilder.h`, `include/PathSmootherPOVSearch.h`, `include/PathingPath.h` — layout and enum leads.

Public documentation:

- GECK Wiki: [Category:Packages](https://geckwiki.com/index.php/Category:Packages), [AI Packages Tab](https://geckwiki.com/index.php/AI_Packages_Tab), [How Are Packages Evaluated](https://geckwiki.com/index.php/How_Are_Packages_Evaluated), [Sandbox Package](https://geckwiki.com/index.php/Sandbox_Package), [Patrol Package](https://geckwiki.com/index.php/Patrol_Package), [Follow Package](https://geckwiki.com/index.php?title=Follow_Package), [Escort Package](https://geckwiki.com/index.php/Escort_Package), [Accompany Package](https://geckwiki.com/index.php?title=Accompany_Package), [Guard Package](https://geckwiki.com/index.php/Guard_Package), [AddScriptPackage](https://geckwiki.com/index.php/AddScriptPackage), [EvaluatePackage](https://geckwiki.com/index.php/EvaluatePackage), [ResetAI](https://geckwiki.com/index.php/ResetAI).
- GECK Wiki: [Category:Detection](https://geckwiki.com/index.php/Category:Detection), [AI Data Tab](https://geckwiki.com/index.php/AI_Data_Tab), [Confidence](https://geckwiki.com/index.php/Confidence), [Combat Search](https://geckwiki.com/index.php/Combat_Search), [Combat Style](https://geckwiki.com/index.php/Combat_Style), [Combat Flee](https://geckwiki.com/index.php?title=Combat_Flee), [Combat Tab](https://geckwiki.com/index.php/Combat_Tab), [Detection Tab](https://geckwiki.com/index.php?title=Detection_Tab), [Conversation Tab](https://geckwiki.com/index.php/Conversation_Tab), [ForceGroupStrategy](https://geckwiki.com/index.php?title=ForceGroupStrategy).
- GECK Wiki: [Category:NavMesh](https://geckwiki.com/index.php/Category:NavMesh), [NavMesh Generation](https://geckwiki.com/index.php/NavMesh_Generation), [Navmesh Creation Workflow](https://geckwiki.com/index.php/Navmesh_Creation_Workflow), [Finalize Cell NavMeshes](https://geckwiki.com/index.php/Finalize_Cell_NavMeshes), [Pathing Tests](https://geckwiki.com/index.php?title=Pathing_Tests), [SDT Pathing](https://geckwiki.com/index.php?title=SDT_Pathing), [Door](https://geckwiki.com/index.php/Door), [Reference](https://geckwiki.com/index.php/Reference).
- GECK Wiki: [INI Settings](https://geckwiki.com/index.php?title=INI_Settings), [Category:NPC](https://geckwiki.com/index.php/Category:NPC), [Category:Creatures](https://geckwiki.com/index.php?title=Category:Creatures), [Form Type IDs](https://geckwiki.com/index.php/Form_Type_IDs), [Complete List of GameSettings](https://geckwiki.com/index.php?title=Complete_List_of_GameSettings), [Engine Bugs (Fallout: New Vegas)](https://geckwiki.com/index.php?title=Engine_Bugs_%28Fallout_New_Vegas%29).
- fopdoc: [PACK](https://tes5edit.github.io/fopdoc/FalloutNV/Records/PACK.html), [NAVM](https://tes5edit.github.io/fopdoc/FalloutNV/Records/NAVM.html), [NAVI](https://tes5edit.github.io/fopdoc/FalloutNV/Records/NAVI.html), [CSTY](https://tes5edit.github.io/fopdoc/FalloutNV/Records/CSTY.html), [REFR](https://tes5edit.github.io/fopdoc/FalloutNV/Records/REFR.html), [record flags](https://tes5edit.github.io/fopdoc/FalloutNV/Records.html).
- UESP: [Skyrim Mod:Mod File Format/NVNM Field](http://en.uesp.net/wiki/Skyrim_Mod:Mod_File_Format/NVNM_Field) — a sibling engine's navmesh field, used only for the cover-array lead.
- Fallout Wiki: [Processing Levels](https://fallout.wiki/wiki/Processing_Levels), [Detection Formula](https://fallout.wiki/wiki/Detection_Formula).
- JIP LN NVSE: [GetActorProcessingLevel](https://geckwiki.com/index.php?title=GetActorProcessingLevel), [GetActorsByProcessingLevel](https://geckwiki.com/index.php?title=GetActorsByProcessingLevel) — public extension documentation for the observable processing levels.
- Related parity pages: [Runtime](runtime.md), [World](world.md), [Acceptance](acceptance.md), [Formats and DLC](formats-dlc.md), [formats/cell-records.md](../formats/cell-records.md).
