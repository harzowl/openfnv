# Parity acceptance and oracle

## Scope

OpenFNV targets the base game and the official DLCs. Third-party mods and original save compatibility are out of scope until engine parity exists.

Acceptance judges OpenFNV against the original game. It does not judge OpenFNV against another reconstruction, and it never uses OpenFNV's own output as the expected value.

The local decompilation is an information aid for finding how something was done, not authority. It may be consulted for game-data facts such as form types and FormIDs. Its codebase cleanliness and structure can be inaccurate or assumed. Use it to get close, confirm against the retail oracle and public documentation, and never copy its code, decompiler-generated code identifiers, comments, structure, or assets. Treat every decompilation claim as a hypothesis until confirmed.

**Parity claim.** A parity claim is observational equivalence over a recorded scenario matrix. Let `R` be a retail run with plugin set `P`, settings `S`, environment `E`, and input trace `I`. Let `C` be an OpenFNV run with the same `P`, `S`, and `I`, and a recorded environment. For every scenario `s` and observable channel `c`, compare the projection `πc(R(s))` with `πc(C(s))` under the equivalence `τ` declared by `s`. OpenFNV is at parity for the matrix when every comparison passes and no known difference is unexpired.

"1:1" is not byte-identical execution. It means no scenario in the acceptance matrix distinguishes the two within the declared tolerances. Coverage is part of the claim: a small matrix proves parity for that matrix, not for unseen behaviour.

## Oracle

An oracle is the authority for an expected value. Every acceptance scenario names its oracle class and its observation channel. A scenario with no oracle is a demo, not an acceptance test. A `hypothesis` scenario is a probe; it becomes an acceptance scenario only when confirmed by `runtime` or `documented`.

The evidence hierarchy is strict:

1. **Retail runtime.** The recorded retail game is the primary authority for observable behaviour, values, ordering, and timing.
2. **Public documentation.** GECK, console, format, and platform documentation are authoritative where they own the fact. Public format rules plus independent readers are the authority for file bytes.
3. **Decompilation lead.** The local decompilation is an information aid for finding how something was done, not authority. It may be consulted for game-data facts such as form types and FormIDs, and it can suggest a behaviour or scenario to test, but it is never evidence or implementation guidance. Its codebase cleanliness and structure can be inaccurate or assumed. Use it to get close, then confirm against the retail oracle or public documentation. Never copy its code, decompiler-generated code identifiers, comments, structure, or assets.
4. **Secondary discovery.** A sibling reconstruction can suggest a scenario or a pitfall. It is never an authority.
5. **Hypothesis.** Anything not confirmed by 1 or 2 is a hypothesis. It stays out of the expected-value path until confirmed. A hypothesis that cannot be confirmed is dropped, not promoted.

| Class | Authority | Use |
| --- | --- | --- |
| `runtime` | Recorded retail game | Expected behaviour, values, ordering, timing |
| `documented` | GECK, console, and public format documentation; independent readers for bytes | Facts the documentation owns |
| `lead` | The decompilation | Suggesting a scenario or probe; never an expected value |
| `secondary` | Another implementation | Suggesting a scenario or pitfall; never an expected value |
| `hypothesis` | Unconfirmed claim | Work queue; never an expected value |

Rules:

- Expected values come from `runtime` or `documented`, never from `lead`, `secondary`, or `hypothesis`.
- A `lead` can propose an ordering or state to test. The scenario must encode the prediction and confirm it against `runtime` or `documented` before it becomes a check.
- A `lead` claim is not true because the decompiled source says so. Treat it as a hypothesis with a named probe.
- A single parser is not an oracle for data. Use public format rules plus an independent reader, a round-trip, or both.
- An oracle run is immutable. Re-capturing produces a new run with a new identifier.

### Oracle run record

Record these before the first observation:

- Retail build and executable hash; plugin names and content hashes; locale.
- Settings that change behaviour or presentation: difficulty, timescale, `fDefaultFOV`, resolution, vsync, audio device, INI overrides.
- Environment: OS, CPU/GPU class, driver, audio endpoint, display mode.
- Capture mode and tool version.
- Input trace hash, start state hash, seed policy.
- UTC start and end time.
- The result, comparator version, metrics, and evidence file hashes.

Use content hashes, not paths. No host path, user name, or retail data path belongs in a run record.

### Clean and instrumented oracle

Use two capture classes:

- **Clean.** Unmodified retail game. Observation comes from external capture, save files, screenshots, audio loopback, and console output. Clean evidence is required for a blocking check.
- **Instrumented.** A read-only probe inside the game, through a public script or extender interface. It is useful for finding values and ordering. It becomes evidence only when a paired clean run confirms the same outcome. Record the probe version and the A/B run.

The console is the default clean observation channel. It can run a command batch from a file with `bat` and write its output to a file with `scof` ([Fallout Wiki: Console Commands](<https://fallout.wiki/wiki/Console_Commands_(Fallout:_New_Vegas)>)). Use `ShowVars`, `ShowQuestVars`, and `ShowQuests` for script-visible state, and `GetPos`, `GetAngle`, `GetStage`, `GetStageDone`, `GetGlobalValue`, `GetItemCount`, `GetDisabled`, and `GetDead` for values. The console pauses the game and freezes the camera, so a batch is a setup and observation boundary, not a simulation step. A scenario that needs a running frame must close the console, let the frame pass, and reopen it at the next boundary.

Never use a gameplay mod, a changed setting, or a debug build as the oracle. If a probe changes timing, save state, or presentation, it is not an oracle.

### What the oracle is not

- Not an unrecorded memory of how the game felt.
- Not a screenshot with no state, pose, settings, or metric.
- Not a passing OpenFNV test.
- Not a sibling project's green test, even when it targets the same game.
- Not the decompilation, a sibling implementation, or an unconfirmed hypothesis, used as an expected value.

## Scenario layers

Layers separate concerns. A lower layer must pass before a higher layer's failure is actionable. A higher layer can still be run early to find gaps.

| Layer | Question | Typical observation | Default lane | Example |
| --- | --- | --- | --- | --- |
| `L0` Dataset | Did we read the same bytes and resolve the same forms? | Record inventory, asset hashes, load-order winner map | Exact | Load all masters; every FormID resolves; archive round-trip |
| `L1` Snapshot | Is the world in the same state after load or travel? | Canonical state at a cell/pose | Exact at rest | Spawn in Goodsprings; cell ref set, player pose, terrain heights |
| `L2` Rule | Does one rule produce the same result from a fixed state? | State delta and rule output | Exact or distribution | Damage formula, barter price, lock chance, leveled-list draw |
| `L3` Interaction | Does a short sequence produce the same effects and order? | State delta, event stream, script effects | Bounded state, exact order | Unlock with a key, pick up an item, hit an actor, trigger a quest |
| `L4` Presentation | Do the frame and the audio match at a fixed state? | Image metrics, cue schedule, envelopes | Image/audio tier | Fixed-camera screenshot; footstep and combat-music cues |
| `L5` Playthrough | Does a long path reach the same checkpoints? | Checkpoint states, events, images, audio | Bounded and statistical | Goodsprings intro; a faction ending; a DLC questline |

### Scenario shape

A scenario is a versioned manifest, not a shell script. It contains:

- A stable id, layer, oracle class, determinism lane, owner, and issue link.
- An engine-neutral start state and the actions that materialise it.
- Ordered steps with explicit boundaries.
- The observables to capture at each boundary.
- Comparison rules and tolerances by channel.
- Known-difference ids that are allowed for this scenario.
- A negative control that must fail.

Use semantic actions, not raw key presses: `activate <ref>`, `travel <cell>`, `wait_until <predicate>`, `console <command>`, `select_topic <topic>`. Raw input traces are a separate, always timing-sensitive subclass for reproducing a player report.

Do not use wall-clock sleeps. A step either runs at the next boundary or waits for a predicate. The predicate must use a discrete observable, not elapsed milliseconds.

```toml
id = "fnv/base/goodsprings/spawn-state"
layer = "L1"
oracle = "runtime"
determinism = "exact"
start = "goodsprings-new-game"

[[step]]
id = "arrive"
action = { console = "coc Goodsprings" }
until = { observable = "cell", equals = "Goodsprings" }

[[step]]
id = "observe-spawn"
observe = ["state", "frame"]
checks = [
  { channel = "state", tolerance = "at-rest" },
  { channel = "image", tolerance = "structural" },
]
```

A manifest names an engine-neutral state file, not a retail save. The state file names the cell, player stats, inventory, quest stages, globals, and enabled references. The oracle may materialise that state from a retail save; the save is evidence, not the contract. Both sides materialise the state through their own mechanisms, and the state comparator must pass before the action starts.

### Boundaries

Define one boundary vocabulary and use it on both sides:

- `setup`: materialise the start state. No comparison.
- `act`: apply one action.
- `settle`: wait until the predicate is true, capped by a timeout that is a failure, not a pass.
- `observe`: take a snapshot, event slice, frame, or audio excerpt at the next boundary.
- `teardown`: release the state.

The original engine runs scripts in its post-swap phase, after presentation. A snapshot taken at presentation time is one phase behind the script effects. Observe at a named phase, not "after a frame".

## Comparison types

### Data

Compare bytes and the decoded record graph, not just counts.

- Canonical dump: header, group tree, record headers, subrecords in file order, FormIDs in load-order form, flags, form version, and a hash of the raw record body.
- Canonical assets: archive listing, path, decoded size, and content hash; decode NIF and DDS into a normalised form before comparing.
- Load order: every plugin's master list, the global FormID map, and the winning definition for every overridden form.
- Round-trip: if OpenFNV writes a format, the output must be byte-identical for the inputs it claims to support. Where a writer is not required, a decoded re-encode is enough.

Public format facts belong in `docs/formats/` and are cited there. The acceptance oracle for data is an independent reader plus the file, not the retail game's in-memory structures.

### State

Use one canonical state document, `openfnv.parity.state/1`.

- Identity: scenario, checkpoint, boundary, logical time, cell, plugin-set hash.
- Player: position, rotation, scale, eye height, health, AP, rads, limb conditions, controls state.
- Actor values and perks for the player and named actors.
- Inventory keyed by FormID: count, condition, equipped slot, ownership.
- Quests keyed by FormID: running, completed, failed, highest stage, stage bitset, script variables.
- Globals keyed by FormID.
- References keyed by FormID: enabled, deleted, position, rotation, scale, lock, open state, health, destruction stage, parent cell.
- World: game time, timescale, weather, loaded cells, enabled state.

For a clean oracle, read script-visible state with `ShowVars`, `ShowQuestVars`, and `ShowQuests` and capture the console output with `scof`. A save file is a broader checkpoint; the console is the narrow, repeatable one.

Normalise before comparing:

- FormIDs: load-order form, uppercase hex.
- Strings: UTF-8, normalised newlines, trailing NUL removed. Editor IDs are case-insensitive only where the game is.
- Floats: decimal text at the declared precision; compare with the channel tolerance, never by printing default `Debug`.
- Sets and maps: sorted keys; unordered collections are compared as sets.
- Paths: canonical separators, lower-case for lookup, no leading separator.

State at rest is exact after normalisation. State after simulation is bounded. A missing key is a failure; an extra key is a failure unless the scenario declares an extension.

### Events

An acceptance event is an observable transition, not an internal callback. This keeps the oracle honest: if the retail game cannot expose an event externally, it is not a blocking acceptance event.

Use `openfnv.parity.event/1`:

- `seq`: order within the observation slice.
- `boundary`: the named phase.
- `kind`: a stable verb, such as `activate`, `add-item`, `equip`, `hit`, `death`, `stage-change`, `quest-complete`, `cell-change`, `enable`, `disable`, `sound-start`, `music-change`.
- `subject` and `object`: FormIDs or stable ids.
- `payload`: the fields the comparison owns.
- `evidence`: `state-delta`, `save`, `frame`, `audio`, or `script-state`.

Public GECK documentation owns the meaning of the script event names ([Begin](https://geckwiki.com/index.php/Begin)). The decompilation suggests orderings worth probing, but none of the following is evidence:

- Maybe enabled quest scripts run before cell references and the player (`TES::RunScripts` lead, unit `src/fallout_shared/tes.cpp`). Probe it with a quest script, a cell reference script, and a player script that each record an observable in the same boundary.
- Maybe a cell pass aborts before the remaining references when a reference script asks to invalidate the cell list (`TESObjectCELL::RunScripts` lead, unit `src/fallout_shared/tesobjectcell.cpp`). Probe it with two scripted references.
- Maybe a reference's inventory script runs before its object script, and `SayTo` is serviced after both (`TESObjectREFR::RunScript` lead, unit `src/fallout_shared/tesobjectrefr.cpp`). Probe both effects in one boundary.
- Maybe the frame order places scripts after presentation (`MainLoop::Main_OnIdle` and `TESMain_PostSwapProcess` lead, unit `src/fallout/misc/main.cpp`). Probe it by capturing a frame and the script-visible state in the same boundary and seeing which frame shows the effect.

Each bullet is a hypothesis. Confirm the observable order against the retail runtime; record the confirmed order in the scenario. If the runtime does not expose the order, the order is not a blocking acceptance fact.

Compare events by kind, subject, object, and payload, in order, with multiplicity. No wall-clock timestamps. If the engine emits two identical events in one boundary, the golden has two. If the oracle can only see the net state change, record one event and say so in the scenario; do not invent internal events.

### Scripts

Compare script-visible effects and script timing, not bytecode.

- Effects: quest stages, quest variables, globals, script locals, item counts, reference enable state, actor values, messages, and dialogue state.
- Order: the order confirmed by the runtime, plus the block order within a script.
- Timing: quest scripts run on a processing delay. The default is 5 seconds and the minimum is 0.1 seconds ([GameMode](https://geckwiki.com/index.php/GameMode)). Object and effect `GameMode` blocks run every frame. `GetSecondsPassed` returns real seconds since the calling script last called it, is affected by `SetGlobalTimeMultiplier`, and returns the same value for repeated calls in one frame ([GetSecondsPassed](https://geckwiki.com/index.php/GetSecondsPassed)).
- `OnDeath` runs after `fDyingTimer`, which is 2 seconds in vanilla ([OnDeath](https://geckwiki.com/index.php/OnDeath)).

The decompilation suggests execution details worth probing: `Script::Run` may apply a quest delay before running, `ScriptRunManager::Run` may serialise runs through a lock, and `ScriptRunner::EvaluateLine` is the likely place for `BEGIN`, `SET`, `IF`/`ELSE`, and function calls (`src/fallout_shared/tesscript.cpp`, `src/fallout_shared/tesscriptrunmanager.cpp`). Each is a `lead`. Build a scenario that distinguishes the predicted effect from the alternative, confirm it against the retail runtime, and do not use the decompiled source to settle a mismatch.

The public pages above already establish the quest processing delay, `GetSecondsPassed`, and `OnDeath` timing. Those are `documented`, not `lead`.

Never compare compiled bytecode to a decompiled listing as an acceptance test. A bytecode test is a unit test for the parser or VM, not parity.

### Images

Image acceptance is only meaningful when the state, camera, pose, field of view, time, weather, and presentation settings are fixed and recorded.

Protocol:

- Fixed render resolution and window mode.
- Fixed camera pose, either the player camera with `GetPos`/`GetAngle` recorded, or a recorded free camera.
- Hide the HUD and menus. Record that they are hidden.
- Disable or mask actors, particles, and weather effects that are not under test.
- Set game time and weather explicitly.
- Capture a lossless PNG or BMP. No JPEG.
- Record the FOV convention, not just the number. If 75 degrees is horizontal at 4:3, the same vertical angle is about 91.4 degrees horizontal at 16:9 under a Hor+ rule; comparing a 75 degree capture with a 91.4 degree render is a settings bug, not a render bug.
- Capture a control frame with a deliberate one-pixel shift or a different time. It must fail.

Compare at declared tiers:

| Tier | Use | Provisional metrics |
| --- | --- | --- |
| `pixel` | Same pipeline, deterministic frame, no known differences | Mean absolute error at most 1/255; maximum channel difference at most 2/255 |
| `perceptual` | Same scene, different renderer or tonemap | SSIM at least 0.98 global and 0.95 per unmasked region; colour error in a perceptual space |
| `structural` | Renderer parity incomplete; pose and silhouette are the claim | Silhouette IoU at least 0.98; depth or edge alignment within 2 px; object coverage listed |

Tier `structural` is a temporary acceptance tier. It is not full render parity. A release that claims render parity must pass `perceptual`, and a same-pipeline deterministic fixture should pass `pixel`.

The existing offscreen fixture ([fixture render](../design/fixture-render.md)) is a synthetic `pixel` test. It proves the harness and a deliberate look, not parity with the original. Until the renderer milestone, the slice baseline in [ADR 0007](../adr/0007-render-baseline.md) — AcesFitted tonemapping, flat sky, and `StandardMaterial` approximation — is a known difference. Record it in `known-differences.toml`; do not hide the whole frame behind a mask.

Masks are part of the scenario, declared before the run. A mask must name the region and the reason. Masks expire with the known difference they cover. Do not add a mask after seeing a diff.

### Audio

Audio acceptance compares the cue schedule and the envelope. Sample-accurate comparison is not a reasonable target across devices, mixers, resamplers, and codecs.

- Cue schedule: sound and music identity, start boundary, duration, loop points, 2D/3D, position, volume, and priority.
- Envelope: short-time loudness or RMS, onset, release, and spectral centroid.
- Capture: fixed output device, fixed volume, fixed sample rate, loopback or a virtual sink. Record the device and rate.
- Compare cue identity, order, and multiplicity exactly. Compare onset, duration, gain, and envelope with bounded tolerances. Provisional bounds: onset within 20 ms, duration within 2 percent, gain within 0.5 dB, envelope correlation at least 0.98 over 100 ms windows, spectral centroid within 5 percent. Compare loudness distributions for repeated cues.
- Do not commit retail audio. Store cue tables and envelopes as text; keep raw excerpts in the private evidence store only.

### Playthroughs

A playthrough is a directed acyclic graph of checkpoints, not one long key-press recording.

- Each node has a start state, a high-level action or action sequence, a checkpoint predicate, and a set of observations.
- Branches share prefixes. A faction path, an ending, or a DLC path is a branch, not a separate full run.
- The oracle starts from a retail save. OpenFNV starts from the equivalent engine-neutral state, materialised by its own commands. The start state must pass the state comparator before the action. Save compatibility is not assumed and is not required for this.
- A checkpoint predicate uses discrete state: stage, item count, cell, enabled reference, quest completion. Do not use elapsed time as the only predicate.
- A playthrough that cannot express its start state in engine-neutral terms is not yet a parity scenario. It is a manual observation until the state can be transplanted.

## Determinism and timing

Every check declares one lane. The harness refuses to run a check without one.

| Lane | Allowed variation | Comparison |
| --- | --- | --- |
| `exact` | None after normalisation | Equality; any difference fails |
| `bounded` | Frame delta, physics step, device latency within a declared band | Tolerance at matched boundaries; direction and magnitude recorded |
| `statistical` | RNG draws, scheduling, AI choices, frame-rate-dependent counts | Distribution test with a pre-registered sample size and alpha |

### Candidate constraints to confirm

The following are leads from the decompilation, not established facts. Each one proposes a probe. Confirm it against the retail runtime or public documentation before it constrains a check.

- **Frame delta.** The decompilation suggests a tick-derived, variable frame delta, and that physics may receive that delta (`src/bscore/bstimer.cpp`, `GameTimerRecord::Update`; `MainLoop::Main_OnIdle` lead). Probe: hold input and sample position over a fixed number of frames. If the delta is variable, frame-exact replay is not available.
- **Time multiplier.** Public documentation owns the semantics: `SetGlobalTimeMultiplier` scales time and affects `GetSecondsPassed`; `sgtm 0` breaks the game; the multiplier resets on save load, dialogue, and VATS ([SetGlobalTimeMultiplier](https://geckwiki.com/index.php/SetGlobalTimeMultiplier)). This is `documented`, not a lead.
- **RNG.** The decompilation suggests a Mersenne Twister, an unseeded generator that seeds from `GetTickCount` on its first draw, and several subsystems with their own generator (`MersenneTwister::GetRandomUInt`, `MersenneTwister::BSRandom_Seed`, and `bsrandom_singleton` leads, unit `src/bscore/bsrandom.cpp`). Probe: repeat a draw sequence across launches and record the spread. If the seed is not controllable, RNG outcomes are statistical.
- **Quest delay.** Public documentation owns the cadence: quest scripts run on a processing delay (default 5 seconds, minimum 0.1 seconds), and object and effect `GameMode` blocks run each frame ([GameMode](https://geckwiki.com/index.php/GameMode)). `GetSecondsPassed` is per script and real-time based ([GetSecondsPassed](https://geckwiki.com/index.php/GetSecondsPassed)). These are `documented`.
- **Menu and pause.** The decompilation suggests AI, combat, and process updates are skipped while a menu, console, or pause is active (`Main_OnIdle_UpdateProcessLists` lead, unit `src/fallout/misc/main.cpp`). Probe: record actor state across a console pause.
- **Script phase.** The decompilation suggests scripts run after presentation in the post-swap phase (`MainLoop::Main_OnIdle` and `TESMain_PostSwapProcess` lead, unit `src/fallout/misc/main.cpp`). Probe: capture a frame and the script-visible state in the same boundary and see which frame shows the effect.

Consequences:

- Do not encode an unconfirmed lead as an expected value. Encode it as a hypothesis scenario with an observable prediction.
- Do not promise frame-exact replay of the original until the frame-delta lead is confirmed. Even then, use matched logical boundaries for anything that consumes simulated time.
- Treat RNG-dependent outcomes as `statistical` unless a runtime probe proves the generator state is fixed and no unseeded draw occurs.
- Record the frame delta, game time, and script-delay state at each boundary as observations, not as assumed facts. A mismatch in those explains more than a pixel diff.

### Controls

For a deterministic run, record and, where possible, fix:

- Seed or generator state; if impossible, state the limitation.
- Frame pacing, vsync, and maximum frame delta.
- Timescale and global time multiplier.
- Menu, console, and pause state.
- AI, combat, detection, and weather toggles.
- Player controls and input source.
- Resolution, FOV convention, HUD state, and audio device.

If a control cannot be fixed, the check cannot be `exact`.

## Tolerances

Canonicalise first. Tolerance never excuses a different key, a missing record, a wrong FormID, or a different event order.

| Channel | `exact` | `bounded` | `statistical` |
| --- | --- | --- | --- |
| Identity, enums, counts, flags | Equality | Not applicable | Not applicable |
| Strings | Equality after normalisation | Not applicable | Not applicable |
| Position, at rest | 0.01 game units | 0.5 game units at a matched boundary | Distribution of endpoints |
| Rotation, at rest | 0.0001 rad | 0.01 rad at a matched boundary | Distribution of headings |
| Actor values | Integer values exact | 0.01 absolute or 0.1 percent relative | Distribution of outcomes |
| Game time | Whole days exact; clock to the declared precision | 0.001 game days, about 1.4 minutes | Not applicable |
| Event order and multiplicity | Equality | Order exact; payload bounded | Counts per boundary |
| RNG outcome | Only with a proven fixed generator | Not applicable | Chi-square or total variation |
| Image | Hash equality for synthetic fixtures | `pixel` or `perceptual` tier | Frame-to-frame distribution |
| Audio | Cue identity and order | Onset, duration, gain, envelope | Loudness and spectral distribution |

Starter values are provisional. Calibrate them before a release:

1. Run the oracle at least 10 times for each `bounded` or `statistical` scenario.
2. Measure oracle-to-oracle variation for every metric.
3. Set the tolerance to the larger of the declared floor and the observed 99th percentile, with a written reason.
4. If oracle-to-oracle variation exceeds the proposed tolerance, the scenario is unstable. Redesign it or move it to `statistical`.
5. Record the calibration run ids and the resulting tolerance in the scenario.

For statistical checks, pre-register the sample size and alpha. Starter values: alpha 0.01, at least 1000 draws per case, expected counts of at least 5 per outcome, and total variation at most 0.05. Pool rare outcomes, and report the effect size, not only the p-value. A p-value alone is not acceptance.

Known differences are explicit, owned, and expiring. A known difference has an issue id, an owner, the exact observable and region it covers, and a review date. An unowned or expired known difference fails the release gate. A known difference is not a mask on a whole channel.

## Regression and gates

A baseline is the last reviewed result per scenario: pass/fail, metrics, tolerance version, and known-difference ids. The baseline is not a screenshot and not a generated candidate output.

A regression is any of:

- A scenario that passed in the baseline and now fails.
- A metric worse than the baseline beyond the calibrated noise band.
- A new known difference, or an expired one.
- A coverage drop in the layer matrix.
- A scenario that becomes unstable across identical runs.

Gates:

- **Merge.** No regressions, no new known differences, all blocking scenarios pass. Exact failures always block. Bounded failures block when outside tolerance. Statistical failures block at the pre-registered alpha after the pre-registered sample size.
- **Release.** Merge gate plus the release coverage matrix, all known differences closed or accepted with an expiry beyond the release, and a reproducible evidence set archived.
- **Tolerance change.** Tightening is normal. Loosening needs an issue, evidence, an owner, and a new calibration. A tolerance is never widened to make a red run green.
- **Baseline move.** A human moves the baseline, after reviewing the diff and the evidence. The implementing agent never moves it. Two approvals for a baseline or tolerance change.

Flake policy:

- A check that changes result across identical runs is `unstable`, not `pass`.
- Do not retry until green. Reruns are for classification only.
- An unstable check is fixed or moved to `statistical` with a distribution check. It is not silently retried.

Coverage is measured by behaviour, not by scenario count:

- `L0`: every shipped plugin and archive in scope; every record type encountered; zero unexplained parse errors.
- `L1`: every cell in the release scope; every reference type; every terrain and asset class.
- `L2`: every base-game rule and formula in scope; every actor value and damage type.
- `L3`: every activation type, lock, container, door, trigger, and script block type.
- `L4`: every material, weather, time-of-day bucket, and sound category.
- `L5`: every quest, stage, ending, and DLC path in scope.

A release states its coverage percentage per layer and lists the uncovered items. "Not covered" is not the same as "passes".

## Evidence

Evidence is stored, hashed, and reproducible. A result without evidence is an opinion.

Layout:

```text
parity/
  scenarios/
  schemas/
    state.schema.json
    event.schema.json
    manifest.schema.json
  tolerances.toml
  known-differences.toml
  fixtures/            synthetic only, safe to commit
  evidence/            gitignored; retail-derived, private
```

One run:

```text
evidence/<scenario-id>/<oracle|candidate>/<run-id>/
  manifest.json
  inputs.jsonl
  state/0001.json
  events.jsonl
  frames/0001.png
  frames/index.json
  audio/envelopes.json
  audio/0001.wav        private store only
  diff/0001.png
  metrics.json
  hashes.sha256
```

`manifest.json`:

```json
{
  "schema": "openfnv.parity.manifest/1",
  "scenario": "fnv/base/goodsprings/spawn-state",
  "scenario_hash": "sha256:...",
  "side": "oracle",
  "oracle_class": "runtime",
  "build": { "name": "FalloutNV", "version": "1.4.0.525", "sha256": "..." },
  "plugins": [{ "name": "FalloutNV.esm", "sha256": "..." }],
  "settings_hash": "sha256:...",
  "environment": { "os": "...", "gpu": "...", "driver": "...", "audio": "..." },
  "capture": { "tool": "...", "version": "...", "mode": "clean" },
  "inputs_hash": "sha256:...",
  "started_utc": "...",
  "finished_utc": "...",
  "result": "pass",
  "metrics": {},
  "files": [{ "path": "state/0001.json", "sha256": "..." }]
}
```

Rules:

- Paths inside a manifest are relative to the run directory. No host path, user name, or retail data path.
- Hash every file with SHA-256 ([FIPS 180-4](https://csrc.nist.gov/pubs/fips/180-4/upd1/final)).
- Commit scenarios, schemas, tolerances, and synthetic fixtures. Do not commit retail-derived records, frames, audio, saves, or decoded assets.
- A public result may include metrics, hashes, and a redacted diff. The full state, frame, and audio evidence stays in the private store.
- Keep raw audio only as long as needed to extract the envelope, unless a licence or reviewer requires the excerpt. Delete it on a recorded schedule.
- Archive the evidence set for every release candidate. Keep the latest run per scenario and all release runs. Deleting evidence is a two-person action.
- One command re-captures a scenario from the recorded start state. One command re-runs the comparison against the stored golden. Both write a new manifest.

The oracle host is a licensed machine with the game and the data. CI does not need the retail data: it runs the synthetic and format lanes. The retail lane runs on the oracle host or a scheduled job and uploads the private evidence with a content hash. A pull request cannot read the private holdouts.

## Keeping acceptance honest

The failure mode is not a wrong number. It is a green suite that does not measure the claim.

Rules:

1. **No oracle, no test.** Every check names its oracle class and observation channel.
2. **No self-oracle.** Candidate output never becomes a golden. Golden regeneration is an oracle action.
3. **No screenshot-only claim.** An image pass needs metrics, a diff, the pose and settings, and a failing control.
4. **No silent skip.** A missing asset, record, field, or function is a failure or a known difference with an issue. A log line is not acceptance.
5. **No retry-to-pass.** A flaky check is unstable. Fix it or move it to a statistical lane.
6. **No post-hoc tolerance.** Scenarios, masks, tolerances, and known differences are committed before the run. Changing them after seeing a diff is a reviewed event.
7. **No candidate-shaped fixtures.** Do not special-case a plugin, FormID, cell, or actor in the comparator. Fixes generalise.
8. **No unowned known difference.** Every exception has an owner, an issue, and an expiry.
9. **No prose-only review.** A reviewer approves the scenario, the evidence, and the tolerance, not a feeling.
10. **Coverage is visible.** Publish pass rate, open known differences, unstable checks, and uncovered behaviour together. A pass rate without coverage is misleading.

Negative controls:

- Every comparator has a synthetic candidate that must fail: one changed field for state, one extra or reordered event, one shifted pixel, one muted or delayed cue.
- Every image scene has a control frame that must fail.
- Every parser has mutation tests. Mutation score is a health metric, not a parity metric.
- Periodically inject a deliberate defect into a fixture and confirm the suite catches it.

Holdouts:

- Keep a private scenario set that the implementer cannot read. Report its aggregate score and failure ids, not its details.
- A holdout is not a security boundary. It is an anti-overfit measure.
- Do not let a visible scenario mirror a holdout. If a holdout fails, the fix goes into the general behaviour, not into a special case.

Review checklist:

- What is the oracle, and which class is it?
- What exactly is observed, and at which boundary?
- What would fail, and is there a control that proves the comparator can fail?
- Which lane is it, and why?
- What is the tolerance, who owns it, and when was it calibrated?
- Which known difference covers any accepted gap, and when does it expire?
- Does the evidence prove this on a clean run?

## Secondary observations

A sibling reconstruction's parity lab suggests a useful shape: oracle and candidate are separate, layers are ordered, goldens are generated from the original, and holdouts are kept away from implementers. It is a secondary discovery source, never an authority for OpenFNV. Its layer numbers, tolerances, holdout scheme, workarounds, and green tests are not evidence.

Useful pitfalls seen there, as secondary observations only. Treat every one as a hypothesis to confirm against the retail oracle or public documentation:

- A field-of-view convention mismatch can make a correct render look wrong. Record the convention, not just the number.
- An external editor can normalise a FormID or materialise a missing subrecord. Two independent data readers are better than one.
- A screen capture can be black, covered, or from the wrong window. Record foreground state and mean brightness, and reject the frame before comparing it.
- In-process script probes have compiler and timing quirks. Keep them out of the clean oracle unless an A/B run proves they do not perturb the result.

## Open decisions

1. Which retail build, locale, and DLC set is the canonical oracle?
2. Is a read-only in-process probe allowed? If yes, what A/B proof makes an instrumented run evidence?
3. How much state transplant is required for `L5`? Can every checkpoint state be expressed engine-neutrally, or only new-game plus console operations?
4. Which renderer features must match for release, and is the current tonemap a temporary known difference or a permanent one?
5. Is audio acceptance cue-and-envelope only, or sample-level for a subset? Which output device and mix are canonical?
6. Where does the private evidence store live, who can read it, and how long are raw frames and audio retained?
7. What are the release coverage thresholds per layer and per DLC?
8. Is RNG parity statistical only, or will the project add a seed-injection path? No public seed command is documented; confirm that before relying on it.
9. Who owns tolerance calibration and baseline moves, and what is the review cadence?
10. Which scenarios run in CI, which run on the oracle host, and what is the maximum runtime for a blocking scenario?

## Sources

### Decompilation leads

Paths are relative to the decompilation root. These are leads for scenario design only. They do not establish ordering, state, or timing. Confirm any claim with the retail runtime or public documentation, or record it as a hypothesis. Never copy decompiled code, decompiler-generated code identifiers, comments, structure, or assets.

- `src/fallout/misc/main.cpp`: `MainLoop::Main_OnIdle`, `TESMain_PostSwapProcess`, `Main_OnIdle_UpdateProcessLists`.
- `src/fallout_shared/tes.cpp`: `TES::RunScripts` (enabled quests, cell or grid, player).
- `src/fallout_shared/tesobjectcell.cpp`: `TESObjectCELL::RunScripts` (reference pass and early abort).
- `src/fallout_shared/tesobjectrefr.cpp`: `TESObjectREFR::RunScript` (inventory script, object script, `SayTo`).
- `src/fallout_shared/tesquest.cpp`: `TESQuest::SetStageDone`, `TESQuest::UpdateStageMask`, `TESQuest::HasStage`.
- `src/fallout_shared/tesscript.cpp`: `Script::Run` (quest processing delay).
- `src/fallout_shared/tesscriptrunmanager.cpp`: `ScriptRunManager::Run`, `ScriptRunner::EvaluateLine`.
- `src/bscore/bsrandom.cpp`: `MersenneTwister::GetRandomUInt`, `MersenneTwister::BSRandom_Seed`, `bsrandom_singleton`.
- `src/bscore/bstimer.cpp`: `GameTimerRecord::Update`, `GameTimerRecord::SetGlobalTimeMultiplier`.

### Public documentation

- [GECK: Begin](https://geckwiki.com/index.php/Begin) — block types and event names.
- [GECK: GameMode](https://geckwiki.com/index.php/GameMode) — frame and quest-script cadence.
- [GECK: OnDeath](https://geckwiki.com/index.php/OnDeath) — `fDyingTimer` delay.
- [GECK: GetSecondsPassed](https://geckwiki.com/index.php/GetSecondsPassed) — real-time semantics and `SetGlobalTimeMultiplier`.
- [GECK: SetGlobalTimeMultiplier](https://geckwiki.com/index.php/SetGlobalTimeMultiplier) — multiplier semantics and reset points.
- [GECK: GetStage](https://geckwiki.com/index.php/GetStage), [GetStageDone](https://geckwiki.com/index.php/GetStageDone), [GetQuestCompleted](https://geckwiki.com/index.php/GetQuestCompleted) — quest state.
- [GECK: GetPos](https://geckwiki.com/index.php/GetPos) and [Units](https://geckwiki.com/index.php/Units) — position and game units.
- [GECK: GetCurrentTime](https://geckwiki.com/index.php/GetCurrentTime) and [Special Variables](https://geckwiki.com/index.php/Special_Variables) — game time.
- [Fallout Wiki: Console Commands (Fallout: New Vegas)](<https://fallout.wiki/wiki/Console_Commands_(Fallout:_New_Vegas)>) — `bat`, `scof`, `ShowVars`, `ShowQuestVars`, `ShowQuests`, and the console actions used by scenarios.
- [FOPDoc: Fallout: New Vegas records](https://tes5edit.github.io/fopdoc/FalloutNV/Records.html) — plugin record layout.
- [xEdit FNV save definitions](https://github.com/TES5Edit/TES5Edit/blob/fd1e3602/Core/wbDefinitionsFNVSaves.pas) — save checkpoint structure.

### Standards

- [FIPS 180-4, Secure Hash Standard](https://csrc.nist.gov/pubs/fips/180-4/upd1/final) — SHA-256.
- [Wang et al., Image Quality Assessment: From Error Visibility to Structural Similarity](https://doi.org/10.1109/TIP.2003.819861) — SSIM.
- [ITU-R BS.1770](https://www.itu.int/rec/R-REC-BS.1770) — loudness measurement.
- [JSON Lines](https://jsonlines.org/) — event and input streams.
