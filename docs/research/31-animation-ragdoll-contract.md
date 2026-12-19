# Animation and ragdoll contract

This research answers [#31](https://github.com/harzowl/openfnv/issues/31): what the
animation subsystem must make observable, how the oracle samples it, and where the
boundary with the ragdoll physics solver lies. Reference readings come from the pinned
`momusdigital/fnv_decomp` checkout at the commit in `parity/pin.toml`; they remain
hypotheses until the retail capture confirms them. The findings are written in our own
words and contain no decompiler identifiers or code.

## 1. Inventory

The ticket groups 406 reference functions: 383 game-owned and 23 Gamebryo helpers. The
largest game-owned families in the manifest are:

| Family                    | Functions | Responsibility                                                                                           |
| ------------------------- | --------: | -------------------------------------------------------------------------------------------------------- |
| Character animation state |       154 | Sequence assignment, group selection, blending, special idles, save/load, root movement and update order |
| Biped model and slots     |        75 | Race/sex body model selection, biped slots, first-person model lookup, FaceGen and add-on attachment     |
| Animation groups          |        35 | Group identifiers, action validity, text-key parsing, priority arrays, speed and action-time helpers     |
| Ragdoll record data       |        33 | Ragdoll record load/copy/reset, feedback/I-K profiles, save/load and collision flags                     |
| Sequence wrappers         |        20 | Per-sequence priorities, sound playback from text keys, save/load and validation                         |
| Ragdoll bone data         |        17 | Bone-indexed transforms, writing a reference's current physics pose back into animation nodes            |
| Animation component       |        10 | Per-actor `.kf` list loading, copying, comparison and lookup                                             |
| Lip animation             |         4 | Lip data load, decompression and application to face animation data                                      |

Surrounding modules own actor idle selection and playback, lip-task background loading,
and the reanimate effect; they are inputs to this contract, not part of the 406 count.
The Gamebryo helpers cover animation-note loading/linking/saving and a note-listener
sequence entry point. The face morph format and morph data evaluation belong to #29;
this contract treats the resulting 33-channel face weights as an ordered animation input.

## 2. Observable model

The authoritative animation output is a pose on each simulation tick, not a final frame
or a rendered image:

- an actor reference and its active skeleton (third-person body or first-person
  viewmodel);
- the sequence or layer set that won selection, with its current phase and playback
  speed;
- local transforms for every skeleton bone in a stable skeleton order, plus the
  accumulated root transform when the active group carries root motion;
- face and lip morph weights in channel order;
- the ordered list of text-key events dispatched during the tick;
- when a ragdoll owns the body, the same skeleton slots driven by the physics pose.

A renderer consumes the resolved pose (world matrices or a skinning palette plus morph
weights). It does not choose sequences, advance time, blend clips or decide when events
fire. The game/session clock advances animation with the scaled simulation delta used by
the rest of the game; the renderer only samples the current tick's pose.

### 2.1 Sequence and group selection

- Each actor's loaded animation set is a list of clips plus a skeleton binding. Groups
  identify movement, weapon stance, action, idle and special-idle roles; weapon and
  movement prefixes on a clip select the matching role.
- `PlayGroup`/`PlayIdle`-style requests, AI/package intents, movement state and dialogue
  state submit group requests. The runtime resolves a request to a clip, starts or
  restarts it with the requested flags and speed, and rejects invalid group/action
  combinations the way the group table defines.
- A single-body sequence can drive the whole body, while layered sections can drive a
  subset of bones. Selection is deterministic for equal inputs; tie-breaking and
  priority tables are confirmed against the oracle before they are treated as settled.
- Events and sound notes on a clip are parsed once when the clip is loaded. Recognised
  notes cover parent-group references, morph codes, blend-in/blend/out durations,
  decals, sound/enum triggers with optional volume and pitch, and action markers.
  Unknown notes warn and do not fire; events with the same timestamp follow file order
  and emit once per pass. Looping groups emit events on every loop unless the note is
  outside the loop interval.

### 2.2 Blend order

Blending is per bone, not per whole actor. Each sequence supplies a per-bone priority
and blend duration derived from its group and text keys. The contract requires the
resolved pose to match the retail order:

1. start the base body/locomotion pose for the tick;
2. apply full-body overrides and upper-body layers in priority order;
3. advance each active sequence's phase on the tick clock and apply root accumulation
   for the group that owns movement;
4. resolve competing sequences for each bone by priority, sequence state and blend
   weight, with blend-in/out ramps clipped to the sequence's duration;
5. emit events whose key time was crossed in time order;
6. apply face/lip weights and write the final pose.

The exact priority numbers and equal-priority arbitration are hypotheses to verify with
the capture. Tests must not expose a second selection order in the renderer.

### 2.3 Events and timing

- A key event fires when the sequence's phase crosses the key time in the forward
  direction. Seeking or restarting emits only events the engine emits; the oracle
  decides whether a same-tick boundary is included.
- Sound notes trigger the audio event interface with the clip's sound form or enum,
  volume and pitch at the key time. Event dispatch is ordered; it does not complete the
  clip and does not become a synchronous audio callback.
- A missing sound, decal or morph target warns and skips that note without aborting the
  sequence. A missing required sequence warns and leaves the previous valid pose or
  bind pose according to the oracle capture.

### 2.4 First-person skeleton

The biped model owns both body and first-person presentation:

- Race and sex choose the body/head model and biped slot attachments. Ordinary actors
  use the world body skeleton; the player's first-person view uses the model names
  selected for first-person slots and its own arm/weapon node tree.
- First-person slots are not a view offset of the third-person skeleton. Their bone
  transforms, attached weapon nodes and idles are sampled as their own skeleton with
  the same pose/event rules.
- The game selects first-person visibility for the local player and third-person
  visibility for other actors. The renderer applies that selection; it does not swap
  skeletons on its own.
- The player's dialogue camera uses the world body pose when another camera sees the
  player; the viewmodel skeleton is hidden then. The oracle captures both states.

### 2.5 Face and lip animation input

`.lip` data contributes phoneme/expression weights over time to the face animation
channels. Its clock follows the voice line; the face system receives weights and blends
them into the same face channels as idle face animation. Channel meaning and `.tri`
mapping are #29's boundary; #31 fixes that weights are sampled per tick with the face
pose and that voice completion events stay asynchronous from pose sampling.

## 3. Ragdoll boundary

The Havok replacement is owned by the physics contract (#9/#12). The split is:

- **Animation owns:** skeleton identity and bone order, clip selection and phase at the
  moment control transfers, pose snapshot before entering ragdoll, and applying the
  returned bone poses to skeleton slots for rendering/save after control returns.
- **Physics owns:** rigid-body setup, constraints, collision response, gravity, joint
  limits, contact points, feedback, sleep and simulation stepping for ragdoll bodies.
- **Handoff:** entering ragdoll snapshots current bone world transforms into the
  physics bodies; while ragdoll is active animation playback is suspended for those
  bones and events do not fire from the suspended clips. Leaving ragdoll (if supported
  by the retail path) copies the physics pose back, resets physics collision flags and
  resumes animation from the chosen state. The oracle captures which transitions reset
  the current clip and whether held items detach.
- **Bone mapping:** the ragdoll record's part/filter identifies a bone node; the
  mapping is by collision part identity, not child index. The contract exposes one
  ordered skeleton pose regardless of whether animation or physics filled it.

Ragdoll transform error is a physics-solver tolerance, not an animation tolerance.
Animation-fidelity tests cover the pose immediately before entry, the mapping of
physics output into the same skeleton after entry, and the resumed pose after exit.

## 4. Oracle sampling and comparison

### 4.1 Capture scenarios

Each scenario loads a save at a known state and records a frame trace with a monotonic
tick counter, game clock, frame delta and animation samples for each visible actor:

1. Doc Mitchell idle and dialogue gestures in his house, including the transition
   between idle and talking and a complete opening line with its `.lip` file.
2. Player first-person idle and a camera change to third person, checking viewmodel and
   world skeleton visibility.
3. Scripted `PlayGroup`/`PlayIdle` request, including rejection of an invalid group.
4. Locomotion turn/start/stop and an animation with root motion, checking accumulated
   root position and facing.
5. A clip with sound/decal/morph notes and a loop, checking event order and repeat.
6. Optional ragdoll entry/exit when a retail-safe scenario exists; the physics trace
   owns body simulation, while animation samples mark the pre/post poses.

A capture records per tick: actor reference/base, skeleton name, active sequence(s) and
group IDs, playback speed, phase, loop count, bone local matrices in stable bone order,
accumulated root transform, face/lip weights, and event records (key, kind, payload,
time). Raw captures stay outside the repository; a small synthetic fixture and the
capture reducer are committed.

### 4.2 Tolerances

Because the original uses a variable delta and ours may land on a different frame
boundary, the reducer aligns samples by game time and compares at corresponding keys
and event times rather than at arbitrary frame indices:

- duration and event time: same event order and kind; time within one 1/60 s tick;
- sequence phase: within one tick while playing; sequence identity and loop count exact;
- local bone translation: at most 0.1 game units of error;
- local bone rotation: at most 0.1 degrees angular error (quaternion sign normalised);
- accumulated root translation: at most 0.1 game units, rotation 0.1 degrees;
- face/lip weights: at most 0.02 absolute error per channel (0.01 for channels whose
  full range is below 0.2);
- active skeleton bone set and bone order: exact; missing extra bones are failures;
- events: identity, payload and order exact; timestamp within one tick.

Float format differences from the reference's single-precision operations are expected
inside these bounds. A tolerance may be tightened by evidence, never widened silently.
A change that alters clip choice, event order, loop count, bone mapping, root-motion
sign/scale or skeleton visibility is a parity failure, not a tolerance question.

### 4.3 Non-goals

- GPU skinning output is not sampled; the contract stops at the CPU pose palette and
  morph weights before upload.
- A final-frame-only comparison is insufficient: two systems can end at the same pose
  with wrong timing, blending or events.
- Havok ragdoll internal constraint order and contact manifolds are outside this
  ticket; #9/#12 define their scenario and tolerance.
- FaceGen morph generation and `.tri` authoring belong to #29; the channel values are
  inputs here.

## 5. Implementation seams

- `openfnv-formats-kf` (planned in `docs/design/crate-graph.md`): sequence, key,
  text-key and curve data from NIF/KF; emits clip metadata and event notes without
  engine state.
- Actor animation runtime in `openfnv-game`/`openfnv-actors`: clip selection, layered
  blending, phase/event advancement, first-person vs world skeleton ownership, save
  state.
- Biped/skeleton assembly in `openfnv-models` or a dedicated actor renderer seam:
  biped slot resolution, skinning bind pose, bone order and morph targets.
- `openfnv-render` consumes only final skeleton poses and morph weights.
- `openfnv-physics` owns ragdoll bodies and returns bone transforms through the same
  pose application seam.
- `openfnv-voice`/dialogue feeds lip weights and voice timing without blocking pose
  ticks.

## 6. Open questions for the oracle

1. Exact per-bone priority table for movement, action and weapon groups, and
   tie-breaking between equal-priority sequences.
2. Whether a key exactly on a tick boundary fires on that tick or the next, and how
   seeking/restarting handles events already crossed.
3. Which first-person slot model names and skeleton paths are selected per race/sex,
   and when the viewmodel is hidden during dialogue camera transitions.
4. How missing clip files, corrupt key data and unknown notes affect the current pose
   and whether the engine falls back to bind pose or retains the previous clip.
5. The precise ragdoll handoff: which animation state is reset on entry/exit, whether
   held items detach, and how saved ragdoll transforms restore skeleton nodes.
6. Whether `.lip` channel weights are mixed with idle face channels before or after
   expression weights; the sampled result is testable even if the internal order is not.
