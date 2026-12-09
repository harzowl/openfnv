# Actors and animation

Research ticket #176. A hypothesis map of actors and the animation stack: the actor object model, actor values, process levels, skeletons and the animation graph, locomotion, idles, furniture, first person, weapon animation, FaceGen, head tracking, death and ragdolls, and the actor state a save has to carry.

The local decompilation is an information aid for finding how something was done, not authority. Its codebase cleanliness and structure can be inaccurate or assumed. This page uses it only to get close to a behaviour; every lead must be confirmed against the retail oracle and public documentation. Its code, identifiers, comments, structure and assets are never copied. Nothing here is established original behaviour unless tagged `[documented]` or `[observed]`.

No retail runtime trace or animation capture was made for this page. Ordering, timers, thresholds and enum values that came from the decompilation are hypotheses with a named probe. Where a public default exists it is cited, but a documented default is not an observation of what the running game does with it.

Record layouts live in [Formats and DLC](formats-dlc.md) and [docs/formats/](../formats/). The cell, reference lifetime and reset rules live in [World](world.md). Frame order and process-list cadence live in [Runtime](runtime.md). The acceptance oracle and state schema live in [Acceptance](acceptance.md). This page links to those homes instead of restating them.

Settled Phase 2 choices live in [ADR 0009](../adr/0009-engine-parity-contract.md); the open decisions below remain research gaps.

## Sources and tags

- `[documented]` — owned by GECK, fopdoc, the FaceGen SDK, xEdit save definitions or a public format spec.
- `[observed]` — reproduced in the retail game. This page has no new oracle captures, so the tag appears only where an existing observation is cited.
- `[decomp lead]` — a **hypothesis** from the local decompilation. The cited unit and function locate a lead. Never authority, evidence, copied code or a design requirement.
- `[hypothesis]` — unconfirmed and not tied to a decompilation lead.

Decompilation-lead shorthand used below:

| Key | Unit |
| --- | --- |
| `ACT` | `fallout/ai/actor.cpp` |
| `CHAR` | `fallout/ai/character.cpp` |
| `PC` | `fallout/ai/playercharacter.cpp` |
| `HP` | `fallout/ai/highprocess.cpp` |
| `MHP` | `fallout/ai/middlehighprocess.cpp` |
| `PROC` | `fallout/ai/processlists.cpp` |
| `MOVER` | `fallout/ai/movement/actormover.cpp`, `playermover.cpp` |
| `AV` | `fallout_shared/actorvalue.cpp` |
| `AF` | `fallout_shared/aiformulas.cpp` |
| `ANIM` | `fallout_shared/animation.cpp` |
| `BIPED` | `fallout_shared/bipedanim.cpp` |
| `IDLE` | `fallout_shared/tesidleform.cpp`, `tesidlemanager.cpp` |
| `FURN` | `fallout_shared/tesfurniture.cpp` |
| `FG` | `fallout_shared/facegen/` |
| `RAG` | `fallout_shared/ragdolldata.cpp` |
| `REFR` | `fallout_shared/tesobjectrefr.cpp` |
| `EDL` | `fallout_shared/extradatalist.cpp` |
| `H` | `include/Actor.h`, `Character.h`, `MobileObject.h`, `BaseProcess.h`, `HighProcess.h`, `TESFurniture.h`, `TESIdleForm.h`, `BGSRagdoll.h`, `BSFaceGenAnimationData.h` |

## Answer

A Fallout: New Vegas actor is not one object. It is a placed reference (`ACHR` or `ACRE`), a runtime mobile-object layer that owns a process and speech state, and an actor layer that owns life state, actor values, combat, packages, animation, ragdolls and head tracking. `NPC_` and `CREA` are the base forms; `RACE`, `ARMA`, `HDPT`, `HAIR`, `EYES`, `BPTD`, `RGDL` and `IDLE` supply the appearance and animation data. `[documented: GECK Form Type IDs; fopdoc NPC_, CREA, RACE, ARMA, BPTD]` The class split is an engine implementation detail. `[decomp lead: H/Actor, Character, MobileObject, PlayerCharacter]`

The animation stack is shared across NPCs, creatures and the player, but the rigs are not. Human NPCs use a race and sex skeleton; creatures use their own skeleton and body-part data; the player has a separate first-person skeleton, biped and animation object. `[documented: GECK Animation Tab, Creatures]` `[decomp lead: PC/PlayerCharacter::GenerateNiNode]`

Four state families must stay separate in any implementation:

1. **Base data** — `NPC_`/`CREA` stats, race, head parts, animation type and FaceGen coefficients `[documented: fopdoc NPC_, CREA, RACE]`.
2. **Reference data** — placement, enable state, inventory, ownership, script variables and extra data `[documented: fopdoc REFR; xEdit save definitions]`.
3. **Actor runtime state** — life state, actor values, process tier, package, mover, animation and ragdoll `[decomp lead: H/Actor; ACT]`.
4. **Presentation state** — current clip, blend weights, FaceGen expression, head-track target and ragdoll pose. Some of this is rebuilt, some is saved, and the split is not fully documented. `[hypothesis]`

## Object model

### Reference, mobile object, actor, character

| Layer | Adds | State examples | Evidence |
| --- | --- | --- | --- |
| `TESObjectREFR` | A placed form in a cell | position, rotation, scale, enable/disable, ownership, inventory, script locals | `[documented: fopdoc REFR; Acceptance state schema]` |
| `MobileObject` | A process and a dialogue/speech layer | current process, process tier, talking target, voice flags | `[decomp lead: H/MobileObject; REFR/TESObjectREFR::SaveGame]` |
| `Actor` | Combat, actor values, packages, animation, ragdoll, head tracking | life state, critical stage, dead flag, combat target, actor values, killer, head-track timer | `[decomp lead: H/Actor; ACT]` |
| `Character` | A biped and humanoid equipment | biped object, armor rating/threshold, trespass, guard, equipped weight | `[decomp lead: H/Character; CHAR]` |
| `Creature` | A creature model list and body-part data | model list, body parts, creature sounds | `[decomp lead: H/Actor; GECK Creatures]` |
| `PlayerCharacter` | Player input, first/third person, perks, quests | camera mode, player actor-value arrays, first-person animation and node | `[decomp lead: H/PlayerCharacter; PC]` |

The actor layer is a superset of the reference layer: a dead actor is still a reference, and its corpse inventory and enable state remain reference data. A disabled actor may still have an actor record. `[hypothesis]`

### Life state

`GetLifeState` documents the observable values: alive 0, dying 1, dead 2, unconscious 3, reanimated 4 (unused), restrained 5, unconscious essential 6. Dying starts when health reaches zero and lasts for `fDyingTimer`; `OnDeath` runs after that timer, two seconds in vanilla. `[documented: GECK GetLifeState; GECK OnDeath]`

The decompilation's actor life-state enum has the same seven values, and the actor also has a separate dead flag and critical stage. `[decomp lead: H/ACTOR_LIFE_STATE, H/Actor]` **Hypothesis.** The dead flag and the life state can disagree during a load or a resurrect, so a port must decide which one is authoritative for `GetDead`, collision and activation. A probe that saves a dying actor and reloads it at different points inside `fDyingTimer` would settle the order.

### Base forms, templates and flags

`NPC_` carries configuration flags, factions, race, AI data, packages, class, stats, head parts, hair, eyes, FaceGen coefficients, height and weight. `CREA` is the creature equivalent with its own model list and body-part data. Both can use a template; the template-use flags decide which tabs are copied. `[documented: fopdoc NPC_, CREA; GECK NPC, Creatures]`

Two flags matter for animation parity:

- **No Low Level Processing** keeps an actor out of AI updates unless the player's loaded area includes it. `[documented: GECK NPC, Creatures]`
- **No Rotating to Head-track** stops the head-turn behaviour while still allowing a forced look during conversation. `[documented: GECK Animation Tab]`

**Hypothesis.** The first flag changes the process tier, not just AI: an actor outside the loaded area still needs a low-tier process. The second is enforced on the body-rotation path while the FaceGen look-at path remains available. Both need an oracle probe.

## Actor values

### Index and sections

`AVIF` records define actor value names, script names, descriptions, icons, type, dependencies and callbacks. `[documented: fopdoc AVIF; GECK ActorValue]` The documented index order starts with the AI attributes and SPECIAL, then derived attributes, conditions, skills, integer values, resistances and variables. `[documented: fopdoc Actor Values; GECK Stats List]`

The decompilation groups the indices into eight sections: AI attribute, attribute, derived attribute, skill, condition, integer value, resistance and variable. `[decomp lead: H/ActorValue.h; AV/ActorValue::GetActorValueForSectionIndex]` **Hypothesis.** The section is part of the value's identity and drives the UI page and the per-section clamp; do not treat the index as a flat list. A probe that edits an `AVIF` type and watches the Pip-Boy page would confirm it.

### Base value and three pools

The GECK documents the value model:

- **Base value** comes from the form or a formula, and `SetActorValue` can override it.
- **Temporary pool** comes from active effects with the Recover flag.
- **Permanent pool** comes from `ModActorValue`, skill books, and player-only abilities.
- **Damage pool** is a negative modifier changed by `DamageActorValue` and `RestoreActorValue`.

`GetActorValue` returns the final combination; `GetBaseActorValue`, `GetPermanentActorValue` and `GetActorValueModifier` expose the parts. `[documented: GECK ActorValue]`

The decompilation's owner interface exposes base, current, permanent, temporary, damage and permanent-adjustment getters, and the actor saves permanent and override modifier lists separately. `[decomp lead: H/ActorValueOwner; ACT/Actor::SaveGame]` **Hypothesis.** The save's permanent list is the permanent pool and its override list is the `SetActorValue` override; they are not interchangeable.

### Derivation

The GECK documents that skills and derived attributes come from formulas using SPECIAL and game settings, and that a GECK-entered offset is added for skills and some derived values. `[documented: GECK ActorValue; GECK Stats List]`

The decompilation's formulas are leads, not constants to copy:

- **Action Points** = Agility × setting + setting. `[decomp lead: AF/AiFormulas::AVDeriveActionPoints]`
- **Carry Weight** = Strength × setting + setting. `[decomp lead: AF/AiFormulas::AVDeriveCarryWeight]`
- **Critical Chance** = setting + Luck × setting. `[decomp lead: AF/AiFormulas::AVDeriveCriticalChance]`
- **Health and Fatigue** are computed from Endurance and settings through a derived-health helper. `[decomp lead: AF/AiFormulas::AVDeriveHealth, CalculateDerivedFatigue]`
- **Melee Damage** derives from Strength. `[decomp lead: AF/AiFormulas::AVDeriveFromPrimary]`
- **Healing Rate** selects one of several settings by Endurance. `[decomp lead: AF/AiFormulas::AVDeriveHealingRate]`
- **Resistances** and **body-part conditions** have their own derived callbacks. `[decomp lead: AF/AiFormulas::AVDeriveResistance, AV_DeriveBodyPartCondition]`

**Hypothesis.** The setting names are the documented `f*` gameplay settings, so an implementation can be data-driven rather than hard-coded. The exact rounding and the order of permanent, temporary and damage pools need an oracle check.

### Clamping

The decompilation clamps a value to `0..100` when the value's flag `0x10` is set, and to a minimum of 0 or 1 and a maximum of 10 when flag `0x8` is set. `[decomp lead: AV/ActorValue::ClampValue]` **Hypothesis.** Those flags correspond to skills and SPECIAL respectively; a modded `AVIF` can change the clamp, so the rule must come from the record, not the index.

## Process levels

The runtime page owns the tier cadence and the frame sites. This section owns the actor-side state machine.

The four tiers are high, middle-high, middle-low and low. High is the full AI, animation and combat process; the lower tiers keep packages, timers and a reduced update. `[decomp lead: H/PROCESS_TYPE, H/ProcessLists]` [Runtime](runtime.md#process-lists) owns the update cadence.

The actor asks for a tier from its cell load state; `ChangeProcessLevel` compares the current and requested tier and performs one of four transitions. A high transition starts the high process; lower transitions exchange the process object and remove the actor from the high list when it is not persistent. `[decomp lead: ACT/Actor::ChangeProcessLevel, MovetoHigh, MovetoLow; PROC]`

The high transition does more than allocate: it moves the actor into the high process array, initialises bone LOD, sets up the phantom, and may create or enable the ragdoll. The low transition ends interrupt packages, may restore health and conditions for a low-detail actor, copies the package state and inserts the new process at the low tier. `[decomp lead: ACT/Actor::MovetoHigh, MovetoLow]` **Hypothesis.** These side effects happen only on a tier change, not every frame; a probe that watches health and package state across a long walk away and back would confirm it.

**Hypothesis.** Combat, a quest item, a follower and a conversation pin an actor high regardless of distance. The decompilation's `CanAddActorToList` and process-array head/tail checks are the likely mechanism. `[decomp lead: PROC/ProcessLists::CanAddActorToList, AddReference, RemoveReference]`

## Skeleton and animation graph

### Skeleton sources

Human NPCs use the race and sex skeleton. The GECK states that an NPC's skeleton field is ignored in Fallout 3/New Vegas and reverts to the default, and that creatures have their own skeletal and animation system. `[documented: GECK Animation Tab, Creatures]` [Formats and DLC](formats-dlc.md#kf-animation) owns the KF container. This page owns how the game uses it.

The skeleton is a NIF node tree. Named nodes matter: the head chain, `Bip01 Head`, `Camera1st`, `Bip`, `Bip01 Looking`, weapon and shield nodes, and the `HeadTrack` float extra data used by head tracking. `[documented: GECK NIF Animation Controllers]` `[decomp lead: PC/PlayerCharacter::GenerateNiNode; ACT/Actor::CreateRagdollInstance]`

### Biped objects and armor addons

A humanoid has 20 biped object slots: head, hair, upper body, left/right hand, weapon, Pip-Boy, backpack, necklace, headband, hat, glasses, nose ring, earrings, mask, choker, mouth object and three body addons. The GECK lists the same slots and what each one hides or enables. `[documented: GECK Armor]` The decompilation's enum matches that order. `[decomp lead: H/BIPED_OBJECT]` The GECK documents armor addons as accessories attached through a form list, with male and female models. `[documented: GECK ArmorAddon; fopdoc ARMA]`

Five attachment bones are singled out: head, weapon, Pip-Boy, backpack and necklace. `[decomp lead: H/BIPED_BONE]` **Hypothesis.** Those are the only bones the biped layer needs by name; the rest of the equipment is skinned to the skeleton.

### Biped assembly

The biped owns the root node, the attachment bones and the 20 object slots. Attaching a part loads its model, applies the race/sex texture set, attaches FaceGen to the head, and updates the skin instance. `[decomp lead: BIPED/BipedAnim::AttachSkinnedObject, AttachFaceGenNode, SetBipedPart, UpdateRaceSex, LoadBipedParts]`

**Hypothesis.** A slot's visible model can be absent, hidden by a flag, or replaced by a first-person model. The first-person model is chosen by a separate path and only for the player. `[decomp lead: BIPED/BipedAnim::Get1stPersonModel, IsSlotHidden, CanLoadHiddenBipedObjects]`

### KF and the controller graph

A KF is a `NiControllerSequence` with controlled blocks, each naming a target node, a controller type and an interpolator. Transform interpolators hold keyframes; text keys mark start, end, hit and sound events; cycle type selects once, loop or backward. `[documented: GECK Animation Tab]` [Formats and DLC](formats-dlc.md#kf-animation) lists the container facts and the NIF schema source.

`TESAnimGroup` holds the group type, frame count, times, root speed, section priorities, blend counts, parent name and sound entries. `[decomp lead: H/TESAnimGroup]` **Hypothesis.** The section priority array decides which clip wins when two clips target the same body section; the blend counts are the cross-fade duration in frames.

### Groups and sections

The GECK documents that animations in the same group cannot play simultaneously, that a transition blends the old and new clip, and that different groups can layer, for example an attack while moving. `[documented: GECK Animation Tab]`

The documented idle record sections are idle, movement, left arm, left hand, weapon, weapon up, weapon down and special idle, with whole-body and upper-body as higher-level sections. `[documented: fopdoc IDLE; GECK Idle Animations]` The decompilation adds a section count of eight and section values 20, 21 and 23 for whole body, upper body and special-idle-only. `[decomp lead: H/ANIM_GROUP_SECTION]` **Hypothesis.** The higher section values are control values, not extra layers; they terminate or override the lower sections.

### Playback and fallback

`PickBestAnimation` tries the requested group, then the variant and iron-sights fallbacks, then the weapon-type fallbacks, then a lower group with the same action. `[decomp lead: ANIM/Animation::PickBestAnimation]` **Hypothesis.** The exact fallback order is a decompilation constant. A probe that removes one KF from a race folder and watches which clip substitutes would confirm the chain.

The animation object also keeps a current sequence, a queued special idle, a lip-sync time and a morph key. `[decomp lead: ANIM/Animation; H/AnimIdle]`

### Update

Animation is advanced in several places, not one. [Runtime](runtime.md#animation) owns the frame sites; this page only records that the scene-graph controller advance, actor animation, parallel movement, cell animation and render-safe scene-graph update are separate passes. `[decomp lead: ANIM]`

The animation delta is the frame delta multiplied by a setting and is zero in a menu. `[decomp lead: fallout/misc/main.cpp/Main::OnIdle_UpdateTimer]` **Hypothesis.** The player's first-person and third-person animations receive the same delta but may update on different passes.

## Locomotion

### Movement mode

The decompilation packs movement into four modes: walk, sneak, swim and fly, crossed with a forward/back/left/right direction and normal/fast speed. `[decomp lead: H/ANIM_GROUP_MOVE_ENUM, H/ANIM_GROUP_ENUM]` **Hypothesis.** The mode selects the KF prefix; it is not a free animation choice.

The GECK's movement flags are the design-facing side: Flies, Walks, Swims, Immobile, Biped, Not Pushable, No Combat in Water and No Rotating to Head-track. `[documented: GECK Animation Tab]`

### Speed

`SpeedMult` is actor value 21. `[documented: fopdoc Actor Values]` The GECK documents that an armor's Light/Medium/Heavy class applies a speed penalty through `fMoveMediumArmorPenalty` and `fMoveHeavyArmorPenalty`. `[documented: GECK Armor]`

The decompilation computes walk speed from `SpeedMult`, armor class, two-handed weapon type, left/right mobility conditions and several settings, then run speed is walk × `fMoveRunMult`. `[decomp lead: fallout_shared/gameplayformulas.cpp/GamePlayFormulas::GetActorWalkSpeed, GetActorRunSpeed]` **Hypothesis.** The formula is data-driven but the setting names, the crippled-leg and encumbrance terms, and the rounding need an oracle check; do not copy the numeric chain.

### Package and player control

Packages can force Always Run, Always Sneak, Allow Swimming, Allow Falls and No Idle Anims. `[documented: GECK Packages]` The actor also has force-run and force-sneak flags that save. `[decomp lead: H/Actor; ACT/Actor::SaveGame]` **Hypothesis.** Package flags and actor flags are combined per frame; the last writer wins.

### Swimming, jumping and falling

Swimming is a movement mode, and WaterBreathing is an actor value. `[documented: GECK Animation Tab; GECK Stats List]` The decompilation derives a breath time from Endurance and two settings. `[decomp lead: AF/GamePlayFormulas_SwimBreathTime]` Jump start, loop, land, directional loops and landing clips are separate animation groups. `[decomp lead: H/ANIM_GROUP_ENUM]` **Hypothesis.** The movement mode chooses the jump variant from the actor's velocity at take-off and landing.

## Idles

### IDLE record

`IDLE` holds a model path, conditions, a parent idle, a previous sibling, and DATA: animation group section, looping min/max, replay delay and a No Attacking flag. `[documented: fopdoc IDLE]` The GECK adds art file, loop forever, Must Return a File and the idle tree. `[documented: GECK Idle Animations]`

### Tree and selection

The idle manager starts at the actor's skeleton root, checks the first child, recurses into the first matching child, and returns the deepest matching idle. If the chosen idle has no KF file and Must Return a File is set, it continues with the next sibling; if the flag is clear, it returns no idle. `[documented: GECK Idle Animations]`

The decompilation adds a replay-delay list that suppresses an idle that has just played, and a parent/child `NiFormArray`. `[decomp lead: IDLE/TESIdleForm::FindIdleFormForObject; H/TESIdleForm]` **Hypothesis.** The replay delay is per actor and per idle, and a child idle inherits the parent's conditions. A probe that forces `PickIdle` twice would confirm both.

### Random idles and energy

Random idles are driven by the actor's energy level and a timer; low energy idles more often. Sleeping, eating, yielding and getting up all ask the idle manager for a clip. `[documented: GECK Idle Animations]` `[decomp lead: AF/AiFormulas::ComputeTimeTillNextWander]` **Hypothesis.** The energy timer is the same value that drives sandbox wandering; the two uses are not independent.

### Special idles and scripts

`PickIdle`, `PlayIdle`, `PlayGroup` and `LoopGroup` are the script-visible entry points. `[documented: GECK Function Page]` The decompilation's `AnimIdle` has replace, queue, auto and auto-exclusive play types, and the animation object keeps a queued special idle. `[decomp lead: H/AnimIdle; ANIM]` **Hypothesis.** Auto-exclusive cancels a queued special idle when a higher-priority action arrives; replace immediately stops the current clip on the same section.

### Idle markers

`IDLM` is an idle marker with an idle collection. Patrol, sandbox and UseItemAt packages use it; the marker has a facing direction and a patrol idle time, topic and result script. `[documented: GECK Idle Markers; fopdoc IDLM; GECK Packages]` The decompilation keeps a timer and a pick type on the idle collection. `[decomp lead: H/BGSIdleCollection; H/BGSIdleMarker]`

## Furniture

### Record and markers

`FURN` is an activator with a model and an `MNAM` marker bitmask. `[documented: fopdoc FURN]` The model supplies `FurnitureMarker` entries; the GECK lets a designer enable individual markers. `[documented: GECK Furniture]`

The decompilation reads the marker number from the NIF extra data and maps marker numbers 0–9 to sleep, 10–20 and 26 to sit, with 40 marker offsets from settings. `[decomp lead: FURN/TESFurniture::IsFurnitureSleepMarker, IsFurnitureSitMarker, GetMarkerOffset; H/FurnitureMark]` **Hypothesis.** The numbers and the 40-entry table are data conventions, not public API. A probe that sits on each marker of one chair and records the pose would confirm the mapping.

### Sit and sleep state

The decompilation's sit/sleep state machine is: normal, load sit idle, want to sit, wait for sit animation, sitting, want to stand, load sleep idle, want to sleep, wait for sleep animation, sleeping, want to wake. `[decomp lead: H/SIT_SLEEP_STATE]` **Hypothesis.** The state is actor state, not furniture state, and it saves with the process.

### Use flow

A package finds the closest free marker, paths to it, sets the actor position and furniture heading, then plays the sit or sleep idle. `[decomp lead: HP/MiddleHighProcess furniture path; ACT/Actor::SetFurnitureHeading]` The GECK warns that a furniture reference used by a package must be persistent. `[documented: GECK Furniture]`

**Hypothesis.** The marker is reserved for the actor while it walks to the furniture, so two actors cannot target the same marker. The decompilation's `GetClosestFreeMarker` path is the lead.

## First person

### Separate rig

The player has a separate first-person NIF with `Camera1st`, `Bip` and `Bip01 Looking` nodes, a separate `Biped` and a separate `Animation`. `[decomp lead: PC/PlayerCharacter::GenerateNiNode]` **Hypothesis.** The third-person body is still loaded and animated while first person is active; only its visibility and some sound routing change.

### Switching

`SetFirstPerson` flips the camera mode, remembers the previous third-person state, and calls `Show1stPerson`. `Show1stPerson` culls the hidden rig, moves the first-person node to the camera, copies the magic-node children, and routes weapon idle and attack sounds to the listener. `[decomp lead: PC/PlayerCharacter::SetFirstPerson, Show1stPerson]`

Iron sights can force a temporary first-person mode and a scope overlay. `[decomp lead: PC/PlayerCharacter::ForceTemp1stPerson]` **Hypothesis.** The temporary mode is what the GECK's "Don't Use 1st Person IS Animations" flag bypasses; the exact fallback is a probe.

### Weapon model

`WEAP` has a first-person model (`WNAM`) and seven mod variants (`WNM1`–`WNM7`), plus a biped model list (`BIPL`) for armor addons. `[documented: fopdoc WEAP; GECK Weapons]` **Hypothesis.** The first-person model replaces the default model only for the player; other actors always use the default model, as the GECK states.

### Animation set

Third-person character animation lives under `meshes\characters\_male`; first-person under `meshes\characters\_1stperson`; special actor animations under `specialanims`. `[documented: GECK Animation Tab]` **Hypothesis.** The first-person folder is selected by rig, not by camera mode, so a forced first-person third-person body still uses the third-person KFs.

## Weapon animation

### Weapon data

`WEAP` DNAM supplies animation type, animation multiplier, attack multiplier, reach, grip animation, reload animation, attack animation, iron-sights flags, fire rate, shots per second and the first/third-person iron-sights flags. `[documented: fopdoc WEAP; GECK Weapons]`

### Groups

The decompilation's weapon groups are hand-to-hand, one-hand melee, two-hand melee, one-hand pistol, two-hand rifle, two-hand automatic, two-hand handle, two-hand launcher, one-hand grenade, one-hand mine and lunchbox mine. `[decomp lead: H/ANIM_GROUP_WEAPON_ENUM]` The action groups include equip, unequip, holster, aim, aim up/down, iron sights, attack left/right/3–9, attack loops, power attacks, throws, mines, reload A–Z and jams A–Z. `[decomp lead: H/ANIM_GROUP_ENUM]`

**Hypothesis.** The weapon type selects the KF prefix and the attack animation index comes from the weapon record; a missing clip falls back through `PickBestAnimation`.

### Action queue and timing

The decompilation's process animation actions are equip, unequip, attack, eject, follow-through, throw, throw attach, block, recoil, reload, stagger, dodge, lower body, special idle, script animation, reload-loop start/end/loop. `[decomp lead: H/BaseProcess.h/_AnimationAction]` **Hypothesis.** An action is a queued state with a timer, not a direct clip play; the text keys in the KF mark the hit, eject and sound points that advance it.

The GECK's weapon page documents that a weapon with no reload animation crashes on equip in New Vegas. `[documented: GECK Weapons]` That is a validation rule, not a fallback.

### First person and iron sights

The first-person model and first-person KFs are separate. The weapon's animation type chooses the action; the iron-sights flags disable the first- or third-person iron-sights animation. `[documented: GECK Weapons; fopdoc WEAP]` **Hypothesis.** The iron-sights transition blends between the aim and aim-IS groups, and the scope overlay is separate from the weapon model.

## Face morphs

### File family

FaceGen uses `.ctl` controls and densities, `.egm` geometry morphs, `.egt` texture morphs and `.tri` base mesh with morphs. `[documented: FaceGen SDK File Formats; GECK TRI Files]` The SDK also defines an `.fg` face-coefficient file; the retail inventory in [Formats and DLC](formats-dlc.md#facegen) does not list one, so FNV's runtime use of `.fg` is unconfirmed. That page owns the inventory and the exact file coverage.

The GECK's TRI page lists the vanilla morph names, including `Aah`, `Anger`, `BigAah`, `BrowDownLeft`, `Eee`, `Happy`, `MoodNeutral`, `BlinkLeft`, `LookLeft`, `LookUp` and the rest. `[documented: GECK TRI Files]`

### Actor data

`RACE` supplies head parts, hair, eyes, FaceGen clamps, and male/female FaceGen geometry-symmetric, geometry-asymmetric and texture-symmetric byte arrays. `NPC_` supplies its own head parts, hair, eyes, hair colour and the same three FaceGen arrays. `[documented: fopdoc RACE, NPC_]`

### Runtime assembly

The decompilation loads an EGM companion next to the head model, builds the head mesh, applies the symmetric and asymmetric geometry modes, applies the texture modes, and keeps coordinate arrays sized 50, 30 and 50. `[decomp lead: BIPED/BipedAnim::LoadFaceGenModel; FG/BSFaceGenManager::InitializeFaceGenCoordinates; H/BSFaceGenModel]` **Hypothesis.** The three arrays are geometry-symmetric, geometry-asymmetric and texture modes; the exact mapping from record bytes to array slots needs an independent decode.

### Animated morphs

FaceGen animation data has four morph families: phoneme, expression, modifier and custom. `[decomp lead: H/BS_FACEGEN_MORPH_TYPE; H/BSFaceGenAnimationData]` The GECK documents the observable IDs:

- **Expressions** (one at a time): Anger, Fear, Happy, Sad, Surprise, MoodNeutral, MoodAfraid, MoodAnnoyed, MoodCocky, MoodDrugged, MoodPleasant, MoodAngry, MoodSad, Pained, CombatAnger.
- **Phonemes** (mouth only): Aah, BigAah, BMP, ChjSh, DST, Eee, Eh, FV, i, k, N, Oh, OohQ, R, Th, W.
- **Modifiers** (eyes, brow, head): BlinkLeft/Right, BrowDown/In/Up Left/Right, LookDown/Left/Right/Up, SquintLeft/Right, HeadPitch, HeadRoll, HeadYaw.

`[documented: GECK ModifyFaceGen]`

**Hypothesis.** Expressions, phonemes and modifiers are blended as weighted morph targets, and the head pitch/roll/yaw modifiers are the same channel as head tracking. A probe that plays a phoneme and a modifier together would confirm that they are independent.

The GECK notes that `ModifyFaceGen` takes a second or two to start, so the morph system has a transition, not an instant set. `[documented: GECK ModifyFaceGen]` The decompilation has transition targets and fade-out helpers. `[decomp lead: FG/BSFaceGenAnimationData::SetTransitionDuration, FadeOutMorphs]`

## Head tracking

### Data

`BPTD` carries per-part flags: Severable, IK Data, Biped Data, Explodable, Is Head, Headtracking, and Tracking Max Angle. `[documented: fopdoc BPTD; GECK Body Part]` The GECK describes Tracking Max Angle as the largest angle the actor turns its head, and Start Node as the base bone. `[documented: GECK Body Part]`

The actor base's No Rotating to Head-track flag, a package's HeadTracking Off flag, and `StartConversation`'s head-track argument are the design-facing switches. `[documented: GECK Animation Tab, Packages, StartConversation]` A skeleton's `NiFloatExtraDataController` named `HeadTrack` is the animation-side channel. `[documented: GECK NIF Animation Controllers]`

### Target selection

The decompilation keeps six head-track target slots: default, action, combat, dialog, script and procedure. `[decomp lead: H/BaseProcess.h/_HeadTrackType; H/HighProcess.h]` **Hypothesis.** The slots let different systems request a target without overwriting each other; the highest-priority live slot wins.

Target selection uses a package target for dialogue/combat package types or scores eligible actors, preferring the player within a short distance. It rejects the actor itself, disabled or nodeless targets, targets beyond a distance setting, targets too close (except the player or package target), and targets behind a maximum angle. `[decomp lead: ACT/Actor::SelectTarget, CanHeadTrack; AF]` **Hypothesis.** The score is distance-weighted and the player is biased; the exact weights need an oracle probe.

### Turn versus look

The head-track update runs on a timer. It chooses a target, then either rotates the whole actor when the target is outside a body-turn threshold or drives the look IK to the target. `[decomp lead: ACT/Actor::HandleHeadTracking]`

Head tracking is suppressed when the actor is in a weapon animation group, when a head animation is playing, when the actor is dead or ragdolled, and in some game modes. `[decomp lead: ACT/Actor::HandleHeadTracking]` **Hypothesis.** The weapon-group suppression is what stops an actor from tracking while aiming or firing; the exact group check is a decompilation constant.

## Death and ragdoll

### Life state and death flow

Health reaching zero starts the dying state for `fDyingTimer`; `OnDeath` runs after it. `[documented: GECK GetLifeState; GECK OnDeath]` The decompilation's kill path stops dialogue and combat, clears the target, applies crime/alarm effects, ends the package, sets a life state, and calls the death handler. `[decomp lead: ACT/Actor::Kill, DoDeathStuff]` **Hypothesis.** The death handler runs more than once unless guarded by a flag; the actor's `bSetOnDeath`-style guard is the lead.

Essential actors become unconscious or essential-down instead of dead; the GECK documents that an essential actor knocked out and crippled recovers limb health on getting up. `[documented: GECK NPC, Creatures, GetLifeState]`

### Death animation and pose

The death animation group is 224. `[decomp lead: H/ANIM_GROUP_ENUM]` The GECK's Body Part page documents a Pose Matching `.psa` path per body part; NifSkope describes `.psa` as a pose array assigned to an actor's ragdoll on death. `[documented: GECK Body Part; GECK NifSkope]`

The decompilation creates a ragdoll instance from the skeleton, uses the body-part data for look, foot and grab IK, and loads a `Death.psa` pose for pose matching. `[decomp lead: ACT/Actor::CreateRagdollInstance]` **Hypothesis.** The `.psa` is a fallback pose used before or instead of a death clip; the exact precedence needs a probe.

### Ragdoll data

`RGDL` is the ragdoll form. It holds a model, feedback data, foot IK, look IK, grab IK, pose-matching data, a skeleton id and body-part data. `[documented: fopdoc RGDL, BPTD]` `[decomp lead: H/BGSRagdoll]`

The GECK documents ragdoll templates (`.rdt`): a root `NiNode` with a `bhkRagdollTemplate` named RDT, containing `bhkRagdollTemplateData` blocks named after bones. It also documents that templates do not reset when armor is removed and can affect all loaded NPCs. `[documented: GECK Ragdoll Template]` **Hypothesis.** The template overrides mass, friction, restitution and constraints per armor piece; it is not a second skeleton.

### Dismemberment and explosion

`BPTD` marks parts Severable or Explodable and gives debris, explosion, impact data, decal count and a limb replacement model. `[documented: fopdoc BPTD; GECK Body Part]` **Hypothesis.** The death path and the hit path share the body-part table, so dismemberment is not purely a ragdoll feature. This is a combat-page concern as much as an animation one.

## Save-visible actor state

The public xEdit save definitions decode a changed actor as a changed mobile object plus actor fields. The mobile object carries the process level, the reference data, the current package, the low/middle/high process blocks, the actor mover and pathing request/solution. The actor carries the life state, permanent and override modifiers, disposition modifiers, the actor base and template references, and the animation sub-buffer. A player `ACHR` adds three actor-value arrays. `[documented: xEdit FNV save definitions]`

The actor save also carries force-run, force-sneak, process-me, action and head-track timers, combat targets, killer, crime counters, water/swimming state, emotion, critical stage, death flag and container-reset state. `[decomp lead: ACT/Actor::SaveGame, LoadGame]` **Hypothesis.** Some of those fields are redundant with the process or the base form; the save keeps them because a load can occur before the process is rebuilt.

Extra data is part of the actor save, not a separate record. The decompilation's slots include saved animation, saved Havok data, ragdoll data and a head-track target. `[decomp lead: EDL/ExtraDataList::SetSavedAnimation, SetSavedHavokData, SetRagdollData, SetHeadTrackTargetExtra]` **Hypothesis.** The saved animation string is the last finished sequence; the saved Havok blob is the ragdoll pose; both are restored only when the 3D exists.

### What must be carried

| State | Why | Evidence |
| --- | --- | --- |
| Life state, dead flag, killer | Death, crime, essential knockout | `[documented: xEdit save; GECK GetLifeState]` `[decomp lead: ACT]` |
| Actor values and modifier pools | Health, skills, temporary effects, damage | `[documented: GECK ActorValue; xEdit save]` |
| Process tier and package | AI resumes at the right level and package | `[documented: xEdit save]` `[decomp lead: PROC]` |
| Mover and pathing request/solution | An actor mid-path resumes or replans | `[documented: xEdit save]` |
| Animation sub-buffer | Current sequence, time, blend and special idle | `[documented: xEdit save]` `[decomp lead: ANIM/Animation::SaveGame]` |
| Ragdoll pose and saved Havok data | A corpse keeps its pose | `[decomp lead: EDL; RAG]` |
| Head-track target and timer | A conversation or script look survives a load | `[decomp lead: ACT; H/HighProcess]` |
| Furniture marker and sit/sleep state | An actor resumes sitting or sleeping | `[decomp lead: H/SIT_SLEEP_STATE; HP]` |
| Inventory, equipment, ownership | Corpse loot and equipped model | `[documented: fopdoc REFR; Acceptance state schema]` |

**Hypothesis.** FaceGen expression, phoneme and modifier weights are transient; the persistent face is the base record's coefficients, not the animated morph state. The save's player block has a field the public definition links to FaceGen, so this needs a save round-trip probe.

### Load ordering

The decompilation loads the actor's default worn items first, restores the death state, sets the process level, then reads the actor fields and modifiers. `[decomp lead: ACT/Actor::LoadGame; CHAR/Character::LoadGame]` **Hypothesis.** The process level must be set before the actor values and animation because the high process allocates the caches those fields use. A probe that saves an actor at each tier and reloads it would confirm the order.

### Reset and ageing

Actor references follow the world reset rules. A temporary actor's reference is recreated from file when its cell reloads; a persistent actor, quest actor or player teammate survives. `[documented: GECK NPC, Creatures]` [World](world.md#load-unload-and-reset) owns the reset boundary. The decompilation's expired-reference pass is a lead, not a separate rule. `[decomp lead: REFR; fallout_shared/tesobjectcell.cpp/HandleExpiredReferences]`

## Candidate checks before design

Each probe is small and produces one expected value.

1. **Life-state boundary.** Save a dying actor at 0.5 s and 3 s after death, reload, and read `GetLifeState` and `GetDead`. Confirms the dying-to-dead transition and the saved field.
2. **Actor-value pools.** Apply a temporary effect, a permanent ability and direct damage to one value, save, reload, and read the four getters. Confirms which pool each mechanism writes.
3. **Tier change.** Walk an actor out of the loaded area and back while watching health, package and animation. Confirms the tier side effects and the low-tier health restore.
4. **Idle replay.** Force `PickIdle` twice on the same actor and record the chosen KF. Confirms the replay-delay and sibling order.
5. **Furniture markers.** Sit on each enabled marker of one furniture model and record the pose and heading. Confirms the marker numbering and offset table.
6. **First-person rig.** Toggle first/third person with a weapon drawn and compare the visible body, weapon model and sound routing. Confirms the separate rig and the model swap.
7. **Weapon fallback.** Remove one weapon KF and record the substitute clip. Confirms the `PickBestAnimation` fallback order.
8. **Iron sights.** Toggle the two iron-sights flags and record which animation plays in each camera mode. Confirms the first/third-person split.
9. **Face morph composition.** Play a phoneme and a modifier together, then an expression, and capture the face. Confirms the four morph families and the transition time.
10. **Head-track suppression.** Aim a weapon at an actor and watch its head; then start a conversation. Confirms weapon-group suppression and forced dialogue tracking.
11. **Ragdoll pose.** Kill an actor on a slope, save before and after it settles, reload, and compare the corpse pose. Confirms the saved Havok/ragdoll state and the pose-matching fallback.
12. **FaceGen persistence.** Change an NPC's FaceGen coefficients, play an expression, save, reload, and compare the neutral face and the expression. Confirms which part is persistent.

## Open questions

- Which of the four state families actually persists for a non-player actor, and which is rebuilt from the base form and cell? `[hypothesis]`
- Does the dead flag or the life state win during a load, and when exactly does `OnDeath` fire relative to presentation? `[hypothesis]`
- Are the actor-value clamp flags part of `AVIF`, and can a mod change them? `[hypothesis]`
- Which process-tier transitions restore health, conditions or packages, and which only move the process object? `[hypothesis]`
- Is the animation graph a strict section-priority blend, or does the last writer win per node? `[hypothesis]`
- Does the first-person rig animate while hidden in third person, and does its animation consume the same delta? `[hypothesis]`
- Which KF fallback is used when a race, sex or weapon folder is missing a clip? `[hypothesis]`
- Is the idle energy timer shared with sandbox wandering? `[hypothesis]`
- Are furniture marker numbers a fixed convention or data from the NIF? `[hypothesis]`
- Which facial morph weights save, if any? `[hypothesis]`
- Are head-track targets saved per slot, and does a load restore the slot or only the current target? `[hypothesis]`
- Is the `.psa` a pre-ragdoll pose, a fallback for skeletons without a ragdoll, or both? `[hypothesis]`
- Do ragdoll templates actually apply in retail, given the documented armour-removal bug? `[hypothesis]`
- Which death path sets the life state, and which path only sets the dead flag? `[hypothesis]`
- Does the save carry the player's first-person rig state, or only the camera mode? `[hypothesis]`

## Sources

### Decompilation leads

Paths are relative to the decompilation root. They locate a behaviour only; none is a name to copy into code.

- `fallout/ai/actor.cpp` — `Actor::ChangeProcessLevel`, `MovetoHigh`, `MovetoLow`, `Kill`, `DoDeathStuff`, `ClearDeathState`, `CreateRagdollInstance`, `HandleHeadTracking`, `SelectTarget`, `CanHeadTrack`, `CalculateRunSpeed`, `SaveGame`, `LoadGame`.
- `fallout/ai/character.cpp` — `Character::LoadGame`, `SaveGame`, `GetCurrentBiped`.
- `fallout/ai/playercharacter.cpp` — `PlayerCharacter::GenerateNiNode`, `SetFirstPerson`, `Show1stPerson`, `ForceTemp1stPerson`.
- `fallout/ai/highprocess.cpp` — `Actor::DoDeathStuff`, furniture path and marker helpers.
- `fallout/ai/processlists.cpp` — process-array add/remove, tier updates.
- `fallout/ai/movement/actormover.cpp`, `playermover.cpp` — movement mode, pathing state and save.
- `fallout_shared/actorvalue.cpp` — registration, sections, clamping, derived callbacks.
- `fallout_shared/aiformulas.cpp` — derived actor-value formulas.
- `fallout_shared/animation.cpp` — `Animation::PickBestAnimation`, `StartGroup`, `SpecialIdle*`, `SaveGame`.
- `fallout_shared/bipedanim.cpp` — `BipedAnim::AttachSkinnedObject`, `AttachFaceGenNode`, `LoadBipedParts`, `Get1stPersonModel`, `LoadFaceGenModel`.
- `fallout_shared/tesidleform.cpp`, `tesidlemanager.cpp` — idle conditions, tree selection, replay delay.
- `fallout_shared/tesfurniture.cpp` — marker flags, sit/sleep marker numbering, marker offsets.
- `fallout_shared/facegen/` — `BSFaceGenManager`, `BSFaceGenAnimationData`, `BSFaceGenModel`, morph data.
- `fallout_shared/ragdolldata.cpp` — ragdoll bone pose read/apply.
- `fallout_shared/tesobjectrefr.cpp` — reference save, animation load, extra data.
- `fallout_shared/extradatalist.cpp` — saved animation, saved Havok data, ragdoll data, head-track target.
- `include/Actor.h`, `Character.h`, `MobileObject.h`, `BaseProcess.h`, `HighProcess.h`, `TESAnimGroup.h`, `TESIdleForm.h`, `TESFurniture.h`, `BGSRagdoll.h`, `BSFaceGenAnimationData.h`, `ANIM_GROUP_ENUM.h`, `BIPED_OBJECT.h`, `SIT_SLEEP_STATE.h` — layout and enum leads.

### Public documentation

- fopdoc, Fallout: New Vegas records: [`NPC_`](https://tes5edit.github.io/fopdoc/FalloutNV/Records/NPC_.html), [`CREA`](https://tes5edit.github.io/fopdoc/FalloutNV/Records/CREA.html), [`RACE`](https://tes5edit.github.io/fopdoc/FalloutNV/Records/RACE.html), [`ARMA`](https://tes5edit.github.io/fopdoc/FalloutNV/Records/ARMA.html), [`WEAP`](https://tes5edit.github.io/fopdoc/FalloutNV/Records/WEAP.html), [`IDLE`](https://tes5edit.github.io/fopdoc/FalloutNV/Records/IDLE.html), [`ANIO`](https://tes5edit.github.io/fopdoc/FalloutNV/Records/ANIO.html), [`FURN`](https://tes5edit.github.io/fopdoc/FalloutNV/Records/FURN.html), [`IDLM`](https://tes5edit.github.io/fopdoc/FalloutNV/Records/IDLM.html), [`BPTD`](https://tes5edit.github.io/fopdoc/FalloutNV/Records/BPTD.html), [`RGDL`](https://tes5edit.github.io/fopdoc/FalloutNV/Records/RGDL.html), [`AVIF`](https://tes5edit.github.io/fopdoc/FalloutNV/Records/AVIF.html), [Actor Values](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Values/Actor%20Values.html).
- GECK Wiki (archived): [ActorValue](https://web.archive.org/web/2023id_/https://geckwiki.com/index.php?title=Actor_Values), [Stats List](https://web.archive.org/web/2023id_/https://geckwiki.com/index.php?title=Stats_List), [Animation Tab](https://web.archive.org/web/2023id_/https://geckwiki.com/index.php?title=Animation_Tab), [Idle Animations](https://web.archive.org/web/2023id_/https://geckwiki.com/index.php?title=Idle_Animations), [Idle Markers](https://web.archive.org/web/2023id_/https://geckwiki.com/index.php?title=Idle_Markers), [Furniture](https://web.archive.org/web/2023id_/https://geckwiki.com/index.php?title=Furniture), [Body Part](https://web.archive.org/web/2023id_/https://geckwiki.com/index.php?title=Body_Part), [NIF Animation Controllers](https://web.archive.org/web/2023id_/https://geckwiki.com/index.php?title=NIF_Animation_Controllers), [Weapons](https://web.archive.org/web/2023id_/https://geckwiki.com/index.php?title=Weapons), [Ragdoll Template](https://web.archive.org/web/2023id_/https://geckwiki.com/index.php?title=Ragdoll_Template), [NifSkope](https://web.archive.org/web/2023id_/https://geckwiki.com/index.php?title=NifSkope), [TRI Files](https://web.archive.org/web/2023id_/https://geckwiki.com/index.php?title=TRI_Files), [ModifyFaceGen](https://web.archive.org/web/2023id_/https://geckwiki.com/index.php?title=ModifyFaceGen), [GetLifeState](https://web.archive.org/web/2023id_/https://geckwiki.com/index.php?title=GetLifeState), [OnDeath](https://web.archive.org/web/2023id_/https://geckwiki.com/index.php?title=OnDeath), [NPC](https://web.archive.org/web/2023id_/https://geckwiki.com/index.php?title=NPC), [Creatures](https://web.archive.org/web/2023id_/https://geckwiki.com/index.php?title=Creatures), [Armor](https://web.archive.org/web/2023id_/https://geckwiki.com/index.php?title=Armor), [ArmorAddon](https://web.archive.org/web/2023id_/https://geckwiki.com/index.php?title=ArmorAddon), [HeadPart](https://web.archive.org/web/2023id_/https://geckwiki.com/index.php?title=HeadPart), [StartConversation](https://web.archive.org/web/2023id_/https://geckwiki.com/index.php?title=StartConversation), [Packages](https://web.archive.org/web/2023id_/https://geckwiki.com/index.php?title=Category:Packages).
- FaceGen SDK, [File Formats](https://facegen.com/dl/sdk/doc/manual/fileformats.html) — CTL, EGM, EGT, FG and TRI layouts.
- xEdit, [Fallout: New Vegas save definitions](https://github.com/TES5Edit/TES5Edit/blob/fd1e3602/Core/wbDefinitionsFNVSaves.pas) — changed actor, mobile object, process level, mover, animation sub-buffer, actor-value arrays and extra data.
- [Acceptance](acceptance.md) — state schema, oracle classes and tolerances. [Runtime](runtime.md) — frame order and process-list cadence. [World](world.md) — reference lifetime and reset. [Formats and DLC](formats-dlc.md) — KF, FaceGen and record inventory.
