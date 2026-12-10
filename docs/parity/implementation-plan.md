# Full-parity implementation plan

Implementation plan for issue #188. The planning phases #190-#194 produced the contracts this page sequences. Phase approvals are recorded on the map; this page does not assume an approval that is not there.

This page is subordinate to the owning parity pages and ADRs. Where this page and an owning page disagree, the owning page wins for the rule and this page is corrected. Where a decision is still open, this page records the gate; it does not settle it by assertion.

OpenFNV is a clean-room implementation. The original game and public documentation are the authority. The local decompilation is a hint that can shorten the search for a behaviour; it is never implementation guidance, evidence, a source of code or identifiers, or a design to copy. Every implementation phase must keep that boundary.

## 1. Goal, scope and non-goals

### Goal

A complete single-player reimplementation of Fallout: New Vegas in Rust and Bevy on 64-bit Linux and Windows, observationally equivalent to the original over the acceptance matrix. The base game and every official add-on and pre-order pack are in scope. Every shipped PC language is in scope. Settings are OpenFNV TOML. Saves use the OpenFNV `.ofsave` format.

"1:1" means observational equivalence within the declared tolerances, not byte-identical execution. The definition is owned by [Acceptance](acceptance.md#scope). Coverage is part of the claim.

### In scope

- The base game and all official add-ons: Dead Money, Honest Hearts, Old World Blues, Lonesome Road, Gun Runners' Arsenal, and the four pre-order packs that make up Courier's Stash.
- All official PC languages: English, French, German, Italian, Spanish, Czech, Polish and Russian. Japanese console data is out of scope unless the user explicitly extends it.
- Every shipped record signature, asset family, menu, sound, voice set and font that those plugins and languages use.
- OpenFNV TOML settings that carry every observable original option, with documented defaults and precedence.
- The OpenFNV save format, state model, slots, migration and equivalence tests.
- Linux x86_64 with Vulkan 1.3 and Windows 10 22H2 or later with DX12, as settled by [ADR 0011](../adr/0011-platform-contract.md).
- Keyboard, mouse and the required Xbox controller path.

### Non-goals

- Third-party mods, mod managers, a new plugin ABI, NVSE or native script-extender DLLs.
- GECK and content-creation tools.
- Multiplayer or co-op.
- Consoles, macOS, 32-bit builds, mobile and web.
- Reading, writing, converting or hashing original `.fos` saves.
- Storefront integration, cloud saves, telemetry and external achievement APIs.
- Reproducing the original launcher, installer or editor.
- Improving original behaviour by default. A fixed bug is a known difference with an owner and an expiry, or it is not done.

### Clean-room and provenance rules

- Every behavioural claim carries one of the provenance tags in [the parity README](README.md#provenance-tags).
- A decompilation lead becomes a scenario prediction, then an oracle or documented fact. It never becomes an expected value directly.
- No original assets, copied code, copied identifiers, decompiler names, absolute reference paths or retail data paths enter the repository, a log, a manifest or a commit.
- A public format fact belongs in [docs/formats](../formats/); an accepted architecture choice belongs in [docs/adr](../adr/); a behaviour belongs in its parity page. This page links instead of copying.
- A phase that cannot prove a fact leaves it open. A missing fact is a gap, not a licence to guess.

### Phase governance

1. Implementation runs as phases 5 through 17. Each phase has one gate.
2. A phase starts only after the user approves the previous phase.
3. At the end of a phase the implementer presents the runnable binary or game test, the user checklist, the acceptance results and the open decisions. The user tests it.
4. If anything fails, the implementer fixes it, re-runs the checks and presents the phase again. The next phase does not start.
5. No phase may widen a tolerance, move a baseline or delete a known difference to pass its gate. Those are separate reviewed actions under [Acceptance](acceptance.md#regression-and-gates).
6. A phase that depends on an unresolved blocking gate may build the parts that do not depend on it, but it cannot claim the gate.

Each gate package contains the build or binary identity, the user checklist, the acceptance report with metrics, the evidence manifest, the decision register delta and the known-difference delta. A prose summary alone is not a gate package.

At the start of each phase, the phase owner breaks its deliverables into ordered tickets with the same shape as the Phase 5 tickets: scope, dependencies, exit test. The phase specification is the contract; the ticket list is the work breakdown.

## 2. Dependency graph and phase sequence

### Planning inputs

| Planning phase | Issue | Contract used here |
| --- | --- | --- |
| Phase 0: Parity foundation and acceptance | #190 | Acceptance, runtime and source-ledger rules. |
| Phase 1: Data, settings and world contract | #191 | Settings and localisation, formats and DLC, world, content inventory. |
| Phase 2: Engine and simulation contract | #192 | Rendering, physics, actors and animation, AI and navmesh, ADR 0009. |
| Phase 3: Gameplay rules contract | #193 | Combat, items, quests and dialogue, scripting, UI and input, audio. |
| Phase 4: Persistence, platform and implementation plan | #194 | Save model, platform contract, this sequence. |

A planning phase's approval is recorded on the map. This table names the contract, not a claim that every decision inside it is closed.

### Graph

```text
P5  Data core and parity harness
 │
 ▼
P6  Settings, archives and asset pipeline
 ├──────────────► P10 Scripting core, conditions and console
 ▼
P7  World streaming and terrain
 ├──────────────► P8 Rendering and presentation
 └──────────────► P9 Physics and character movement
                         │
P8, P9, P10 ─────────────┴────────────► P11 Actors, animation, AI and navmesh
                                              │
                                              ▼
                                        P12 Combat, items and economy
                                              │
                                              ▼
                                        P13 Quests, dialogue, challenges
                                              │
                                              ▼
                                        P14 UI, input and audio
                                              │
                                              ▼
                                        P15 Save, load, platform and performance
                                              │
                                              ▼
                                        P16 Full content, DLC and languages
                                              │
                                              ▼
                                        P17 Hardening and release
```

P8 and P9 may run in parallel after P7. P10 may run after P6 in parallel with P7-P9, because the VM and command table do not depend on the world. P14 needs the rendering, actor, quest and audio data paths before it can present them, but its XML and audio decoders can start after P6. P16 is not a polish pass: it is the phase that proves every official plugin, language and asset against the same rules.

Scripting is placed before actors and combat because every later subsystem registers commands and event hooks into the VM. Those phases implement the behaviour behind a command; they do not create a second scripting surface. Quest and dialogue content that uses the VM lands in P13.

The earlier [first playable slice plan](../design/implementation-plan.md) remains the bootstrap history for the current code. It is not the full-parity sequence; this page supersedes its ordering for work after the slice.

### Phase table

| Phase | Title | Depends on | Primary layers | Gate |
| --- | --- | --- | --- | --- |
| P5 | Data core and parity harness | none | L0 | User approves canonical data and L0 harness |
| P6 | Settings, archives and asset pipeline | P5 | L0, L2 | User approves resolved settings and asset resolution |
| P7 | World streaming and terrain | P6 | L1, L2 | User approves cell streaming and terrain |
| P8 | Rendering and presentation | P7 | L4 | User approves the fixed-scene image set |
| P9 | Physics and character movement | P7 | L2, L3 | User approves the physics fixture set |
| P10 | Scripting core, conditions and console | P6 | L2, L3 | User approves the VM and console |
| P11 | Actors, animation, AI and navmesh | P8, P9, P10 | L2, L3, L5 | User approves the actor and AI slice |
| P12 | Combat, items and economy | P11 | L2, L3, L5 | User approves the combat and item rules |
| P13 | Quests, dialogue, challenges and achievements | P12 | L2, L3, L5 | User approves the quest and dialogue slice |
| P14 | UI, input and audio | P8, P11, P12, P13 | L3, L4 | User approves menus, input and audio |
| P15 | Save, load, platform and performance | P11-P14 | L1-L3, release | User approves save equivalence and platform |
| P16 | Full content, DLC and languages | P5-P15 | L0-L5 | User approves every add-on and language |
| P17 | Hardening and release | P16 | L0-L5, release | User approves the release candidate |

## 3. Phase specifications

### Phase 5: Data core and parity harness

#### Goal

Prove that OpenFNV reads the same bytes, resolves the same forms and has a harness that can fail. This phase creates the L0 foundation every later acceptance claim depends on.

#### Toward the end product

This phase makes every later parity claim checkable against the shipped plugins. Without a byte-exact data core and a harness that can fail, the world, scripts, quests and content work would have no trustworthy denominator.

#### Depends on

None beyond the approved planning phases.

#### Subsystem specifications

- Plugin container, groups, records and subrecords: [ESM container](../formats/esm-container.md), [Cell records](../formats/cell-records.md), [ADR 0002](../adr/0002-plugin-record-model.md).
- Load order, official content and DLC mounting: [Formats and DLC](formats-dlc.md#load-order), [Formats and DLC](formats-dlc.md#dlc-mounting).
- Content denominator: [Content inventory](content-inventory.md).
- Acceptance method, state schema and evidence: [Acceptance](acceptance.md#data), [Acceptance](acceptance.md#determinism-and-timing), [Acceptance](acceptance.md#evidence).
- Source hierarchy and provenance tags: [the parity README](README.md).

The parity harness lives in `tools/parity/` as Python standard-library tools. It is not part of the game binary and no parity crate is added to the Rust workspace.

#### Deliverables

- Versioned manifest, state and event schemas (`openfnv.parity.manifest/1`, `openfnv.parity.state/1`, `openfnv.parity.event/1`) with schema validation and a refusal to run without a determinism lane.
- A canonical plugin dump: header, group tree, record headers, subrecords in file order, load-order FormIDs, flags, form version and a record-body hash.
- A second independent reader, or an independent decoder lane, used only to compare canonical dumps. A single parser is not an oracle.
- Complete record-signature coverage for the 107 shipped signatures, with typed parsing where L0 needs it and raw preservation everywhere else.
- A load-order model with master resolution, the 255-plugin ceiling, override winners and the pre-order and Gun Runners' Arsenal FormID exceptions represented explicitly.
- A canonical content fingerprint over the ten plugins and every content archive, with no host path.
- The parity runner with exact comparison, negative controls and evidence manifests.
- `openfnv data-audit` v2 with per-signature, per-subrecord and per-archive coverage.
- A phase report naming every open L0 decision and its probe.

#### User-testable slice

The user runs the release-style binary on a licensed install:

```text
openfnv data-audit --canonical
openfnv parity run --layer L0 --set base-and-addons
openfnv data-audit --missing-master
```

Expected behaviour, exactly:

- The audit reports ten official plugins, 107 distinct signatures and 629,788 raw records across the declared content set. A count that differs is a failure unless the canonical run record explains the difference.
- Every content archive is indexed. The content inventory counts 21 content archives and excludes the 83-byte archive-invalidation marker; the format inventory counts 22 archive files including it. The run manifest states which set it used and classifies any extra archive. An unclassified archive is a failure.
- Every FormID resolves to an origin plugin and a winner, including the four pre-order packs and the Gun Runners' Arsenal out-of-range record. An unresolved FormID is a failure with a record, not a silent skip.
- The canonical dump from OpenFNV and the independent reader are byte-equal after normalisation.
- The L0 scenario set passes on the base game and every add-on.
- The negative-control manifest with one changed record field fails.
- A missing master is reported by name and does not crash or write a partial world.
- No output contains an absolute path, user name or retail data path.

#### Exit checklist

- [ ] All 107 signatures parse; unknown subrecords are preserved and counted.
- [ ] Every shipped plugin and content archive is identified by content hash.
- [ ] The override winner map is produced for the canonical load order and for one reordered set.
- [ ] The pre-order pack ownership rule and the Gun Runners' Arsenal index rule are explicit and tested.
- [ ] Localized-plugin detection is present. Full string-table resolution may land in P6, but the L0 dump must not silently misread the flag.
- [ ] The harness refuses a scenario without an oracle class or determinism lane.
- [ ] Every comparator has a negative control that fails.
- [ ] Evidence manifests use relative paths only and hash every file.
- [ ] `openfnv data-audit` and `openfnv parity run` are deterministic across repeated runs.
- [ ] The phase report lists every open L0 decision and the probe that will settle it.

#### Oracle probes

| Probe | Question | Expected observation |
| --- | --- | --- |
| D1 | Which retail build, storefront, patch level, locale and DLC set is canonical? | A named build and content hash set, recorded once and reused. |
| D2 | Which load order does the oracle actually use? | The compiled order from the retail runtime, not `Plugins.txt` order. |
| D3 | Do `.nam`, `sTestFile1..10` and `Plugins.txt` activate plugins at runtime? | Activation set observed with and without each marker. |
| D4 | What does the oracle do with a missing master? | The exact report-and-continue or block behaviour. |
| D5 | How are the pre-order pack FormIDs owned? | The winner and owner for each pack record. |
| D6 | How is the Gun Runners' Arsenal record with an out-of-range top byte treated? | The resolved owner and definition. |
| D7 | Does a shipped install ever use the localized string-table path? | The flag and table presence for each shipped master. |
| D8 | Is the BSA v104 folder offset absolute or relative? | A full traversal of one shipped archive by both readings; only one succeeds. |
| D9 | Which archives are mounted, and where does `Update.bsa` sit? | The effective archive priority and the overridden assets. |
| D10 | Which record-schema disagreements between public sources matter? | A list of fields where the independent reader and the oracle disagree. |

#### Acceptance layers and tolerances

| Layer | Lane | What must pass |
| --- | --- | --- |
| L0 | `exact` | Identity, enums, counts, flags, strings, FormIDs and hashes. Any difference fails. |
| L1-L5 | not claimed | This phase does not claim a runtime scenario. |

The exact floor is the [Acceptance tolerance table](acceptance.md#tolerances): no tolerance excuses a different key, a missing record, a wrong FormID or a different event order.

### Phase 6: Settings, archives and asset pipeline

#### Goal

Resolve every observable setting, mount every archive in the correct order, and provide the asset decoders and cache that later phases consume.

#### Toward the end product

This phase turns the retail install into a resolved, reproducible input: typed settings, the right archives, decoded assets and the right language. Every later phase consumes that resolved view instead of re-reading original configuration.

#### Depends on

P5.

#### Subsystem specifications

- Settings, precedence, language selection and localization inventory: [Settings and localisation](settings-localisation.md), [ADR 0008](../adr/0008-settings-are-toml.md).
- Archive layout, precedence and loose files: [BSA archives and virtual path resolution](../formats/bsa-paths.md), [Formats and DLC](formats-dlc.md#archive-precedence), [ADR 0003](../adr/0003-asset-source.md).
- DDS decode and slot semantics: [DDS textures](../formats/dds-textures.md).
- NIF geometry, materials and collision decode: [NIF geometry](../formats/nif-geometry.md), [NIF collision](../formats/nif-collision.md), [ADR 0005](../adr/0005-nif-contract.md).
- Terrain decode: [Terrain heightmap data](../formats/terrain-land.md).
- Asset and format inventory: [Formats and DLC](formats-dlc.md#file-format-inventory).

#### Deliverables

- `openfnv.toml` schema v1 with typed fields, defaults, validation and a resolved settings view. Every original option that changes observable behaviour is carried or explicitly documented as launcher-only.
- Settings precedence inside OpenFNV: file, session override, then resolved value. No INI read or write as configuration.
- GMST and GLOB resolution: engine defaults, winning record by load order, session `setgs` override. The source of the engine default table is decided by the GMST gate.
- Plugin activation and import policy, language-plugin placement, `.nam` handling and `.fos`-free save paths.
- Archive source with explicit order, content flags, loose-file precedence and `Update.bsa` handling.
- DDS, NIF geometry/material and NIF collision decoders with mutation tests. KF decode starts here; SPT, FNT, LIP and XML decoders land in the phases that consume them.
- Bounded asset cache with the ADR 0003 budget and deterministic eviction.
- `openfnv doctor` reports the OS, adapter, backend, driver, VRAM, game-data source, plugin-set hash, settings hash, archive order and language inventory without printing a retail path.
- A settings and asset audit extension to `openfnv data-audit`.

#### User-testable slice

The user runs:

```text
openfnv doctor --full
openfnv settings check
openfnv asset inspect --sample
```

Expected behaviour, exactly:

- `doctor` resolves the install and reports the ten-plugin set, the archive order, the language token and a settings hash.
- Changing a supported display or gameplay setting changes the resolved value and is visible in `settings check`; an unknown key warns once and is ignored.
- A loose file with the same path as an archive entry wins or loses according to the configured invalidation rule.
- An add-on archive overrides the base asset it is meant to override, and `Update.bsa` takes its observed priority.
- A sampled NIF, DDS and collision set decodes to the same mesh, texture and shape inventory as the independent decoder.
- A localized master or `_lang.esp` is detected, its codepage is selected from the language, and undecodable bytes are preserved.
- No settings file is written in the original INI format.

#### Exit checklist

- [ ] Every carried setting has a type, default, consumer and test.
- [ ] The resolved settings view is reproducible from the file and the plugin set.
- [ ] The GMST default source is decided and recorded, or the unresolved cases are gated.
- [ ] Archive precedence and loose-file precedence match the oracle for a fixture set.
- [ ] `Update.bsa` and the invalidation marker are classified.
- [ ] DDS, NIF geometry, NIF collision and KF decoders pass mutation and negative tests.
- [ ] The asset cache stays inside its budget and returns identical bytes on hit and miss.
- [ ] `doctor` leaks no path and no user name.
- [ ] Language inventory covers every shipped language and plugin variant.
- [ ] No original INI is read or written as configuration.

#### Oracle probes

| Probe | Question | Expected observation |
| --- | --- | --- |
| S1 | Which file wins for a key in both original INIs? | The prefs value, with the documented `iPresentInterval` exception. |
| S2 | Does `iPresentInterval` come from the game INI or prefs? | The effective present interval at a fixed setting. |
| S3 | How does the oracle treat an unknown or deleted key? | Built-in default or empty string, observed per type. |
| S4 | Which `sLanguage` tokens are accepted, and what is the fallback? | The accepted token set and the unknown-token result. |
| S5 | Where does a `_lang.esp` load, and does its `.nam` force it? | The compiled position and activation state. |
| S6 | Which fonts does each UI slot use, and what glyph coverage do they have? | The slot-to-file map and the coverage per language. |
| S7 | What is the effective archive order with add-ons and `Update.bsa`? | The winning path for a set of duplicate assets. |
| S8 | Which codepage decodes each localized master? | Text that matches the in-game display. |
| S9 | What does an importer read from `Plugins.txt`, `.nam` and `sTestFile`? | The activated set and order it would produce. |
| S10 | Where do GMST defaults come from when the ESM has no record? | The executable table, a generated table or an OpenFNV string; decided explicitly. |
| S11 | Do Epic or Microsoft Store variants change settings or plugin paths? | The folder and file differences, if in scope. |
| S12 | Do any base-game scripts call `GetINISetting` or `SetINISetting`? | The call sites and the session view they read. |

#### Acceptance layers and tolerances

| Layer | Lane | What must pass |
| --- | --- | --- |
| L0 | `exact` | Archive listing, path, decoded size, content hash and winning archive. |
| L1 | `exact` at rest | Resolved settings and asset selection for a fixed state. |
| L2 | `exact` or `bounded` | A setting's observable effect, with the effect isolated. |
| L3-L5 | not claimed | No interaction or playthrough claim. |

### Phase 7: World streaming and terrain

#### Goal

Make the world exist: grid, cell lifetime, terrain, references, reset, regions, water and weather state, sky state and map markers.

#### Toward the end product

This phase gives the engine a world: cells that stream, terrain that joins, references that persist, and water, weather, regions and map state. It is the space every later actor, quest, combat and rendering system populates.

#### Depends on

P6.

#### Subsystem specifications

- World state, streaming, reset, LOD, water, weather, sky and regions: [World](world.md), [ADR 0004](../adr/0004-world-and-cell-model.md).
- Terrain layout, quadrants and seams: [Terrain heightmap data](../formats/terrain-land.md).
- Cell and reference records: [Cell records](../formats/cell-records.md).
- Group and cell-child traversal: [ESM container](../formats/esm-container.md#groups).
- Frame order for grid updates: [Runtime](runtime.md#the-idle).
- Reference and reset state in the save: [Save model](save-model.md#state-to-save).

#### Deliverables

- `WorldGrid` and `CellSpace` for exterior and interior cells, with floor division and the 4096-unit cell rule.
- A cell loader for every cell group type, including persistent, temporary and visible-distant children.
- A loaded-area model with the default 5x5 ring, queue-ahead, re-centre hysteresis and the exterior buffer.
- Reference lifetime: persistent re-attachment by position, temporary recreation, enable parents, visible-distant rules.
- Reset and ageing: detach time, `iHoursToRespawnCell`, encounter-zone veto, change-record purge.
- Terrain for all four quadrants, 33x33 height samples, normals, base textures, force-hide flags and missing-`LAND` fallback.
- Distant terrain and object LOD state, tree LOD state, LOD water and imposters.
- Water height precedence, water type inheritance, automatic-water generation and the documented failure mode.
- Climate, weather selection and blend state, sky mode, image-space selection and the transition state.
- Regions: point containment, weights, priority overrides, border regions and generated-object state.
- Canopy mask state per cell and the grid composite input.
- Map markers, seen data and the player's occupied region.
- Snapshot and restore hooks for every world-visible field.

#### User-testable slice

The user starts a new game at Goodsprings and:

- Walks east across two cell boundaries. The 5x5 ring follows by one row or column; only the entering and leaving cells change; the player spawn is not reset. No terrain hole or seam opens.
- Enters and leaves an interior. The exterior ring unloads and reloads without losing persistent references.
- Loots a container, leaves for more than the configured respawn interval, and returns. The container resets; a never-reset encounter zone does not.
- Moves a persistent reference across a boundary. It is owned by the cell it currently overlaps.
- Visits a water cell. The water height and type match the cell and worldspace records; the shoreline matches the oracle at fixed sample points.
- Advances game time across a weather boundary. The weather changes on the observed cadence and blends over the observed transition.
- Opens the map. Discovered markers and the seen state match the oracle.

Expected behaviour is exact at rest for cell membership, reference set, terrain height, water height and marker state. Weather and transition behaviour is bounded at matched boundaries.

#### Exit checklist

- [ ] Every cell in the release scope loads or is classified as test, holder or LOD-only.
- [ ] Persistent, temporary and visible-distant references follow the lifetime rules.
- [ ] Reset, encounter-zone veto and change-record purge match the probe results.
- [ ] Terrain heights and normals match the oracle at sample points and across seams.
- [ ] Missing `LAND`, hidden quadrants and worldspace defaults behave explicitly.
- [ ] Water height precedence and automatic-water generation are tested.
- [ ] Weather, climate and sky mode are state machines with recorded transitions.
- [ ] Region containment and priority are tested on overlapping regions.
- [ ] Canopy masks composite over the loaded grid.
- [ ] The world state is snapshot-ready for P15.

#### Oracle probes

| Probe | Question | Expected observation |
| --- | --- | --- |
| W1 | When does the loaded cell set change as the player crosses a boundary? | The queue-ahead row and the re-centre threshold. |
| W2 | Does the exterior buffer keep detached cell forms? | The form count after a 25-cell round trip. |
| W3 | Does `iHoursToRespawnCell` gate the reset? | Container contents after the interval. |
| W4 | Does a Never Resets encounter zone veto the reset? | Container contents in that zone. |
| W5 | Does a moved persistent reference re-attach by position? | The owning cell after the move. |
| W6 | Is canopy shadow a per-tree stamp? | The mask change after removing one tree. |
| W7 | Does automatic water fail below the documented default height? | Mesh gaps at the shoreline. |
| W8 | What is the weather-change cadence at volatility 0 and 255? | The hours between changes. |
| W9 | What is the weather transition time from a known Trans Delta? | The blend duration. |
| W10 | Where does terrain LOD split? | The distance where the detail step changes. |
| W11 | Is seen data a 16x16 grid with the documented threshold? | The saved bits and the fully-seen flag. |
| W12 | Does an image-space boundary cut or fade? | The frame sequence and duration. |
| W13 | Is terrain texture tiling 512 units or `fLandTextureTilingMult`? | The visible tile repeat at a fixed camera. |
| W14 | Which cell states are observable from outside? | The state transitions during load, detach and return. |
| W15 | Does retail show a loading-area message while walking? | The message's presence and timing. |
| W16 | What is the `.dlodsettings` field order? | An independent decode of one shipped file. |
| W17 | Does overlapping placeable water take the maximum height? | The water height at an overlap. |
| W18 | How do the climate boundary bytes map to hours? | The in-game clock at each boundary. |
| W19 | How are region weights sampled? | The generated-object density on two overlapping regions. |

#### Acceptance layers and tolerances

| Layer | Lane | What must pass |
| --- | --- | --- |
| L0 | `exact` | `LAND`, `CELL`, `REFR`, `REGN`, `WTHR`, `WATR` and `CLMT` record resolution. |
| L1 | `exact` at rest | Cell set, reference set, terrain heights, water height, markers and seen state. |
| L2 | `exact` or `bounded` | Reset timing, weather cadence and transition, region weights. |
| L3 | `bounded` | A short walk, enter, loot and return sequence. |
| L4 | `bounded` | Terrain and water imagery belongs to P8. |
| L5 | `bounded` | A long traversal belongs to P11 and later. |

Position at rest uses the 0.01 game-unit floor; rotation at rest uses 0.0001 rad. Weather timing uses the bounded game-time tolerance of 0.001 game days.

### Phase 8: Rendering and presentation

#### Goal

Reproduce the draw path, materials, shaders, post-processing and presentation closely enough to pass the perceptual image tier on the reference scenes, with pixel parity where the pipeline is deterministic.

#### Toward the end product

This phase makes that world look like Fallout: New Vegas: the draw path, materials, shaders, lighting, post-processing and presentation. Visual parity is measured here against fixed reference scenes.

#### Depends on

P7. P8 may start its shader and material work after P6.

#### Subsystem specifications

- Scene graph, materials, shaders, image spaces, decals, particles, shadows, SpeedTree, FaceGen, grass, water, sky and LOD: [Rendering](rendering.md).
- NIF contract and material mapping: [ADR 0005](../adr/0005-nif-contract.md), [NIF geometry](../formats/nif-geometry.md).
- Render baseline and its known differences: [ADR 0007](../adr/0007-render-baseline.md).
- Engine parity contract, shader ownership and image oracle: [ADR 0009](../adr/0009-engine-parity-contract.md).
- Texture slots and sRGB: [DDS textures](../formats/dds-textures.md).
- Terrain and water state: [World](world.md#distant-terrain-and-lod), [World](world.md#water).
- Image acceptance and tolerances: [Acceptance](acceptance.md#images).

#### Deliverables

- A custom material and shader system for the documented `BSShader*` families, replacing the `StandardMaterial` approximation.
- Scene-graph semantics: transform composition, property inheritance, child order, LOD child selection, billboards, fade nodes and multi-bound culling.
- The candidate draw order, alpha sort, Z prepass and render-state translation validated by probes.
- Actor shadow maps, canopy shadow composite, decals and their limits, particles and effect shaders.
- Image-space base, modifiers and the effect chain, including HDR, bloom, blur, get-hit, night eye, depth of field, radial blur, motion blur and cinematic grade.
- Water draw path: reflection, refraction, depth colour, noise, fresnel, stencil and underwater fog.
- Sky and weather visuals: atmosphere, sun, clouds, stars, moons, precipitation.
- LOD: per-NIF child selection, object and terrain LOD, tree billboards, texture LOD and imposters.
- SpeedTree and FaceGen substitutes with recorded differences until they pass the perceptual tier.
- Grass scatter and wind.
- Presentation: gamma, sRGB policy, MSAA, anisotropy, resolution, window mode and screenshot path.
- A fixed-scene capture library with pose, time, weather, FOV convention, settings and shader package recorded.

#### User-testable slice

The user opens the capture library and compares each fixed scene against the oracle:

- Goodsprings daylight, exterior, fixed camera.
- The Strip at night with image-space and emissive content.
- An interior with a terminal and a shadowed actor.
- A water shoreline and an underwater view.
- A weather transition at two fixed game hours.
- A SpeedTree tree at full detail and at billboard distance.
- A FaceGen head at neutral expression and with one shape and one texture coefficient changed.
- A decal wall after sustained fire.
- A particle emitter at a fixed age.

Each scene passes the `perceptual` tier with SSIM at least 0.98 global and 0.95 per unmasked region, and colour error at most the declared threshold. The deterministic synthetic fixture passes `pixel`. The control frame with a one-pixel shift fails.

#### Exit checklist

- [ ] Every rendered NIF block in the shipped content is classified as rendered, skipped or a known difference.
- [ ] The draw inventory at a frozen pose is exact before any image comparison.
- [ ] The draw order, alpha sort and Z prepass match the probes.
- [ ] Opaque, alpha-tested and alpha-blended surfaces use distinct pipeline states.
- [ ] Actor shadows exist; world-geometry shadow maps do not, unless the probe proves otherwise.
- [ ] Decals, particles, water, sky and image-space effects pass their feature tolerances.
- [ ] LOD child selection and transition distances match.
- [ ] SpeedTree and FaceGen differences are owned and expiring.
- [ ] Gamma and sRGB policy is identical across world, effects, water, sky and UI.
- [ ] The capture library records every control in [Rendering](rendering.md#controls).

#### Oracle probes

| Probe | Question | Expected observation |
| --- | --- | --- |
| R1 | Are shadows actor-only? | Building and tree shadows stay; the actor shadow disappears when disabled. |
| R2 | Does the shader package change the image? | Two packages on one scene, compared. |
| R3 | What is the alpha sort order? | Two overlapping planes and one ordered node at a fixed pose. |
| R4 | When is the Z prepass selected? | Alpha-tested foliage with and without the combination. |
| R5 | Does `NiTexturingProperty` render in retail? | The same mesh with the legacy path only. |
| R6 | Is `NiMaterialProperty` specular colour used? | A non-zero and a zero specular mesh. |
| R7 | What is the decal depth bias at a grazing angle? | Decal position and clipping. |
| R8 | What are the decal count and per-actor limits? | The fade order under sustained fire. |
| R9 | What is the particle sort order? | Two emitters with different blend modes. |
| R10 | Is water reflection planar or screen-space? | The reflected image offset and blur. |
| R11 | What is the water surface and underwater clip rule? | Shoreline, underwater view and fog. |
| R12 | How do two weathers blend? | Cloud, colour and fog interpolation at fixed hours. |
| R13 | How do two image-space modifiers compose? | Tint plus radial blur at a fixed duration. |
| R14 | Is `NiLODNode` range or screen-proportion based? | The child change distance. |
| R15 | What are the tree billboard size and mip bias? | The billboard at the transition distance. |
| R16 | Is FaceGen assembled at runtime or baked? | One shape and one texture coefficient change. |
| R17 | Where is the gamma ramp applied? | The same scene at two gamma values. |
| R18 | Does canopy shadow composite over the grid? | The darkening mask after removing one tree. |
| R19 | Is grass a NIF path, a shader path or both? | Density, slope fit, wind and fade with each toggle. |
| R20 | What is the world draw order? | A scene with opaque, alpha, decal, particle, water, sky and first-person content. |
| R21 | What is the HDR and bloom chain? | The bloom profile and luminance histogram. |
| R22 | Does `iShadowMode` change the shader permutation? | Two shadow modes on one actor scene. |
| R23 | What are the units of `fFadeInTime` and the LOD fade curve? | The fade duration at a fixed object. |
| R24 | How is first-person geometry separated in depth? | The viewmodel against world geometry and shadows. |
| R25 | Are particles CPU-simulated with a fixed step? | The emission count across frame rates. |

#### Acceptance layers and tolerances

| Layer | Lane | What must pass |
| --- | --- | --- |
| L0 | `exact` | Draw inventory, material resolution, texture slots, shader flags, LOD child, light list and shader package. |
| L1 | `exact` at rest | Camera, pose, time, weather and loaded cell. |
| L4 | `pixel`, `perceptual`, `structural` | `pixel` for deterministic synthetic fixtures; `perceptual` for release scenes; `structural` only as a temporary tier. |
| L2-L3 | `bounded` | A visual consequence of a rule, where the rule is owned by another phase. |

Feature tolerances are the starter values in [Rendering](rendering.md#visual-parity-tolerances): silhouette IoU at least 0.98, edge alignment within 2 px, flat patch colour at most 2 ΔE2000, actor shadow IoU at least 0.97, water shoreline within 2 px, sky gradient at most 2 ΔE2000, FaceGen silhouette IoU at least 0.98. These are calibrated before release.

### Phase 9: Physics and character movement

#### Goal

Reproduce the observable physics result: static collision, character movement, dynamic props, projectiles, explosions, queries, traps, water and ragdolls.

#### Toward the end product

This phase makes the world behave physically: collision, character movement, props, projectiles, ragdolls and queries. It is what makes walking, shooting and picking things up feel like the original rather than a scene viewer.

#### Depends on

P7.

#### Subsystem specifications

- Havok-to-Rapier mapping, layers, character controller, bodies, queries, ragdolls and exactness boundary: [Physics](physics.md).
- Fixed step, kinematic player and collision layers: [ADR 0006](../adr/0006-physics-and-controller.md).
- Variable gameplay clock, fixed test step and units: [ADR 0009](../adr/0009-engine-parity-contract.md).
- Collision shape decode and Havok scale: [NIF collision](../formats/nif-collision.md).
- Water and grid origin: [World](world.md#water), [World](world.md#grid-array-rotation).
- Frame clock and physics accumulator: [Runtime](runtime.md#fixed-and-variable-update).

#### Deliverables

- A Rapier world in game units with the measured `length_unit` and one axis seam.
- The collision layer strategy chosen from the three documented options, with the original layer, part and group preserved on collider user data.
- Static terrain and NIF colliders, dynamic and keyframed bodies, body properties and mass.
- The kinematic character controller with step, slope, snap, support and push behaviour calibrated to the probes.
- Gravity, jump and swim state.
- Projectiles, hitscan, lobbers, beams, flames, explosions, mines and traps.
- Query primitives and the special line-of-sight rules.
- Islands, sleep, CCD, substeps and the fixed test step.
- Ragdolls and constraints, with statistical acceptance and known differences.
- Water forces for props and the actor swim state.
- Physics fixture scenes and a deterministic fixed-seed harness.

#### User-testable slice

The user runs the physics fixture set:

- Walk up ramps at 35, 40, 45, 50 and 55 degrees. The pass/fail boundary matches the oracle.
- Walk into steps of 8, 16, 24 and 32 game units. The step boundary matches.
- Walk down an 8-unit and a 16-unit staircase. Grounded transitions match within one fixed step.
- Walk off a ledge and across a triangle seam. No jitter, no fall-through.
- Push objects of mass 47, 48, 95 and 96. The push threshold matches.
- Enter water at a known height. The swim state and floating height match.
- Fire a missile, throw a lobber, detonate an explosion. The impact, bounce and impulse are within the bounded tolerances.
- Put one fixture on each collision layer and send an actor, projectile, ragdoll and camera ray at it. The pass, block and detect matrix matches.
- Drop a ragdoll from a fixed pose. The settle is within the statistical tolerances.

#### Exit checklist

- [ ] The physics rate, world scale and layer representation are decided.
- [ ] Static colliders and terrain match the oracle shape inventory.
- [ ] The character controller matches the slope, step, snap and support probes.
- [ ] Dynamic bodies, mass and push behaviour match the probes.
- [ ] Projectiles, explosions and mines match hit or miss, then bounded impact.
- [ ] Query and LOS booleans match on the fixture set.
- [ ] Ragdoll settle is statistical and no joint separates.
- [ ] Sleep and wake are compared as a settled set, not exact frames.
- [ ] The save-owned physics fields are identified for P15.
- [ ] Every exactness limit is recorded in the risk register and the known-difference ledger.

#### Oracle probes

| Probe | Question | Expected observation |
| --- | --- | --- |
| PH1 | What is the maximum walkable slope? | Pass/fail at five ramp angles. |
| PH2 | What is the effective step height? | Pass/fail at four step heights and two speeds. |
| PH3 | How much snap or keep distance does the controller have? | Airborne frames and vertical trajectory on step-downs. |
| PH4 | How does support behave on a ledge and a triangle seam? | Grounded transitions and jitter. |
| PH5 | When does the actor enter the swim state? | The frame of entry, float height and exit. |
| PH6 | Do wooden and metal props float or sink? | The settle depth and motion. |
| PH7 | Where does a projectile impact, and in which frame? | Impact point and damage frame. |
| PH8 | What are the first three lobber bounces? | Bounce positions. |
| PH9 | What is the explosion impulse curve and orientation? | Crate velocity and direction. |
| PH10 | Does the explosion LOS buffer work behind a low wall? | Damage with and without the buffer. |
| PH11 | Which layers block line of sight? | Boolean results for transparent, trigger, invisible wall and LOS layers. |
| PH12 | Which layers can be activated through? | Crosshair target behind glass and an invisible wall. |
| PH13 | Is the push threshold mass 95 or 96? | Whether the actor moves each mass. |
| PH14 | How does a human ragdoll settle? | Centre of mass, bone directions and joint gaps. |
| PH15 | When does a sleeping stack wake? | The frame the stack moves after a hit. |
| PH16 | What is the pairwise collision matrix? | Pass, block and detect for each relevant layer. |
| PH17 | Does the original substep at 30, 60 and 120 fps? | Position after one frame at each rate. |

#### Acceptance layers and tolerances

| Layer | Lane | What must pass |
| --- | --- | --- |
| L2 | `exact` | Ray hit or miss, LOS boolean, activation target, trigger enter set, slope and step pass/fail. |
| L3 | `bounded` | Character endpoint within 0.5 game units, projectile impact within 1 unit per 1000 travelled, explosion direction within 5 degrees and speed within 10 percent. |
| L4 | `bounded` | The visible consequence of a physics event. |
| L5 | `bounded` or `statistical` | Routes, stacks, debris and ragdolls. |

Exact solver output cannot match Havok. Contact sequences, manifolds, integration, shape margins, ragdoll limits, motors, islands, CCD and random inputs are recorded in [Physics](physics.md#where-exact-solver-output-cannot-match). A scenario that needs those declares the matching lane.

### Phase 10: Scripting core, conditions and console

#### Goal

Implement the base Fallout: New Vegas script language, the condition evaluator and the console. Subsystem commands register into the VM as their owning phase lands.

#### Toward the end product

This phase makes content executable. The script VM, condition evaluator and console are the layer every quest, object and actor behaviour calls into, so later phases implement commands instead of adding a second scripting surface.

#### Depends on

P6. P10 may run in parallel with P7-P9.

#### Subsystem specifications

- Script units, scopes, blocks, compiler, VM, conditions, console, debug toggles and command inventory: [Scripting](scripting.md).
- Condition ownership on quests and dialogue: [Quests and dialogue](quests-dialogue.md#condition-gates).
- Event block names and script timing: [Acceptance](acceptance.md#scripts), [Runtime](runtime.md#scripts).
- Script-visible state in the save: [Save model](save-model.md#state-to-save).
- `GetSecondsPassed`, quest delay and `SetGlobalTimeMultiplier`: [Runtime](runtime.md#timer).

#### Deliverables

- `SCPT` and embedded script collection decode: `SCHR`, `SCDA`, `SCTX`, `SLSD`, `SCVR`, `SCRO`.
- A compiler for the base language: `Begin`, `End`, `Set`, `If`, `ElseIf`, `Else`, `EndIf`, `Return`, expression statements and function calls.
- A VM that runs compiled statements with the documented scopes, error handling and reentrancy.
- The 626-slot script-function table and the 205-slot console table, with names, aliases, argument validation and domain registration.
- The 250 condition-capable functions and the `CTDA` evaluator with AND/OR precedence and run-on semantics.
- Result fragments for stage, dialogue, package, terminal, patrol and perk entries.
- Quest delay, `GetSecondsPassed` and per-script time buffers.
- The console: selected reference, `prid`, `set`, `setav`, `modav`, `forceav`, `getav`, `setgs`, `getgs`, `setini`, `getini`, `bat`, `rbat`, `scof`, `closefile`, `help`, `clr`, `cls` and the meta-command surface.
- Debug toggles with recorded on/off state.
- Script-local and effect-local save hooks.
- A command coverage report against the 605 named script commands and 205 console commands.

#### User-testable slice

The user runs the script and console test set:

- Load all 3,715 shipped scripts. Every `SCDA` decodes; no unknown opcode is silently skipped.
- Run a synthetic script with each block type, nested `If`, `ElseIf`, `Else`, a function call, a reference call and a `Return`. The output matches the expected locals and side effects.
- Run a condition fixture with `A AND B OR C AND D`. The result matches the documented `A AND (B OR C) AND D` grouping.
- Set, get and modify actor values, globals and quest variables from the console. The values match.
- Run a batch file with `bat` and capture output with `scof`. The output file is complete and the console returns.
- Trigger `GetSecondsPassed` twice in one frame. Both calls return the same value.
- Apply a temporary effect, a permanent ability and damage to one actor value. The four getters expose the documented pools.
- Use a console meta command from the documented surface. It behaves or is recorded as an unconfirmed difference.

#### Exit checklist

- [ ] All shipped scripts decode; unknown functions and opcodes produce typed errors.
- [ ] The base and FNV opcode ranges are confirmed or explicitly gated.
- [ ] The condition operator encoding is settled by the independent parser and the oracle.
- [ ] The condition evaluator matches the AND/OR grouping and run-on rules.
- [ ] The VM handles nested runs and `SetStage` reentrancy.
- [ ] Quest delay, `GetSecondsPassed` and the global time multiplier match the probes.
- [ ] Result fragments have the documented scope and declaration limits.
- [ ] The console surface is covered, with meta commands marked confirmed or unconfirmed.
- [ ] Script and effect locals are snapshot-ready.
- [ ] No script-extender feature is accepted as base language.

#### Oracle probes

| Probe | Question | Expected observation |
| --- | --- | --- |
| SC1 | Does the base range end at `0x11D8`? | The opcode of the first FNV-only function. |
| SC2 | Are command names and aliases case-insensitive, and which alias wins? | The dispatched function for each spelling. |
| SC3 | Can an authored script call the console opcode range? | The result of a script that calls a console slot. |
| SC4 | Does the console compile each line as a script? | The reference bound with no selection and the result of a script function call. |
| SC5 | Does `SetDebugText` work in the released game? | The debug page change or no effect. |
| SC6 | Where is the `CTDA` comparison operator stored? | One parser reading that reproduces the oracle's result. |
| SC7 | Is the first quest-script run immediate or delayed? | The first execution time after `StartQuest`. |
| SC8 | Does `GetSecondsPassed` reset when a quest script restarts? | The value before and after restart. |
| SC9 | Do effect locals survive a cell unload and reload? | The local value after reload. |
| SC10 | May a result fragment declare variables? | The variable that changes, or a compile error. |
| SC11 | Do logical AND and logical OR short-circuit? | Side effects of the unevaluated operand. |
| SC12 | What are the source size, expression, local and reference limits? | The acceptance boundary of each limit. |

#### Acceptance layers and tolerances

| Layer | Lane | What must pass |
| --- | --- | --- |
| L2 | `exact` | Expression evaluation, condition result, function result, local value. |
| L3 | `exact` for order, `bounded` for timing | Block order, `SetStage` reentrancy, quest delay and script event order. |
| L4-L5 | not claimed | Presentation and playthrough belong to later phases. |

### Phase 11: Actors, animation, AI and navmesh

#### Goal

Make actors exist, behave and move: object model, actor values, process tiers, skeletons, animation, first person, FaceGen, death, packages, detection, combat goals, navmesh and pathing.

#### Toward the end product

This phase fills the world with actors: NPCs, creatures, skeletons, animation, AI, packages, detection and navmesh pathing. It turns a static world into an inhabited one.

#### Depends on

P8, P9, P10.

#### Subsystem specifications

- Actor object model, actor values, process levels, skeletons, locomotion, idles, furniture, first person, weapon animation, FaceGen, head tracking, death and ragdoll: [Actors and animation](actors-animation.md).
- Packages, detection, social behaviour, combat goals, navmesh, path building, doors and jumps: [AI and navmesh](ai-navmesh.md).
- Process-list tiers and AI frame order: [Runtime](runtime.md#process-lists), [Runtime](runtime.md#ai-and-combat).
- Collision, mover and ragdoll: [Physics](physics.md).
- Reference lifetime and reset: [World](world.md#references-persistent-temporary-visible-distant).
- Script hooks and event blocks: [Scripting](scripting.md#event-blocks).

#### Deliverables

- Reference, mobile-object, actor, character, creature and player layers with the state each owns.
- Life state, death flag and killer, with the load precedence decided by the probe.
- Actor values: base, temporary, permanent and damage pools, derivation, clamping and `AVIF`-driven sections.
- Four process tiers with the documented cadence and tier-transition side effects.
- Race and sex skeletons, creature skeletons, biped slots, armor addons, KF controller graph, animation groups, sections, blending and fallback.
- Locomotion: walk, run, sneak, swim, fly, jump and fall, with the speed formula driven by settings and actor values.
- Idles: tree selection, replay delay, random idles and idle markers.
- Furniture: marker numbering, sit and sleep state machine and use flow.
- First person: separate rig, camera, weapon model, iron sights and sound routing.
- Weapon animation actions and text-key timing.
- FaceGen assembly, morph families, expression, phoneme and modifier blending, and head tracking.
- Death, ragdoll pose, dismemberment and corpse state.
- Package records, package stack, schedule, script package, run-once package and the package types.
- Detection value, four states, events, target list, aggression, assistance, confidence, combat search and social barks.
- Combat style, cover, flee and group strategy state.
- `NAVM` and `NAVI` decode, cross-cell links, door portals, runtime cuts, obstacle avoidance and closed-door state.
- Path builder, A* over triangles, cost weights, point-of-visibility smoothing and path fallback.
- Door, jump-down, fall and swim path states.
- Snapshot and restore hooks for actor, AI and path state.

#### User-testable slice

The user plays an actor slice:

- Goodsprings NPCs run their sandbox packages, use idles, sit on furniture and greet the player.
- A companion follows at the configured distance and copies sneak state.
- A guard warns an intruder, waits the configured interval and then attacks.
- The player sneaks behind an NPC. The detection states and the alert and combat transitions match the oracle.
- An NPC paths through a door, waits for it to open and crosses. A sliding door is treated as passable.
- An NPC jumps down a marked drop-down only when the package allows falls.
- The player draws a weapon, aims, fires and reloads. The animation groups and text-key events match.
- Toggle first and third person. The separate rig, weapon model and sound routing match.
- Kill an actor with a headshot. The death state, ragdoll and head dismemberment match the probe.
- A FaceGen head with one shape and one texture coefficient change matches the capture.
- An NPC head-tracks the player, then stops while aiming or firing.

#### Exit checklist

- [ ] Every actor state family is classified as base, reference, runtime or presentation.
- [ ] The actor-value pools and derivation match fixed-state probes.
- [ ] Process tiers and tier transitions match.
- [ ] Skeleton, KF and animation fallback match.
- [ ] Locomotion speeds match the formula within 1 percent over one second.
- [ ] Idles, furniture and first person match.
- [ ] FaceGen and head tracking match their image probes.
- [ ] Death and ragdoll enter the correct state and save the correct fields.
- [ ] Package selection and re-evaluation match.
- [ ] Detection states, events and social barks match.
- [ ] Navmesh decode, connections, door portals and path smoothing match.
- [ ] Path and AI state are snapshot-ready.

#### Oracle probes

| Probe | Question | Expected observation |
| --- | --- | --- |
| AC1 | Does the dead flag or the life state win at load? | `GetDead` and `GetLifeState` after reloading a dying actor. |
| AC2 | Which pool does each mechanism write? | Temporary, permanent, damage and base values after save and load. |
| AC3 | What changes on a process-tier transition? | Health, conditions, package and animation after a walk away and back. |
| AC4 | Is idle replay delay per actor and per idle? | The chosen idle on two forced picks. |
| AC5 | Are furniture marker numbers fixed or NIF data? | The pose and heading on every marker of one model. |
| AC6 | Does the hidden first-person rig animate? | Its state and sound routing in third person. |
| AC7 | What is the KF fallback order? | The substitute clip after one KF is removed. |
| AC8 | Do the iron-sights flags select different clips in each camera mode? | The clip in each of four combinations. |
| AC9 | Are phoneme and modifier morphs independent? | The face with each and both. |
| AC10 | What suppresses head tracking? | Body turn and look IK with each flag. |
| AC11 | Does the saved ragdoll pose restore? | The corpse pose before save, after load and after settle. |
| AC12 | Which FaceGen state persists? | Neutral face and expression after reload. |
| AI1 | Which package is selected when two are valid? | The first valid package, then the result of `evp`. |
| AI2 | Does the schedule compare only the hour? | The switch at an 08:00 one-hour window. |
| AI3 | Is package re-evaluation 10 or 20 seconds? | The delay after a condition changes. |
| AI4 | Does a script package override the list and when is it dropped? | The active package before, during and after. |
| AI5 | Does a patrol re-evaluate without `evp`? | The package after a higher-priority package becomes valid. |
| AI6 | What does sandbox choose with food, bed, furniture and idles? | The action sequence and the probability reset. |
| AI7 | What follow distance and sneak radius are used? | The maintained distance and the sneak copy range. |
| AI8 | What are the guard warning count and delay? | The warning sequence before combat. |
| AI9 | What detection value enters Alert and Combat? | The thresholds at fixed Sneak and light. |
| AI10 | How far does a loud versus silent event alert? | The alert radius and state. |
| AI11 | Is the `NAVM` layout correct? | An independent decode of vertices, triangles, edges, flags, doors and grid. |
| AI12 | Does `NAVI` point at the right cells and doors? | The info map compared with the meshes. |
| AI13 | How do preferred and water triangles change cost? | The path with and without each flag. |
| AI14 | What happens when a door portal is missing? | The actor cannot use the door. |
| AI15 | When does an actor jump down? | The drop-down with and without `Allow Falls`. |
| AI16 | Which smoother stage produced the path? | The node list under each toggle. |

#### Acceptance layers and tolerances

| Layer | Lane | What must pass |
| --- | --- | --- |
| L2 | `exact` | Actor values, life state, package selection, detection state, path existence. |
| L3 | `bounded` | Movement endpoint within 0.5 units, grounded transitions within one step, animation event order exact. |
| L4 | `bounded` | Head, FaceGen and animation presentation. |
| L5 | `bounded` or `statistical` | Routes, sandbox choices, combat outcomes and ragdoll poses. |

### Phase 12: Combat, items and economy

#### Goal

Implement the damage pipeline, VATS, item and inventory state, barter, repair, mods, crafting and leveled lists.

#### Toward the end product

This phase delivers the core gameplay loop: damage, VATS, items, inventory, barter, repair, mods, crafting and leveled lists. It is where the player can fight, loot, trade and build.

#### Depends on

P11.

#### Subsystem specifications

- Damage, armour, condition, criticals, body parts, spread, bursts, projectiles, explosions, melee, mines, active effects, VATS, difficulty and Hardcore: [Combat](combat.md).
- Item forms, stacks, holders, ownership, containers, merchants, barter, condition, repair, mods, recipes and leveled lists: [Items](items.md).
- Projectile flight and explosion impulse: [Physics](physics.md#projectiles-and-explosions).
- Actor values and limb condition: [Actors and animation](actors-animation.md#actor-values).
- Combat HUD and script events: [UI and input](ui-input.md#hud-reticle-and-compass), [Scripting](scripting.md#combat-and-damage).
- Inventory and economy save state: [Save model](save-model.md#state-to-save).

#### Deliverables

- The damage pipeline in a documented order: select shot, resolve hit, build damage, apply armour, apply multipliers, apply consequence, emit event.
- DR, DT, the 20 percent floor, ammo DT modifiers and difficulty.
- Weapon and armour condition curves, jam and rate-of-fire brackets.
- Critical chance and damage, sneak attacks, Better Criticals, `CRDT` effects.
- Body-part multipliers, limb condition, crippling, dismemberment and gore.
- Spread, recoil, bursts, multi-projectile shots, hitscan timing and tracers.
- Explosions: damage, impulse, knockdown, radiation, orientation and LOS.
- Melee, unarmed, power attacks and reach.
- Mines: proximity, timer, disarm, shoot and reverse-pickpocket.
- Active effects and magic: records, archetypes, stacking, resistance, duration and impact order.
- VATS: entry, time, camera, AP, modes, hit chance, damage and criticals.
- Difficulty and Hardcore rules.
- Item forms and the item graph.
- Stack identity, merge and split.
- Holder seeding, live inventory, containers and respawn.
- Ownership, theft, faction reaction and karma.
- Merchant containers, stock, caps, service flags and barter.
- Condition, value, repair and vendor repair.
- Weapon mods: install, permanence, derived stats and model swap.
- Recipes, categories, visibility, ingredients, outputs and quirks.
- Leveled-list draw, flags, chance none and level source.
- Snapshot and restore hooks for inventory, equipment, effects and economy.

P12 emits combat events to the event stream and a debug overlay. The shipped HUD, messages and kill camera are presented in P14. The P12 gate is the rule result and the event order, not the final presentation.

#### User-testable slice

The user runs a combat and item test set:

- Fire one weapon at a fixed target with fixed skill, condition, ammo, DR, DT and difficulty. A normal, critical, sneak-critical and headshot hit produce the expected health deltas.
- Use one weapon at 100, 75, 50, 25 and 1 percent condition. Damage and jam behaviour match.
- Cripple one and both arms. The melee damage penalty matches the oracle, not the disputed formula.
- Fire a fixed weapon at a wall at several ranges. The spread distribution matches within tolerance.
- Enter VATS with one, two and three shots. AP cost, hit chance and damage match.
- Hit each body part at fixed damage. Health, limb condition and cripple effects match.
- Detonate a grenade at a fixed distance. A crate's velocity and direction match.
- Place a mine, approach with different Explosives skill, disarm it, shoot it and reverse-pickpocket it.
- Apply one effect twice and two effects sharing a base effect. Stacking and duration match.
- Pick up, drop, split and transfer items with different condition and ownership. Stacks stay distinct.
- Steal an owned item. The stolen flag, karma and faction reaction match.
- Buy and sell at fixed Barter. Prices, clamps and rounding match.
- Repair an item with another item and at a vendor. Condition, cost and source destruction match.
- Install a weapon mod. The model, value, stats and permanence match.
- Craft a recipe at each station. Ingredient use, output and quirks match.
- Open a leveled container at fixed player level. The draw matches or is recorded as statistical.

#### Exit checklist

- [ ] The damage order after DT is settled or each term is gated.
- [ ] The arm-condition term is settled.
- [ ] The location multiplier and critical order are settled.
- [ ] VATS hit chance and the shipped VATS settings are settled.
- [ ] Spread conversion and burst critical rules are settled.
- [ ] Explosion falloff, orientation and LOS are settled.
- [ ] Magic stacking, resistance and impact order are settled.
- [ ] Difficulty and Hardcore scope are settled.
- [ ] Stack identity and save delta base are settled.
- [ ] Ownership precedence and merchant skill are settled.
- [ ] Repair rounding and vendor cap are settled.
- [ ] Leveled-list draw has a lane and a seed policy.
- [ ] Recipe state and output quirks are settled.
- [ ] All item and combat state is snapshot-ready.

#### Oracle probes

| Probe | Question | Expected observation |
| --- | --- | --- |
| CB1 | What is the damage order after DT? | Health deltas for normal, critical, sneak and headshot hits. |
| CB2 | What are the condition curves? | Damage and protection at five condition values. |
| CB3 | Is the arm penalty 20/40 percent or 5/10 percent? | Melee damage with one and two crippled arms. |
| CB4 | How is critical chance rolled? | Hit rate across Luck, multiplier, fire rate and VATS. |
| CB5 | What is the spread degree conversion? | Impact distribution at fixed range. |
| CB6 | What is the VATS hit-chance formula? | Displayed chance and actual hit rate across the inputs. |
| CB7 | What are the VATS damage and critical rules? | Damage and critical rate in and out of VATS, including a shotgun. |
| CB8 | How is AP cost summed and rounded? | AP for one, two and three shots and a reload. |
| CB9 | What are the melee reach and power-attack multipliers? | Damage and reach at fixed scale. |
| CB10 | How does each body part take damage? | Health, limb condition and cripple threshold. |
| CB11 | What severs or explodes a living limb? | The hit or death result for each On Hit mode. |
| CB12 | What is the explosion knockdown formula? | Knockdown at fixed Agility, health and distance. |
| CB13 | What are the mine rules? | Proximity, timer, disarm, destruction and inventory timer. |
| CB14 | How do active effects stack? | The effect state after repeats and shared base effects. |
| CB15 | What is the magic impact order? | The order of script effect, damage, OnHit and OnMagicEffectHit. |
| CB16 | What does difficulty change? | Player and enemy damage at all five settings, and kill XP. |
| CB17 | What does Hardcore change? | Stimpak healing, limb healing, ammo weight, companion death and needs. |
| CB18 | What is the combat UI and event order? | Health bar, DT shield, messages, kill camera and OnDeath. |
| IT1 | What extras split a stack? | The merge result for each extra. |
| IT2 | Is the save item value a delta from the base list? | A fresh, partly looted and script-added inventory. |
| IT3 | Does an absent extra mean the base default? | Condition, count, owner and mods after a round trip. |
| IT4 | What is ownership precedence? | The owner for item, container, cell, dropped and dead-actor cases. |
| IT5 | Does merchant Barter affect prices? | The same trade with two merchant skills. |
| IT6 | Where is barter rounding applied? | The total for a multi-unit trade. |
| IT7 | Is the 32,768-cap vendor bug reproduced? | Vendor payment at the cap. |
| IT8 | Which service flags filter selling? | The sell list for each flag combination. |
| IT9 | Does repair round up or down? | The final condition at a known formula result. |
| IT10 | What is the vendor repair cap? | The maximum condition at each Repair skill. |
| IT11 | What is the leveled-list draw algorithm? | The distribution and the RNG consumption order. |
| IT12 | Is there learned recipe state? | The recipe list after a quest and after reload. |
| IT13 | Do output quirks reproduce? | `OnAdd`, `MISC`-until-pickup and leveled-item cases. |
| IT14 | Are mods only a three-bit flag? | Derived stats after save, load and vendor transfer. |

#### Acceptance layers and tolerances

| Layer | Lane | What must pass |
| --- | --- | --- |
| L2 | `exact` or `bounded` | Hit or miss, critical yes or no, death, AP total, cripple state exact; damage within one point; spread and impulse bounded. |
| L3 | `bounded` | A short combat, theft, trade, repair or craft sequence with exact event order. |
| L4 | `bounded` | HUD, impact, sound and image-space consequences. |
| L5 | `bounded` or `statistical` | Loot, pellet distribution, debris and multi-body explosions. |

### Phase 13: Quests, dialogue, challenges and achievements

#### Goal

Implement the quest graph, dialogue matching and conversation rules, challenges, achievements and the quest-facing events that the rest of the game consumes.

#### Toward the end product

This phase delivers the narrative layer: quests, dialogue, challenges and achievements. It is what connects the world, actors and combat into a playable Fallout: New Vegas story.

#### Depends on

P11, P12.

#### Subsystem specifications

- Quest model, stages, objectives, conditions, dialogue topics, infos, responses, conversation history, camera, challenges, achievements and the quest graph: [Quests and dialogue](quests-dialogue.md).
- Condition evaluator and result fragments: [Scripting](scripting.md#conditions), [Scripting](scripting.md#virtual-machine).
- Quest and dialogue state in the save: [Save model](save-model.md#state-to-save).
- Dialogue menu and controls: [UI and input](ui-input.md#the-menu-catalogue).
- Voice and lip timing: [Audio](audio.md#conversation-timing).
- Content denominator and per-add-on counts: [Content inventory](content-inventory.md#headline-counts).

#### Deliverables

- Quest state: running, enabled, completed, failed, highest stage, stage done bits, log dates, objective state and display flags.
- Stage items, per-item conditions, result scripts, complete and fail flags, next-quest links and recursive stages.
- Objectives, targets, target conditions, compass flags and target validation.
- Quest scripts, delay and locals.
- Dialogue topics, infos, responses, prompts, speaker and listener, emotion, sound and idles.
- Ordered matching: quest state, conditions, say-once, once-a-day, previous-topic links, repeat rules, random and deferred fallbacks.
- Conversation state, previous-topic history, camera and look behaviour.
- Begin and end result fragments, goodbye, run-immediately, speech challenges and failure results.
- Challenges: 15 types, progress, completion count, recurring, locked, interval and effect script.
- Achievements: local store behind a platform adapter, once-only semantics and a flush queue.
- The published quest graph, the internal controller graph and the reads-quest-state graph.
- Snapshot and restore hooks for quest, dialogue and challenge state.

P13 uses a debug conversation surface and the console for its user slice. The shipped dialogue menu and its camera belong to P14. The P13 gate is the matching, state and result rules, not the final presentation.

#### User-testable slice

The user plays:

- The Goodsprings opening from character creation to the first main-quest stage.
- One side quest with a condition-gated objective and a target that appears and disappears.
- One faction branch to a checkpoint where another branch fails.
- One DLC quest chain from its first stage to its ending checkpoint.
- A conversation with two infos under one topic, one condition false and one true.
- A say-once line with two speakers and a save and reload.
- A say-once-a-day line at 0, 11 and 13 game hours.
- A quest with and without Allow Repeated Conversation Topics.
- A challenge with a 50-point threshold incremented by 1, 49 and 51.
- A recurring challenge with excess progress.
- One base and one add-on achievement, then reload.

Expected behaviour: quest state, stage high-water, objective state and dialogue choice match exactly at fixed states; timing and random dialogue are bounded or statistical.

#### Exit checklist

- [ ] The stage state shape, high-water rule and 8-bit question are settled.
- [ ] Objective states and target-list scope are settled.
- [ ] Dialogue match order, say-once scope and once-a-day clock are settled.
- [ ] Conversation history across save is settled.
- [ ] Random dialogue stack and speech-challenge rolls have a lane.
- [ ] Camera targets and `fDlg` units are settled.
- [ ] Challenge hooks, progress and interval are settled.
- [ ] Achievement store location and console policy are settled.
- [ ] Every published quest and every internal quest class is classified.
- [ ] Quest, dialogue and challenge state is snapshot-ready.

#### Oracle probes

| Probe | Question | Expected observation |
| --- | --- | --- |
| Q1 | Is the saved stage state a bitset or a high-water mark? | `GetStage` and `GetStageDone` after setting low, high, low. |
| Q2 | Does the runtime clamp stage indices to 8 bits? | `SetStage` at 255, 256 and -1. |
| Q3 | What is the objective state enum? | Display, complete, re-display and save. |
| Q4 | Does the target list include every displayed objective or only the active quest? | The compass with two active quests. |
| Q5 | What is the dialogue match order with previous-topic, say-once and random state? | The spoken line in each combination. |
| Q6 | Is Say Once per info or per actor? | Who can say it after actor A and actor B. |
| Q7 | Is Say Once a Day game time or real time? | The line at 0, 11 and 13 game hours. |
| Q8 | Does conversation history survive a save? | The available lines after a mid-conversation save. |
| Q9 | Is the random stack seeded and reproducible? | The pick after reload. |
| Q10 | Do speech challenges use one roll or two? | The success distribution at fixed skill. |
| Q11 | Which camera target wins in a multi-actor conversation? | The camera and look target. |
| Q12 | Do `fDlg` values mean degrees, radians or a fraction? | Camera motion at a known value. |
| Q13 | Which challenge hooks are event-driven and which poll? | Progress after each hook source. |
| Q14 | Where should a local achievement store live? | A store that survives reload and does not enter the save unless chosen. |
| Q15 | Does console use disable achievements? | The award state after a console command and a reload. |

#### Acceptance layers and tolerances

| Layer | Lane | What must pass |
| --- | --- | --- |
| L2 | `exact` | Stage, objective, condition, challenge and achievement state at fixed input. |
| L3 | `exact` for event order, `bounded` for timing | Dialogue choice, result fragment effects, stage recursion, conversation state. |
| L4 | `bounded` | Dialogue camera, subtitles and voice onset. |
| L5 | `bounded` | Every quest, stage, ending and DLC path. Random dialogue is `statistical`. |

### Phase 14: UI, input and audio

#### Goal

Implement the shipped XML interface, every menu and HUD surface, the input pipeline and the full audio path.

#### Toward the end product

This phase delivers the interface, input and audio: every shipped menu, the HUD, controls and the full sound path. It is what makes the engine usable as a game rather than a simulation.

#### Depends on

P8, P11, P12, P13. XML and audio decoders may start after P6.

#### Subsystem specifications

- XML tile model, menu classes, stack, pause gates, HUD, Pip-Boy, menus, minigames, notifications and input: [UI and input](ui-input.md).
- Audio manager, buses, attenuation, loops, impacts, regions, media sets, voice, lip and radio: [Audio](audio.md).
- UI XML, fonts and audio asset inventory: [Formats and DLC](formats-dlc.md#ui-xml-and-atlas-index), [Formats and DLC](formats-dlc.md#voice-sound-and-music).
- Font slots and language coverage: [Settings and localisation](settings-localisation.md#34-fonts).
- Image and audio acceptance: [Acceptance](acceptance.md#images), [Acceptance](acceptance.md#audio).
- Dialogue timing: [Quests and dialogue](quests-dialogue.md#dialogue-model).

#### Deliverables

- A lenient XML parser and tile engine for `menu`, `rect`, `image`, `text`, `nif`, `radial`, `hotrect`, `include`, `template` and the shipped trait and operator set.
- The 84-slot class range, the implemented classes, the ten-entry menu stack, the main-four virtual top and the console rotation.
- The per-menu pause set, `menufade` and `DisablePlayerControls` integration.
- HUD parts, reticle, compass, activation prompt, rollover text and the per-mode visibility masks.
- Pip-Boy opening, three sections, tabs, item actions and hotkeys.
- Every shipped menu: inventory, stats, map, barter, container, repair, vendor repair, recipe, item mod, quantity, book, message, tutorial, wait, level-up, trait, surgery, reputation, select, character creation, race and sex, SPECIAL book, Love Tester, companion wheel, VATS, terminal, hacking, lockpick, dialogue, text edit, blackjack, roulette, slots and Caravan.
- Notifications: corner queue, quest-added, skill and perk, XP and level-up.
- Input: keyboard, mouse, DirectInput scancodes, bindings, repeats, deadzones, Xbox controller, hot-plug, rumble and prompts.
- Audio manager with six buses, per-bus secondary gain, priority, cache and eviction.
- Sound records, attenuation curve, 2D and 3D, loops, time windows, dialogue distance, impacts and the collision throttle.
- Region and acoustic-space loops, weather and placed emitters.
- Media sets, music, radio stations, signal strength, static and receivers.
- Voice path, voice type, pairing, missing voice, LIP decode, viseme playback and conversation timing.
- Audio and UI snapshot/presentation hooks.

#### User-testable slice

The user plays:

- Open and close every menu from the shipped catalogue. The pause behaviour, stack order, focus and input match.
- Open the Pip-Boy. The opening animation, three sections, tabs, item actions, repair, mods and hotkeys match.
- Use a terminal, hack it, pick a lock and play one hand of Caravan.
- Create a character and level up. The pages, order, skill points and perk requirements match.
- Take damage, cripple a limb and complete a quest. The HUD, messages and notifications match.
- Use keyboard and mouse, then an Xbox controller. Bindings, prompts, deadzones and menu navigation match.
- Play one sound through `PlaySound`, one dialogue line and one radio song. Each bus responds to its slider.
- Stand at a fixed distance from an emitter. Gain at the five curve points matches.
- Fill the audio cache and play a high-priority impact. The evicted set matches.
- Walk through a region with a loop, then through a door into an interior. Region and acoustic loops behave.
- Play a voice line with and without a LIP. Subtitle and viseme timing match.
- Walk from a radio station's centre to beyond its radius. Signal, static and cutoff match.

#### Exit checklist

- [ ] Every shipped XML file parses, including the deliberately malformed cases.
- [ ] Every shipped menu opens and accepts input.
- [ ] The per-menu pause set and menu stack are settled.
- [ ] The HUD masks and transitions match.
- [ ] All minigames match their rules and presentation.
- [ ] Character creation and level-up match.
- [ ] Keyboard, mouse and Xbox paths share one semantic action layer.
- [ ] Six buses, gain, priority and eviction match.
- [ ] Attenuation, loops, time windows and 2D/3D match.
- [ ] Region, acoustic, weather, media and radio behaviour match.
- [ ] Voice, LIP and conversation timing match.
- [ ] Every audio and UI known difference is owned and expiring.

#### Oracle probes

| Probe | Question | Expected observation |
| --- | --- | --- |
| U1 | Which menus pause the world? | The clock across each menu. |
| U2 | Is the menu stack ten entries, and what happens on overflow? | The stack after eleven pushes. |
| U3 | Does the console pause the world? | The clock with the console open and a running actor. |
| U4 | Which class owns the title, pause and settings pages? | The menu class that updates and accepts input. |
| U5 | What are the HUD masks for modes 10-12? | Visible parts in each mode. |
| U6 | Is the menu deadzone radial or per-axis? | Stick response near the deadzone. |
| U7 | Which byte of a control line is mouse and which is pad? | One remap and its effect. |
| U8 | What are the default bindings before a user change? | The shipped defaults on a clean profile. |
| U9 | Are there seven or eight assignable hotkeys? | The assignable slot count and commit point. |
| U10 | Does `menufade` block update and script `MenuMode`? | A script block during a fade. |
| U11 | How are hacking words, brackets and duds generated? | The generated set and rewards. |
| U12 | Is the corner queue FIFO, and does it coalesce? | Two rapid pickups in order. |
| U13 | Which page owns the character name, and what is the page order? | The creation sequence. |
| U14 | Does level-up write skill points before perk requirements? | The available perks after a skill increase and Back. |
| AU1 | Which bus does each request use? | The slider that changes each cue. |
| AU2 | How is the attenuation curve sampled? | Gain at five distances. |
| AU3 | Which cues are evicted first? | The stopped handles after a cache fill. |
| AU4 | How do loop, fast envelope and slow envelope stop? | The release of each. |
| AU5 | What is the time-window byte conversion? | Fade at dusk and dawn for 21:00-06:00. |
| AU6 | How do 2D, 2D radius and 3D differ? | Position and gain for one stereo file. |
| AU7 | What does a region one-shot sound do? | Start, fade, position and stop at 100 and 10 percent. |
| AU8 | Does the vanilla acoustic-space bug reproduce? | Loop and reverb in an interior. |
| AU9 | Which `IPCT` and sound does each material choose? | The twelve material impacts. |
| AU10 | What is the impact throttle window? | Two hits inside 100 ms and one after 300 ms. |
| AU11 | What is the radio signal and static curve? | Signal at sampled distances. |
| AU12 | How does a radio conversation generate? | Line and song transitions with continuous broadcast. |
| AU13 | How are voice files paired to infos? | The path, stem and LIP presence for a full archive join. |
| AU14 | What is the line timing with and without LIP? | Subtitle clear and next-line delay. |
| AU15 | How does a media set move from battle to explore? | Intro, loop, outro, fade and recovery. |

#### Acceptance layers and tolerances

| Layer | Lane | What must pass |
| --- | --- | --- |
| L3 | `exact` for input events, `bounded` for timing | Menu actions, focus, stack order and input mapping. |
| L4 | Image tiers | Menu and HUD frames at the `perceptual` tier; deterministic fixtures at `pixel`. |
| L4 | Audio `bounded` | Cue identity and order exact; onset within 20 ms, duration within 2 percent, gain within 0.5 dB, envelope correlation at least 0.98, spectral centroid within 5 percent. |
| L5 | `bounded` | Menu and audio behaviour across a playthrough. |

### Phase 15: Save, load, platform and performance

#### Goal

Deliver the own-format save, prove load equivalence, and close the platform envelope, controller path, diagnostics and performance budgets.

#### Toward the end product

This phase makes play continuous and shippable: own-format saves with load equivalence, the platform envelope, controllers, diagnostics and performance budgets.

#### Depends on

P11-P14.

#### Subsystem specifications

- `.ofsave` container, state model, identity, slots, atomic writes, migration and equivalence: [Save model](save-model.md), [ADR 0010](../adr/0010-own-format-save.md).
- Platform envelope, hardware tiers, frame and memory budgets, display, controllers, crash handling and 64-bit limits: [Platform and performance](platform.md), [ADR 0011](../adr/0011-platform-contract.md).
- Every state owner links its save-visible fields from its parity page.
- Acceptance release gates and evidence: [Acceptance](acceptance.md#regression-and-gates).

#### Deliverables

- Header, chunk directory, footer, zlib chunks, CRC-32, SHA-256 and bounded decoding.
- `FormKey`, `RuntimeId`, `RefKey` and `StackId`, with origin-plugin identity and load-order remap.
- Chunk payloads: `META`, `LOAD`, `THMB`, `GLOB`, `PLAY`, `INV`, `QST`, `DLG`, `PROG`, `SCR`, `REFS`, `ACTR`, `WORLD`.
- One snapshot and restore implementation per subsystem, owned by that subsystem.
- Load plan, missing-content policy, validation, atomic world swap and rollback.
- Slot manager: manual, quick, auto, system and forced, with backups and fsync.
- Save and load menus with metadata and thumbnail.
- Schema migration chain and fixtures for every released schema.
- Differential harness: opaque retail save, state transplant, cross-process, save-list presentation and format conformance.
- `doctor` platform report and refusal on unsupported hardware.
- Controller implementation through `bevy_gilrs`, one semantic action layer and Player 1 rules.
- Crash report, minidump policy, log redaction, exit codes and retention.
- Performance harness with p50, p95, p99, 1 percent low, working set, commit, VRAM and load times.

#### User-testable slice

The user runs the save and platform matrix:

- New character, quest mid-flight, dialogue and challenge, inventory detail, actor mid-state, cell reset, world state and script state. Each save and load produces the same canonical state.
- Quit and relaunch between save and load. The state reaches disk.
- Reorder the same plugins. Every `FormKey` resolves; the compile indices change.
- Remove an add-on. Required owners block with a clear error; optional keys warn and drop.
- Flip a chunk byte and truncate the footer. The load rejects without touching the live world.
- Load each schema fixture and re-save. The canonical state is equal.
- Use manual, quick, auto, system and forced saves. Slots, overwrite, backup and triggers match.
- Open the load list. Name, level, location, playtime format and preview match.
- Run `doctor` on the minimum tier. Unsupported hardware is refused with a reason.
- Use an Xbox controller. Movement, menus, prompts, rumble and hot-plug match.
- Run the performance report. The minimum tier meets its frame, memory and load budgets.

#### Exit checklist

- [ ] The save policy conflicts are resolved, including unknown chunks and oracle `.fos` policy.
- [ ] Every state owner implements and tests snapshot and restore.
- [ ] Form identity survives reorder, add, remove and rename.
- [ ] Runtime IDs are never reused.
- [ ] Missing content follows the chosen policy.
- [ ] Atomic write, backup and corruption handling pass.
- [ ] Migration preserves every gameplay-visible fact or fails with a named gap.
- [ ] The differential harness proves equivalence without reading `.fos`.
- [ ] Platform envelope, controller, crash and log contracts pass.
- [ ] Minimum-tier performance passes on release builds.
- [ ] No absolute path or user data appears in a save, log or report.

#### Oracle probes

| Probe | Question | Expected observation |
| --- | --- | --- |
| SV1 | Does velocity or mover state survive a mid-air save? | The resume position and velocity. |
| SV2 | Does a conversation survive a mid-dialogue save? | The line, history and camera after load. |
| SV3 | Do FaceGen expression and morph weights survive? | The neutral face and active expression after load. |
| SV4 | Does first-person rig state survive? | Camera mode, iron-sight blend and recoil after load. |
| SV5 | Do pending script events survive? | The one-shot action after load. |
| SV6 | Does playtime advance in menus and the console? | The persisted playtime after a fixed wait. |
| SV7 | Where is the oracle's save barrier? | The state at a save taken mid-action. |
| SV8 | Does an autosave wait for a menu close? | The file and the menu state. |
| SV9 | What does the oracle do with missing content? | The report and the dropped keys. |
| SV10 | Is the oracle allowed to write its own save? | The approved policy and the evidence lane. |
| SV11 | Which schema migrations are required before release? | The fixture set and the migration chain. |
| PL1 | Do the frame, memory and load budgets pass on the minimum tier? | The measured p50, p95, p99, working set, VRAM and load times. |
| PL2 | What are the controller deadzones and response curves? | The measured response at fixed stick positions. |
| PL3 | Does the crash and log policy keep data local? | A crash report with no retail path or user name. |
| PL4 | Is `enhanced-determinism` ever enabled? | The decision and its performance cost. |

#### Acceptance layers and tolerances

| Layer | Lane | What must pass |
| --- | --- | --- |
| L1 | `exact` at rest | State before save and after load, after normalisation. |
| L2 | `bounded` | Simulated state that resumes mid-motion. |
| L3 | `exact` for identity and event order | Reorder, missing content and runtime IDs. |
| L4 | `structural` or `perceptual` | Thumbnail and save-list presentation. |
| Release | exact gate | No regression, all known differences closed or accepted with expiry, evidence archived. |

### Phase 16: Full content, DLC and languages

#### Goal

Prove every official plugin, add-on, asset and PC language against the same rules, and close the content and localization matrix.

#### Toward the end product

This phase proves the complete retail product: every official plugin, add-on, asset and PC language against the same rules. It closes the content and localisation matrix rather than sampling it.

#### Depends on

P5-P15.

#### Subsystem specifications

- Official content set, archives, load order and DLC mounting: [Formats and DLC](formats-dlc.md).
- Content counts and verification matrix: [Content inventory](content-inventory.md).
- Shipped languages, encodings, fonts, voice and language plugins: [Settings and localisation](settings-localisation.md#3-localisation-surface).
- Every subsystem page owns its content-specific rules.
- Acceptance coverage: [Acceptance](acceptance.md#regression-and-gates).

#### Deliverables

- All ten official plugins and their archives mounted and compiled.
- Every cell, worldspace, reference, quest, dialogue topic, info, script, item, actor, perk, challenge, recipe and leveled list in the content denominator.
- Every DLC quest chain, ending, worldspace and asset.
- Localized masters, `_lang.esp` files and string tables for English, French, German, Italian, Spanish, Czech, Polish and Russian.
- Per-language codepage selection and raw-byte preservation.
- Font slot resolution, glyph coverage and a recorded fallback for missing glyphs.
- Voice archives, subtitles, LIP files and language-specific media.
- The language matrix and the DLC matrix with pass, fail and uncovered items.
- A full content coverage report and a list of excluded test, holder and LOD-only content.

#### User-testable slice

The user:

- Loads the base game and each of the six add-on groups. The four pre-order packs load as separate plugins; Courier's Stash is the bundle of those packs, not a plugin of its own.
- Completes one quest chain per story add-on and one Gun Runners' Arsenal challenge.
- Uses one item from each pre-order pack.
- Loads a save made with one add-on and opens it with another add-on added, then removed.
- Switches the language to each of the eight PC languages and checks the interface, subtitles, fonts and voice.
- Loads a localized master and a language plugin for each distribution pattern.
- Completes one quest with a localized string table and one with inline strings.
- Checks a Cyrillic, Central European and Western European font at the same UI screen.
- Plays a voice line and a LIP file in each language that ships voice.

Expected behaviour: every content unit resolves; every quest and dialogue checkpoint matches; every language displays and speaks the same content as the oracle; a missing language asset is a known difference, not a silent fallback.

#### Exit checklist

- [ ] All ten plugins and every content archive are in the canonical run.
- [ ] Every record signature and subrecord variant in the DLCs is covered.
- [ ] Every playable worldspace and cell is classified.
- [ ] Every DLC quest, ending and challenge passes its checkpoint.
- [ ] Every pre-order pack item and Courier's Stash interaction passes.
- [ ] Every PC language passes the UI, subtitle, font and voice matrix.
- [ ] Localized masters and `_lang.esp` files both work.
- [ ] String tables, inline strings and codepage fallback are tested.
- [ ] Missing voice, font and glyph cases are recorded.
- [ ] The coverage report lists every uncovered item.

#### Oracle probes

| Probe | Question | Expected observation |
| --- | --- | --- |
| DL1 | Which packaging is canonical for each add-on and storefront? | The plugin and archive set, including Ultimate Edition. |
| DL2 | Does any packaging ship a separate Courier's Stash plugin? | The plugin and archive list. |
| DL3 | Does a localized master use string tables or inline strings? | The flag and table presence. |
| DL4 | Where is `_lang.esp` placed, and is it force-loaded? | The compiled order and activation state. |
| DL5 | Which codepage decodes each language? | Text that matches the in-game display. |
| DL6 | Which font files cover which glyphs? | The rendered glyph set per language. |
| DL7 | Which languages ship voice, and which are text-only? | The voice archive and subtitle matrix. |
| DL8 | Is console-only Japanese data in scope? | The user decision and the data set. |
| DL9 | Which interface strings come from GMSTs, interface files or textures? | A localized-versus-English diff. |
| DL10 | Which storefront variants are supported? | The folder and executable differences. |

#### Acceptance layers and tolerances

| Layer | Lane | What must pass |
| --- | --- | --- |
| L0 | `exact` | Every plugin, archive, record, FormID and asset hash. |
| L1 | `exact` at rest | Every cell, reference, terrain and marker in scope. |
| L2 | `exact` or `bounded` | Every rule and formula for every content set. |
| L3 | `exact` for order, `bounded` for timing | Every interaction type and script block. |
| L4 | Image and audio tiers | Every material, weather, time bucket, sound category and language. |
| L5 | `bounded` or `statistical` | Every quest, stage, ending and DLC path. |

### Phase 17: Hardening and release

#### Goal

Close every open gate, prove the release coverage claim, meet the minimum-tier budgets and ship a reproducible Linux and Windows release.

#### Toward the end product

This phase closes the remaining gates, proves the release coverage claim, meets the budgets and produces reproducible Linux and Windows releases. It is the step from a working engine to a shipped open-source implementation.

#### Depends on

P16.

#### Subsystem specifications

- Acceptance gates, evidence and coverage: [Acceptance](acceptance.md#regression-and-gates).
- Platform release gates: [Platform and performance](platform.md#verification-and-release-gates), [ADR 0011](../adr/0011-platform-contract.md).
- Known differences and risk: this page.
- Clean-room provenance: [the parity README](README.md).

#### Deliverables

- Full L0-L5 coverage report with pass rate, open known differences, unstable checks and uncovered items.
- Minimum-tier and reference-tier performance reports for Linux and Windows release builds.
- Closed or accepted known-difference ledger, with an owner and an expiry beyond release.
- Crash, log, minidump and exit-code verification.
- Reproducible build and evidence archive for the release candidate.
- A final provenance audit: no copied code, identifiers, comments, structure, assets or paths.
- Release artifacts for Linux x86_64 and Windows x86_64.
- A final user acceptance run.

#### User-testable slice

The user receives a release candidate and:

- Completes the full L5 matrix for the base game and every add-on.
- Runs the minimum-tier and reference-tier performance scenes.
- Checks every language.
- Opens and closes every menu and minigame.
- Saves and loads across process restarts.
- Runs the save corruption and missing-content cases.
- Confirms that no retail file, path or asset is in the repository.
- Confirms that no known difference is unowned or expired.

#### Exit checklist

- [ ] L0 covers every shipped plugin, archive and record type with zero unexplained errors.
- [ ] L1 covers every cell in the release scope.
- [ ] L2 covers every base-game and DLC rule in scope.
- [ ] L3 covers every activation type, lock, container, door, trigger and script block.
- [ ] L4 covers every material, weather, time bucket, sound category and language.
- [ ] L5 covers every quest, stage, ending and DLC path.
- [ ] The minimum tier meets its frame, memory and load budgets.
- [ ] Every known difference is closed or accepted with an expiry beyond release.
- [ ] Every acceptance result has reproducible evidence.
- [ ] The clean-room audit passes.
- [ ] The user approves the release candidate.

#### Oracle probes

Phase 17 runs no new exploratory probes by default. It re-runs the calibrated scenario set and the private holdouts. A new probe is allowed only to classify a failure; it does not become a new expected value without the normal oracle process.

#### Acceptance layers and tolerances

The release gate is [Acceptance](acceptance.md#regression-and-gates): no regressions, no new known differences, all blocking scenarios pass, all known differences closed or accepted with an expiry beyond release, and a reproducible evidence set archived.

## 4. First implementation phase tickets

Phase 5 is broken into ordered tickets. Each ticket is small enough to review and has an exit test that fails before the work and passes after it.

| Ticket | Scope | Depends on | Exit test |
| --- | --- | --- | --- |
| P5-T1 | Parity schemas: manifest, state, event, tolerances and known-differences. | none | A synthetic candidate with one changed field, one extra event and one missing lane is rejected or fails the comparator. |
| P5-T2 | Evidence store and run record: relative paths, hashes, oracle and candidate sides, private-store split. | P5-T1 | One run writes a manifest, hashes and no absolute path; a rerun with the same inputs is identical. |
| P5-T3 | Canonical plugin dump and the second independent reader. | P5-T1 | The two dumps are equal for one plugin, then for all ten. A one-byte mutation is detected. |
| P5-T4 | Complete signature coverage and subrecord preservation. | P5-T3 | All 107 signatures parse; unknown subrecords are preserved and counted; truncation is a typed error. |
| P5-T5 | FormID, master and load-order resolution. | P5-T4 | The winner map matches the independent reader for all ten plugins and for one reorder. |
| P5-T6 | Pre-order pack and Gun Runners' Arsenal exception rules. | P5-T5 | Every exception record resolves to the documented owner; the rule is in a test, not a special case in a comparator. |
| P5-T7 | Content fingerprint and `openfnv data-audit` v2. | P5-T3, P5-T5 | The audit reports the canonical plugin, signature, record and archive counts and a deterministic fingerprint. |
| P5-T8 | L0 parity runner and negative controls. | P5-T2, P5-T7 | Base plus add-ons pass L0; the negative control fails; the harness refuses a scenario with no oracle class. |
| P5-T9 | Bounded traversal and memory check. | P5-T3 | A full canonical walk stays inside the declared data-core budget and allocates no unbounded buffer. |
| P5-T10 | Phase report and gate package. | P5-T1-P5-T9 | The report lists every open L0 decision, every probe result and a copy-ready user checklist. |

## 5. Decision and gate register

### How to read the register

- `Settled` means an ADR or an approved decision already fixes the answer.
- `Phase` means the phase that must settle the decision before its gate.
- `Probe` means an oracle probe named in the phase specification.
- `Blocked` means a genuine blocker: the phase can build around it, but cannot claim its gate.
- `Deferred` means the decision is an extension or is outside the parity claim.

Every decision from a parity page's open-decision, open-question or maintainer-decision section appears below. A question that has no answer is not marked settled.

### Decision gates

Rows marked settled no longer block. Their phase gates still apply.

| ID | Blocking decision | Why it blocks | Settling action | Phase |
| --- | --- | --- | --- | --- |
| B1 | Canonical oracle build, storefront, patch, locale and DLC set. | Every L0-L5 claim is relative to a named oracle. | **Settled (ADR 0012):** 1.4.0.525, English, ten masters, 22 archive files and a recorded order; D2 confirms the runtime order. | P5 |
| B2 | Load-order and activation authority, including `.nam` and `sTestFile`. | The compiled order decides FormIDs and override winners. | **Partly settled (ADR 0012):** order recorded; D3 still probes `.nam`/`sTestFile` activation. | P5 |
| B3 | BSA v104 folder offset and archive priority, including `Update.bsa`. | Archive traversal and asset precedence depend on it. | D8, D9, S7. | P5-P6 |
| B4 | Record-schema source and localized string-table path. | The parser and the localization matrix depend on it. | D7, D10, DL3. | P5, P16 |
| B5 | GMST default source and string ownership. | Every UI label and many rules depend on it. | **Settled (ADR 0012):** GECK table primary, canonical GMST IDs, `s*` strings from the player's install; executable fallback. | P6 |
| B6 | RNG algorithm, seed and stream identity. | Exact combat, loot, AI and dialogue outcomes depend on it. | Runtime probes and an approved lane policy. | P9-P12 |
| B7 | Physics rate, world scale and layer representation. | Character, collision and every normalized tolerance depend on them. | PH1-PH3 and an ADR-level choice. | P9 |
| B8 | Character limits, gravity, jump and water model. | Movement parity cannot be claimed without them. | PH1-PH6. | P9 |
| B9 | SpeedTree and shader-package strategy. | Visual parity and the release claim depend on them. | **Settled (ADR 0012):** own shaders and substitutes, measured against L4. | P8 |
| B10 | Bink intro strategy. | The only shipped movie is either decoded or a known difference. | **Settled (ADR 0012):** `infinitier_bik_decoder` behind our own movie boundary, no licensed runtime, no known-difference exception. | P8 |
| B11 | FNT, LIP and UI XML reader strategy. | Every menu, subtitle and localization surface depends on them. | U1, AU13, DL6 and an approved reader plan. | P14, P16 |
| B12 | Dialogue match order, say-once and challenge hooks. | Quest and dialogue parity cannot be claimed without them. | Q5-Q10, Q13. | P13 |
| B13 | Per-menu pause set, menu stack and console pause. | UI and simulation timing depend on them. | U1-U3. | P14 |
| B14 | Save policy conflicts and oracle `.fos` policy. | The save design and evidence lane depend on them. | **Settled (ADR 0010):** own format; retail `.fos` is opaque and never opened by OpenFNV. | P15 |
| B15 | Platform envelope and minimum tier approval. | The release gate and every budget depend on them. | **Settled (ADR 0011):** envelope approved; release measurements remain. | P15, P17 |
| B16 | Language scope and Japanese decision. | The content and localization matrices depend on it. | **Settled (ADR 0012):** eight PC languages; Japanese console data out unless supplied. | P16 |
| B17 | Substitute versus 1:1 for SpeedTree, FaceGen and custom shaders. | A substitute is a known difference, not parity. | **Settled (ADR 0012):** substitutes must pass the small L4 tolerance; no blanket exception. | P8, P17 |
| B18 | Audio canonical device, mix and LIP scope. | Audio acceptance cannot be calibrated without them. | AU1, AU13, AU14 and an approved capture setup. | P14 |

### Acceptance page

| ID | Decision | Status | Settles in |
| --- | --- | --- | --- |
| ACC-01 | Canonical retail build, locale and DLC set. | Blocked | P5 D1 |
| ACC-02 | Read-only in-process probe allowed and A/B proof. | Open | P5 harness policy, P17 review |
| ACC-03 | State transplant coverage for L5. | Open | P15 SV1-SV6 |
| ACC-04 | Renderer features required for release and tonemap status. | Open | P8, P17 |
| ACC-05 | Audio cue-envelope versus sample-level, device and mix. | Blocked | P14 AU1, P17 |
| ACC-06 | Private evidence store location, access and retention. | Open | P5 evidence policy |
| ACC-07 | Release coverage thresholds per layer and DLC. | Open | P17 |
| ACC-08 | RNG statistical or seed-injection. | Blocked | P9-P12 runtime probes |
| ACC-09 | Tolerance calibration and baseline ownership. | Open | P5, P17 |
| ACC-10 | CI versus oracle-host scenarios and maximum runtime. | Open | P5 harness policy |

### Settings and localisation page

| ID | Decision | Status | Settles in |
| --- | --- | --- | --- |
| SET-01 | Typed TOML coverage of original options. | Open | P6 |
| SET-02 | Config home: extend `openfnv.toml` or split. | Open | P6 |
| SET-03 | GMST defaults source and string ownership. | Blocked | P6 S10 |
| SET-04 | Encoding policy: decode at boundary or keep raw. | Open | P6 S8 |
| SET-05 | Language scope, including Japanese. | Blocked | P16 DL8 |
| SET-06 | Japanese encoding. | Deferred | P16 if in scope |
| SET-07 | Console and script INI functions. | Open | P6 S12 |
| SET-08 | Launcher parity. | Open: proposal is no launcher parity; not approved | P6 |
| SET-09 | Plugin activation import and timestamp order. | Blocked | P5 D2, D3, P6 S9 |
| SET-10 | Auto-detect and place `_lang.esp`. | Open | P6 S5 |
| SET-11 | Read original `.fnt` or use an own font system. | Blocked | P14 U4, DL6 |
| SET-12 | Glyph fallback policy. | Open | P14 DL6 |
| SET-13 | Original Ogg and `.lip`, or synthesized lips. | Blocked | P14 AU13, AU14 |
| SET-14 | Interface strings outside data. | Open | P16 DL9 |
| SET-15 | Store variants. | Deferred | P16 DL10 |
| SET-16 | Steam Cloud. | Deferred | outside parity |

### Settings open hypotheses

| ID | Hypothesis | Status | Settles in |
| --- | --- | --- | --- |
| SET-H01 | The engine never reads the template or preset INIs. | Open | P6 S1 |
| SET-H02 | Which preset maps to Ultra and what it rewrites. | Open | P6 S1 |
| SET-H03 | The running game does not read the install registry value. | Open | P6 S11 |
| SET-H04 | Which launch paths rewrite the INIs and cloud behaviour. | Open | P6 S1 |
| SET-H05 | Case-insensitive lookup and duplicate-key winner. | Open | P6 S1 |
| SET-H06 | Numeric parse failure mode. | Open | P6 S1 |
| SET-H07 | `bUseMyGamesDirectory` default and semantics. | Open | P6 S1 |
| SET-H08 | Mapping of the decompilation's settings collections to files. | Open | P6 S1 |
| SET-H09 | The English ESM holds only part of the GMST set. | Blocked | P6 S10 |
| SET-H10 | GMST lookup by editor ID and override winner. | Open | P6 S10 |
| SET-H11 | INI and GMST name collisions sharing storage. | Open | P6 S10 |
| SET-H12 | Per-row voice availability for Czech and Polish. | Open | P16 DL7 |
| SET-H13 | Exact `sLanguage` enum, case and fallback. | Open | P6 S4 |
| SET-H14 | Whether a shipped install uses string tables. | Open | P5 D7, P16 DL3 |
| SET-H15 | Interface string source. | Open | P16 DL9 |
| SET-H16 | Font slot usage beyond console and debug. | Open | P14 U4 |
| SET-H17 | `.nam` for each `_lang.esp`. | Open | P6 S5 |
| SET-H18 | Epic and Microsoft Store settings behaviour. | Deferred | P16 DL10 |

### Formats and DLC page

| ID | Decision | Status | Settles in |
| --- | --- | --- | --- |
| FMT-01 | Canonical retail set. | Blocked | P5 D1 |
| FMT-02 | Archive list authority and `Update.bsa` mounting. | Blocked | P5 D9, P6 S7 |
| FMT-03 | `.nam` runtime activation. | Blocked | P5 D3, P6 S5 |
| FMT-04 | Load-order input: timestamps or explicit order. | Blocked | P5 D2, P6 S9 |
| FMT-05 | Missing-master policy. | Open | P5 D4 |
| FMT-06 | Out-of-range FormID index in Gun Runners' Arsenal. | Blocked | P5 D6 |
| FMT-07 | SpeedTree strategy. | Blocked | P8 R15, P17 B17 |
| FMT-08 | Shader strategy. | Blocked | P8 R2, R20, P17 B17 |
| FMT-09 | Bink strategy. | Blocked | P8 B10 |
| FMT-10 | Priority of undocumented formats. | Blocked | P14, P16 B11 |
| FMT-11 | Localized content in scope. | Blocked | P16 DL3, DL4 |
| FMT-12 | Record-schema source and disagreements. | Blocked | P5 D10 |
| FMT-13 | BSA v104 folder offset. | Blocked | P5 D8 |

### Content inventory page

| ID | Decision | Status | Settles in |
| --- | --- | --- | --- |
| CNT-01 | Canonical build, storefront, patch and locale. | Blocked | P5 D1 |
| CNT-02 | Canonical load order for unique counts and oracle runs. | Blocked | P5 D2 |
| CNT-03 | Separate Courier's Stash plugin or archive. | Open | P16 DL2 |
| CNT-04 | Playable worldspaces and cells. | Open | P7 W14, P16 |
| CNT-05 | Script unit definition. | Open | P10 coverage report |
| CNT-06 | Dialogue unit definition. | Open | P13 coverage report |
| CNT-07 | Leveled-list draw exact or statistical. | Open | P12 IT11 |
| CNT-08 | Audio acceptance scope. | Blocked | P14 AU1 |
| CNT-09 | UI coverage by menu or flow. | Open | P14 U1-U14 |
| CNT-10 | Asset coverage listing or decoded. | Open | P6, P16 |
| CNT-11 | Add-on scope by storefront and edition. | Open | P16 DL1 |
| CNT-12 | Release coverage thresholds. | Open | P17 |

### Runtime page

| ID | Open question | Status | Settles in |
| --- | --- | --- | --- |
| RUN-Q01 | `iFPSClamp` to timer clamp mapping. | Open | P6 S1, P9 |
| RUN-Q02 | Hidden RNG seed path. | Blocked | P9-P12 |
| RUN-Q03 | Which generator each consumer uses. | Blocked | P9-P12 |
| RUN-Q04 | Menu and console flag coverage versus `MenuMode`. | Open | P14 U1-U3 |
| RUN-Q05 | EndFrame and DisplayFrame on offscreen and device-lost paths. | Open | P8, P15 PL3 |
| RUN-Q06 | Game-hour thresholds versus timescale and sleep. | Open | P7 W3, P11 AC3 |
| RUN-Q07 | 32-bit float rounding differences. | Open | P9, P15 PL4 |

### World page

| ID | Open question | Status | Settles in |
| --- | --- | --- | --- |
| WLD-Q01 | Which cell states are observable. | Open | P7 W14 |
| WLD-Q02 | Loading-area message during normal walking. | Open | P7 W15 |
| WLD-Q03 | The 4096-unit re-centre hysteresis. | Open | P7 W1 |
| WLD-Q04 | `uGridsToLoad` odd and minimum correction. | Open | P7 W1 |
| WLD-Q05 | `iHoursToRespawnCell` also gates the change-record purge. | Open | P7 W3 |
| WLD-Q06 | Which base forms set visible-distant. | Open | P7 W5 |
| WLD-Q07 | `.dlodsettings` field order. | Open | P7 W16 |
| WLD-Q08 | Block load distances as a two-ring pair. | Open | P7 W10 |
| WLD-Q09 | Tree LOD level and cache size. | Open | P7 W10, P8 R15 |
| WLD-Q10 | Water height precedence on overlap. | Open | P7 W17 |
| WLD-Q11 | Day, night and underwater water substitution. | Open | P7 W18 |
| WLD-Q12 | Climate boundary byte to hour conversion. | Open | P7 W18 |
| WLD-Q13 | Weather volatility and transition constants. | Open | P7 W8, W9 |
| WLD-Q14 | Weather classification read for audio. | Open | P7 W8, P14 AU7 |
| WLD-Q15 | Image-space transition curve and duration. | Open | P7 W12 |
| WLD-Q16 | Region weight sampling and pass counter. | Open | P7 W19 |
| WLD-Q17 | Terrain texture tiling versus `fLandTextureTilingMult`. | Blocked | P7 W13, P8 R20 |

### Rendering page

| ID | Open question | Status | Settles in |
| --- | --- | --- | --- |
| REN-Q01 | Canonical GPU and shader package. | Blocked | P8 R2 |
| REN-Q02 | World draw order. | Open | P8 R20 |
| REN-Q03 | Shadow atlas or per-actor map, projection and filter. | Open | P8 R1, R22 |
| REN-Q04 | Actor-only shadow reading. | Open | P8 R1 |
| REN-Q05 | Alpha sort key and tie-break. | Open | P8 R3 |
| REN-Q06 | Which NIF blocks render, legacy path and specular. | Open | P8 R5, R6 |
| REN-Q07 | Per-pixel versus vertex lighting. | Open | P8 R20 |
| REN-Q08 | HDR, bloom and gamma chain. | Open | P8 R17, R21 |
| REN-Q09 | `IMAD` modifier composition. | Open | P8 R13 |
| REN-Q10 | Water reflection method and targets. | Open | P8 R10, R11 |
| REN-Q11 | Sky dome geometry and cloud layers. | Open | P8 R12 |
| REN-Q12 | `fFadeInTime` units and fade curve. | Open | P8 R23 |
| REN-Q13 | `iShadowMode` shader permutation. | Open | P8 R22 |
| REN-Q14 | SpeedTree strategy. | Blocked | P8 R15, P17 B17 |
| REN-Q15 | FaceGen runtime or baked. | Blocked | P8 R16, P17 B17 |
| REN-Q16 | Particle simulation and RNG. | Open | P8 R25, P9 |
| REN-Q17 | Decal depth bias and Z prepass. | Open | P8 R7, R4 |
| REN-Q18 | First-person depth and shadows. | Open | P8 R24 |
| REN-Q19 | Grass path and `b30GrassVS`. | Open | P8 R19 |
| REN-Q20 | Canonical render settings where docs conflict. | Open | P6 S1, P8 |

### Physics page

| ID | Decision | Status | Settles in |
| --- | --- | --- | --- |
| PHY-01 | Fixed 60 Hz or original variable and substep. | Blocked | P9 PH17, ADR 0009 review |
| PHY-02 | Game units with `length_unit` or metres. | Blocked | P9, ADR 0009 review |
| PHY-03 | Layer representation. | Blocked | P9 PH16 |
| PHY-04 | Dynamic content scope for the first physics milestone. | Open | P9 |
| PHY-05 | Retail step, slope, keep and snap values. | Blocked | P9 PH1-PH4 |
| PHY-06 | Effective gravity and `fJumpHeightMin` conversion. | Blocked | P9 |
| PHY-07 | Actor swim model and submerged test. | Blocked | P9 PH5 |
| PHY-08 | Prop buoyancy and drag. | Open | P9 PH6 |
| PHY-09 | Projectile impact point or hit-miss target. | Open | P9 PH7, PH8 |
| PHY-10 | Explosion impulse and damage model. | Open | P9 PH9, PH10 |
| PHY-11 | Ragdoll fidelity target. | Open | P9 PH14 |
| PHY-12 | `.rdt` template behaviour. | Open | P9 PH14 |
| PHY-13 | Sleep and wake observability. | Open | P9 PH15 |
| PHY-14 | `enhanced-determinism` policy. | Open | P9, P15 PL4 |

### Actors and animation page

| ID | Open question | Status | Settles in |
| --- | --- | --- | --- |
| ACT-Q01 | Which state family persists for a non-player actor. | Open | P11 AC2, P15 |
| ACT-Q02 | Dead flag versus life state and `OnDeath` timing. | Open | P11 AC1 |
| ACT-Q03 | Actor-value clamp flags in `AVIF`. | Open | P11 AC2 |
| ACT-Q04 | Process-tier transition side effects. | Open | P11 AC3 |
| ACT-Q05 | Animation graph blend or last writer. | Open | P11 AC4 |
| ACT-Q06 | First-person rig animation while hidden. | Open | P11 AC6 |
| ACT-Q07 | KF fallback when a clip is missing. | Open | P11 AC7 |
| ACT-Q08 | Idle energy shared with sandbox. | Open | P11 AI6 |
| ACT-Q09 | Furniture marker numbering. | Open | P11 AC5 |
| ACT-Q10 | Which facial morph weights save. | Open | P11 AC9, AC12 |
| ACT-Q11 | Head-track slots saved per target. | Open | P11 AC10, P15 |
| ACT-Q12 | `.psa` role. | Open | P11 AC11 |
| ACT-Q13 | Do ragdoll templates apply. | Open | P11 AC11 |
| ACT-Q14 | Which death path sets each state. | Open | P11 AC1 |
| ACT-Q15 | Player first-person rig state in the save. | Open | P15 SV4 |

### AI and navmesh page

| ID | Decision | Status | Settles in |
| --- | --- | --- | --- |
| AI-01 | Package type mapping and type 11. | Open | P11 AI1 |
| AI-02 | Re-evaluation interval. | Open | P11 AI3 |
| AI-03 | Schedule semantics and save behaviour. | Open | P11 AI2 |
| AI-04 | Unloaded package execution. | Open | P11 AI3 |
| AI-05 | Middle-low membership. | Open | P11 AI3 |
| AI-06 | Run-once and script package layers. | Open | P11 AI4 |
| AI-07 | `NVCA` meaning. | Open | P11 AI11 |
| AI-08 | Undocumented triangle flags. | Open | P11 AI11 |
| AI-09 | Cross-cell routing source. | Open | P11 AI12 |
| AI-10 | Deleted and disabled navmeshes. | Open | P11 AI11 |
| AI-11 | Path cost weights. | Open | P11 AI13, AI16 |
| AI-12 | Door state machine. | Open | P11 AI14 |
| AI-13 | Fall and jump thresholds. | Open | P11 AI15 |
| AI-14 | Combat goals observable enough for parity. | Open | P11, P12 |
| AI-15 | Combat group strategy default. | Open | P11 AI15 |
| AI-16 | Social timers. | Open | P11 AI8 |
| AI-17 | Saved AI state. | Open | P15 |

### Combat page

| ID | Decision | Status | Settles in |
| --- | --- | --- | --- |
| CMB-01 | Damage order after DT. | Blocked | P12 CB1 |
| CMB-02 | Arm-condition penalty. | Blocked | P12 CB3 |
| CMB-03 | Location multiplier scope. | Open | P12 CB10 |
| CMB-04 | Critical and DR/DT order. | Open | P12 CB1, CB4 |
| CMB-05 | VATS hit chance formula. | Open | P12 CB6 |
| CMB-06 | VATS setting conflicts. | Open | P12 CB7 |
| CMB-07 | Sneak timing and per-projectile multiplier. | Open | P12 CB1 |
| CMB-08 | Burst critical rule. | Open | P12 CB4 |
| CMB-09 | Projectile hit event order. | Open | P12 CB15 |
| CMB-10 | Explosion falloff and orientation. | Open | P12 CB12, P9 PH9 |
| CMB-11 | Mine rules. | Open | P12 CB13 |
| CMB-12 | Dismemberment thresholds. | Open | P12 CB11 |
| CMB-13 | Active-effect stacking. | Open | P12 CB14 |
| CMB-14 | Magic resistance and rounding. | Open | P12 CB14 |
| CMB-15 | Shipped magic paths. | Open | P12 CB14 |
| CMB-16 | Difficulty scope. | Open | P12 CB16, CB17 |
| CMB-17 | Hardcore and combat interaction. | Open | P12 CB17 |
| CMB-18 | UI event order. | Open | P12 CB18 |
| CMB-19 | Spread degree conversion. | Open | P12 CB5 |
| CMB-20 | Elemental damage sources. | Open | P12 CB14 |

### Items page

| ID | Decision | Status | Settles in |
| --- | --- | --- | --- |
| ITM-01 | Stack identity tuple. | Blocked | P12 IT1 |
| ITM-02 | Save item delta base. | Open | P12 IT2 |
| ITM-03 | Absent versus default extras. | Open | P12 IT3 |
| ITM-04 | Ownership precedence. | Open | P12 IT4 |
| ITM-05 | Merchant Barter skill. | Open | P12 IT5 |
| ITM-06 | Barter rounding and modifier order. | Open | P12 IT6 |
| ITM-07 | Vendor cap overflow. | Open | P12 IT7 |
| ITM-08 | Vendor buy and sell filters. | Open | P12 IT8 |
| ITM-09 | Repair rounding. | Open | P12 IT9 |
| ITM-10 | Vendor repair cap. | Open | P12 IT10 |
| ITM-11 | Leveled-list draw. | Open | P12 IT11 |
| ITM-12 | Learned recipe state. | Open | P12 IT12 |
| ITM-13 | Crafting output quirks. | Open | P12 IT13 |
| ITM-14 | Mods and saved derived stats. | Open | P12 IT14 |

### Quests and dialogue page

| ID | Decision | Status | Settles in |
| --- | --- | --- | --- |
| QST-01 | Stage state: bitset, high-water mark or both. | Open | P13 Q1 |
| QST-02 | 8-bit stage index clamp. | Open | P13 Q2 |
| QST-03 | Objective state enum and save. | Open | P13 Q3 |
| QST-04 | Target list scope. | Open | P13 Q4 |
| QST-05 | Dialogue match order. | Blocked | P13 Q5 |
| QST-06 | Say Once scope. | Open | P13 Q6 |
| QST-07 | Say Once a Day clock. | Open | P13 Q7 |
| QST-08 | Conversation history across save. | Open | P13 Q8 |
| QST-09 | Random dialogue stack seed. | Open | P13 Q9 |
| QST-10 | Speech-challenge formula. | Open | P13 Q10 |
| QST-11 | Multi-actor camera target. | Open | P13 Q11 |
| QST-12 | `fDlg` units. | Open | P13 Q12 |
| QST-13 | Challenge hook sources. | Open | P13 Q13 |
| QST-14 | Achievement store location. | Open | P13 Q14 |
| QST-15 | Console use and achievements. | Open | P13 Q15 |

### Scripting page

| ID | Decision | Status | Settles in |
| --- | --- | --- | --- |
| SCR-01 | Base versus FNV opcode range. | Open | P10 SC1 |
| SCR-02 | One function table or two. | Open | P10 SC3 |
| SCR-03 | Condition operator encoding. | Blocked | P10 SC6 |
| SCR-04 | Result fragment compiler mode. | Open | P10 SC10 |
| SCR-05 | Quest page link. | Settled: page exists | P13 |
| SCR-06 | Debug text command. | Open | P10 SC5 |
| SCR-07 | Console meta commands. | Open | P10 SC4 |
| SCR-08 | Script save model. | Open | P15 |
| SCR-09 | Script-extender boundary. | Settled: excluded | P10 |

### UI and input page

| ID | Decision | Status | Settles in |
| --- | --- | --- | --- |
| UI-01 | Per-menu pause set. | Blocked | P14 U1 |
| UI-02 | Menu stack size and overflow. | Open | P14 U2 |
| UI-03 | Console pause. | Blocked | P14 U3 |
| UI-04 | Menu class ownership of title, pause and settings. | Open | P14 U4 |
| UI-05 | HUD masks for modes 10-12 and iron sights. | Open | P14 U5 |
| UI-06 | Menu deadzone scale and shape. | Open | P14 U6, PL2 |
| UI-07 | Control line byte order. | Open | P14 U7 |
| UI-08 | Default bindings. | Open | P14 U8 |
| UI-09 | Hotkey slot count and commit point. | Open | P14 U9 |
| UI-10 | `menufade` and script `MenuMode`. | Open | P14 U10 |
| UI-11 | Hacking generation. | Open | P14 U11 |
| UI-12 | Corner-message order and duplicates. | Open | P14 U12 |
| UI-13 | Character creation page order and name owner. | Open | P14 U13 |
| UI-14 | Level-up skill and perk order. | Open | P14 U14 |

### Audio page

| ID | Decision | Status | Settles in |
| --- | --- | --- | --- |
| AUD-01 | Backend, mixer and per-bus multiplier. | Open | P14 AU1 |
| AUD-02 | Reproduce vanilla acoustic and radio bugs. | Open | P14 AU8, AU11 |
| AUD-03 | Voice filename truncation and plugin-local FormID. | Open | P14 AU13 |
| AUD-04 | LIP playback only or generation too. | Blocked | P14 AU13, AU14 |
| AUD-05 | LIP semantic decode or exact bytes. | Blocked | P14 AU13 |
| AUD-06 | Attenuation interpolation and sampling. | Open | P14 AU2 |
| AUD-07 | Media location, faction music and audio marker scope. | Open | P14 AU15 |
| AUD-08 | Radio signal and static as parity or approximation. | Open | P14 AU11 |
| AUD-09 | Canonical device, rate and mix. | Blocked | P14 AU1 |
| AUD-10 | Localized voice and LIP matrix. | Open | P16 DL7 |

### Save model page

| ID | Decision | Status | Settles in |
| --- | --- | --- | --- |
| SAV-01 | Extension and directory. | Settled: `.ofsave` in a per-user directory | P15 |
| SAV-02 | Missing content policy. | Settled: block required, drop optional | P15 SV9 |
| SAV-03 | Slot policy. | Settled: rolling quick, auto and system | P15 |
| SAV-04 | Inventory representation. | Open | P12 IT2, P15 |
| SAV-05 | Unknown optional chunks on re-save. | Conflict: ADR 0010 preserves, page recommends dropping | P15 B14 |
| SAV-06 | Oracle `.fos` policy. | Blocked | P15 SV10 |
| SAV-07 | Playtime rule. | Open | P15 SV6 |
| SAV-08 | Autosave while a menu is open. | Open | P15 SV8 |

### Platform page

| ID | Decision | Status | Settles in |
| --- | --- | --- | --- |
| PLT-01 | OS and API envelope. | Settled by ADR 0011, user approval still required | P15, P17 |
| PLT-02 | Minimum hardware and diagnostic adapters. | Settled by ADR 0011, measurement required | P15 PL1 |
| PLT-03 | Frame target and high refresh. | Settled by ADR 0011, measurement required | P15 PL1 |
| PLT-04 | Memory and load budgets. | Open until measured | P15 PL1 |
| PLT-05 | Display scope: borderless, 21:9, multi-monitor. | Settled by ADR 0011 as extension/out of parity | P15 |
| PLT-06 | Controller scope. | Settled by ADR 0011, measurement required | P15 PL2 |
| PLT-07 | Crash and log policy. | Settled by ADR 0011, implementation required | P15 PL3 |
| PLT-08 | 64-bit affordances and determinism. | Settled by ADR 0011, `enhanced-determinism` open | P15 PL4 |
| PLT-09 | Enforcement and release gate. | Settled by ADR 0011, harness required | P17 |

### Format-page open questions

The parity pages above own the behaviour decisions. The format pages own the byte-level questions that can block a parser. These are not repeated as parity decisions; they are listed here so no parser is written on a guess.

| Page | Open question | Phase |
| --- | --- | --- |
| [ESM container](../formats/esm-container.md#open-questions) | Localized-flag frequency, `HEDR` version range, group type 6 traversal, group-header tail bytes, `XXXX` frequency and per-field string schema. | P5 |
| [BSA archives and virtual path resolution](../formats/bsa-paths.md#open-questions) | Size-word bit 31, folder offset, extension index table, bulk versus per-lookup invalidation and archive-list composition. | P5-P6 |
| [Cell records](../formats/cell-records.md#open-questions) | `SCOL` scope, tree-heavy cells, exterior lighting path, `MPCD`, compressed-record checksums and the target-cell choice. | P5-P7 |
| [DDS textures](../formats/dds-textures.md#open-questions) | Per-archive format counts, gamma-space look, DXT3 normals, BC1 three-colour mode, slot 6 and non-cube environment maps. | P6-P8 |
| [NIF geometry](../formats/nif-geometry.md#open-questions) | Winding, UV V direction, world scale, gloss mapping, legacy texture links, LOD child selection and footer root order. | P6-P8 |
| [NIF collision](../formats/nif-collision.md#open-questions) | Compressed vertices, packed triangle-to-sub-shape mapping, MOPP scale, terrain layer 13 or 17, per-shape materials, non-uniform scale and `bhkRigidBodyT`. | P6-P9 |
| [Terrain heightmap data](../formats/terrain-land.md#open-questions) | Missing-`DNAM` fallback, `DATA` bits above `0x04`, layer limit, normal scale and `VTEX`. | P6-P7 |
| [Target cell](../design/target-cell.md#known-gaps) | The slice's known gaps are closed by P7-P14; the page remains the bootstrap record. | P7-P14 |

## 6. Acceptance mapping

### Layers and lanes

The layer definitions and comparison types are owned by [Acceptance](acceptance.md#scenario-layers). The lane and tolerance rules are owned by [Acceptance](acceptance.md#determinism-and-timing) and [Acceptance](acceptance.md#tolerances).

| Code | Meaning |
| --- | --- |
| `D` | Data comparison at L0. Canonical record graph, FormID resolution, winner map and asset hash. |
| `P` | Scripted playthrough at L3 or L5. |
| `I` | Image capture at L4. |
| `A` | Audio capture at L4. |
| `M` | Manual oracle run at L5, with the oracle-run record. |
| `E` | `exact` lane. |
| `B` | `bounded` lane. |
| `S` | `statistical` lane. |
| `—` | Not owned or not claimed by this subsystem. |

### Subsystem matrix

| Subsystem | L0 | L1 | L2 | L3 | L4 | L5 |
| --- | --- | --- | --- | --- | --- | --- |
| Data core and formats | D-E | D-E | — | — | — | — |
| Settings and localisation | D-E | D-E | D-E/B | P-B | I/A-B | P-B |
| World and streaming | D-E | D-E | D-E/B | P-B | I-B | P-B |
| Rendering | D-E | D-E | — | — | I-B | I-B |
| Physics | D-E | D-E | D-E/B | P-B | I-B | P-B/S |
| Actors and animation | D-E | D-E | D-E/B | P-B | I-B | P-B |
| AI and navmesh | D-E | D-E | D-E/B | P-B | I-B | P-B/S |
| Combat and magic | D-E | D-E | D-E/B | P-B | I/A-B | P-B/S |
| Items, crafting and economy | D-E | D-E | D-E/B | P-B | I-B | P-B |
| Quests and dialogue | D-E | D-E | D-E | P-E/B | I/A-B | P-B |
| Scripting and conditions | D-E | D-E | D-E | P-E | — | P-B |
| UI and input | D-E | D-E | D-E | P-E/B | I-B | P-B |
| Audio and voice | D-E | D-E | D-E/B | P-B | A-B | A-B |
| Save and platform | D-E | D-E | D-E/B | P-B | I-B | P-B |

### DLC matrix

The target is every row passing every layer that applies. A layer that is not applicable is marked `—`; a layer that is not yet covered is a gap, not a pass.

| Content set | L0 | L1 | L2 | L3 | L4 | L5 |
| --- | --- | --- | --- | --- | --- | --- |
| Base game | D-E | D-E | D-E/B | P-E/B | I/A-B | P-B |
| Dead Money | D-E | D-E | D-E/B | P-B | I/A-B | P-B |
| Honest Hearts | D-E | D-E | D-E/B | P-B | I/A-B | P-B |
| Old World Blues | D-E | D-E | D-E/B | P-B | I/A-B | P-B |
| Lonesome Road | D-E | D-E | D-E/B | P-B | I/A-B | P-B |
| Gun Runners' Arsenal | D-E | D-E | D-E/B | P-B | I/A-B | P-B |
| Caravan Pack | D-E | D-E | D-E/B | P-B | I/A-B | P-B |
| Classic Pack | D-E | D-E | D-E/B | P-B | I/A-B | P-B |
| Mercenary Pack | D-E | D-E | D-E/B | P-B | I/A-B | P-B |
| Tribal Pack | D-E | D-E | D-E/B | P-B | I/A-B | P-B |
| Courier's Stash bundle | D-E | D-E | D-E/B | P-B | I/A-B | P-B |

### Language matrix

Japanese is excluded unless the user extends the scope. `Voice` means a shipped voice set; `Text` means translated UI and subtitles.

| Language | UI | Voice | Subtitles | Font coverage | L0 | L1-L5 |
| --- | --- | --- | --- | --- | --- | --- |
| English | Yes | Yes | Yes | Western European | D-E | D/P/I/A |
| French | Yes | Yes | Yes | Western European | D-E | D/P/I/A |
| German | Yes | Yes | Yes | Western European | D-E | D/P/I/A |
| Italian | Yes | Yes | Yes | Western European | D-E | D/P/I/A |
| Spanish | Yes | Yes | Yes | Western European | D-E | D/P/I/A |
| Czech | Yes | No | Yes | Central European | D-E | D/P/I/A |
| Polish | Yes | No | Yes | Central European | D-E | D/P/I/A |
| Russian | Yes | Yes | Yes | Cyrillic | D-E | D/P/I/A |

For every language the L0 claim covers the plugin set, string table or inline string path, codepage, font set and voice archive. The L1-L5 claim covers the same cells, rules, interactions, images and quests as English, with language-specific image and audio checks.

## 7. Risk register

| Risk | Effect | Likelihood | Impact | Mitigation | Owner phase |
| --- | --- | --- | --- | --- | --- |
| SpeedTree has no public generation spec. | Vegetation cannot be 1:1 without a compatible runtime or a perceptual substitute. | High | High | Decide the strategy at P8; use a substitute only with an owned known difference; do not claim visual parity while it is open. | P8 |
| Shader packages are undocumented D3D9 bytecode. | A reimplemented shader may not pass the perceptual tier. | High | High | Build the fixed-scene oracle first; compare features separately; treat the package as a recorded control. | P8 |
| Bink is proprietary and licensed separately. | The intro is missing or different. | Medium | Medium | Decide decode, license or known difference at P8. | P8 |
| Havok and Rapier solvers differ. | Exact contact, ragdoll and stack results cannot match. | Certain | High | Use the four exactness classes, calibrate bounded and statistical tolerances, never promise exact solver output. | P9 |
| The RNG stream is unknown. | Exact combat, loot and AI outcomes are unavailable. | High | High | Keep those outcomes statistical until a probe proves a controllable stream. | P9-P12 |
| UI XML is lenient and the parser is undocumented. | Menus can reject valid retail files or accept malformed ones differently. | High | High | Build the parser from the shipped corpus and mutation tests; record every recovery rule. | P14 |
| FNT and LIP layouts are undocumented. | Every menu and subtitle or viseme can be wrong. | High | High | Decode independently, compare against the oracle, and gate languages on the result. | P14, P16 |
| Localized content is a second content axis. | Hash, font, voice and plugin matrices can exceed the estimate. | High | High | Treat P16 as a full phase, not a test pass; use the language matrix per language. | P16 |
| The oracle is a licensed machine with limited access. | Acceptance throughput becomes the bottleneck. | Medium | High | Pre-register scenarios, batch console captures, keep local synthetic lanes in CI and reserve the oracle for blocking checks. | P5, P17 |
| The content denominator is large. | Coverage can look green while most content is untested. | High | High | Publish coverage by behaviour and list uncovered items; do not report a pass rate alone. | P17 |
| Clean-room contamination. | A copied identifier or structure invalidates the claim. | Medium | High | Provenance tags, naming review, no decompiler names, periodic audit. | all |
| Save schema migration accumulates. | Old saves fail or silently lose state. | Medium | High | Per-layer versioning, one-step migrations, fixtures for every released schema, named gaps. | P15 |
| Performance regresses below the minimum tier. | The release gate fails late. | Medium | High | Measure from P8 onward, keep budgets per phase, gate the minimum tier. | P8-P17 |
| Optional assets are silently skipped. | A missing model or sound looks like a pass. | Medium | Medium | Classify required versus optional; a skip is a known difference with an issue. | P6, P17 |
| Controller support is untested. | Xbox parity is claimed without a test. | Medium | Medium | Add `bevy_gilrs` early, measure deadzones and response, keep a hardware test in P15. | P15 |
| Audio device variation. | Audio comparisons are unstable. | Medium | Medium | Fix the capture device and rate, compare cues and envelopes, calibrate oracle-to-oracle spread. | P14 |
| The platform envelope breaks Windows XP/Vista/7. | Some players cannot run the game. | Certain | Medium | Record the envelope break in the known-difference ledger and get explicit user approval. | P15, P17 |
| The plan is treated as a promise of dates. | Scope pressure produces shortcuts. | Medium | High | Gate by evidence, not by schedule; a phase that fails is re-presented, not waived. | all |

## 8. Known-difference ledger

A known difference is explicit, owned and expiring. An unowned or expired known difference fails the release gate. A known difference is not a mask on a whole channel.

| ID | Difference | Observable and region | Owner | Expiry and release rule |
| --- | --- | --- | --- | --- |
| KD-01 | Windows XP, Vista and 7 are not supported. | Platform envelope only; no in-game observable. | Platform owner | Accepted by the user for the release; stays in the ledger. |
| KD-02 | 32-bit builds are not supported. | Platform envelope only. | Platform owner | Accepted by the user; stays in the ledger. |
| KD-03 | macOS, consoles, mobile and web are not supported. | Platform envelope only. | Platform owner | Outside scope; not a parity claim. |
| KD-04 | `.fos` is never read, written, converted or hashed. | Save interoperability only. | Save owner | Permanent by design; the save format is OpenFNV. |
| KD-05 | No third-party mods, NVSE or new plugin ABI. | Content set only. | Content owner | Outside scope; not a parity claim. |
| KD-06 | SpeedTree substitute. | Tree silhouette, leaf layout and wind in every scene with `.spt` trees. | Render owner | Must be replaced by a compatible runtime or pass the perceptual tier before a 1:1 release claim. |
| KD-07 | FaceGen substitute or baked morphs. | Head silhouette, skin tone, eyes, teeth, hair and viseme timing. | Render owner | Must pass the FaceGen feature tolerances or remain a non-parity gap. |
| KD-08 | Custom shader reimplementation versus D3D9 packages. | Material response, specular, environment, refraction and skin. | Render owner | Must pass the perceptual tier; otherwise the render claim is structural, not parity. |
| KD-09 | Rapier solver versus Havok. | Contact sequences, stacks, ragdolls and debris. | Physics owner | Bounded or statistical lanes only; never an exact claim. |
| KD-10 | Fixed test step versus variable gameplay clock. | Test and capture only. | Engine owner | Gameplay must use the ADR 0009 clock; the fixed step is not a gameplay difference. |
| KD-11 | Audio device and mixer variation. | Gain, onset and spectral envelope. | Audio owner | Bounded by the calibrated audio tolerances. |
| KD-12 | Bink intro missing or independently decoded. | The new-game intro movie. | Render owner | Decode or accept with an expiry beyond release. |
| KD-13 | Local achievement store instead of Steam, Xbox or PSN. | Achievement award and once-only state. | Platform owner | Accepted platform difference; the local store must be equivalent. |
| KD-14 | DirectInput and PlayStation controllers are best effort. | Controller prompts and response. | Input owner | Xbox is the parity floor; other pads are recorded. |
| KD-15 | Borderless, 21:9 and multi-monitor are extensions. | Display and HUD behaviour. | Platform owner | Not a parity claim. |
| KD-16 | 120/144 Hz presentation is an extension. | Frame pacing only; simulation is unchanged. | Platform owner | Not a parity claim. |
| KD-17 | Vendor 32,768-cap bug may not be reproduced. | Vendor payment at the cap. | Item owner | Reproduce or record a deliberate difference before P12 closes. |
| KD-18 | Vanilla acoustic-space bug may be fixed. | Interior reverb and loops. | Audio owner | Reproduce or record a deliberate difference before P14 closes. |
| KD-19 | Child-worldspace radio-range bug may be fixed. | Radio signal in child worlds. | Audio owner | Reproduce or record a deliberate difference before P14 closes. |
| KD-20 | Missing optional asset warns and skips. | A model, sound or texture that is absent. | Content owner | Every skip is a known difference with an issue; a required asset is fatal. |

## 9. Definition of done

Complete 1:1 parity is done when all of the following are true.

1. **Scope is closed.** The base game and all ten official plugins are loaded. All eight PC languages are supported. Every shipped record signature and asset family in scope is covered. Test, holder and LOD-only content is classified.
2. **L0 is complete.** Every shipped plugin and content archive is indexed, every FormID resolves, every override winner matches, every record type is parsed, and there are zero unexplained parse errors.
3. **L1 is complete.** Every cell in the release scope is loaded and compared at rest: reference set, terrain heights, water height, markers, seen data and cell state.
4. **L2 is complete.** Every base-game and DLC rule and formula in scope is covered, with exact or calibrated bounded results.
5. **L3 is complete.** Every activation type, lock, container, door, trigger, script block, package, dialogue result and combat interaction is covered.
6. **L4 is complete.** Every material, weather, time-of-day bucket, sound category, menu, HUD state and language passes its image or audio tier. A release that claims render parity passes `perceptual`; a deterministic same-pipeline fixture passes `pixel`.
7. **L5 is complete.** Every quest, stage, ending and DLC path reaches the same checkpoints. RNG-dependent outcomes are statistical with a pre-registered sample size.
8. **The known-difference ledger is closed.** No unowned or expired difference remains. Platform-envelope differences are explicitly accepted by the user. SpeedTree, FaceGen and custom shaders are not open known differences in a 1:1 claim.
9. **The release gate passes.** The minimum tier meets the frame, memory and load budgets. The evidence set is reproducible and archived. The clean-room audit passes.
10. **The user approves the release.** Every phase was approved in sequence. The final user acceptance run passed.

The rule that governs all ten: **no phase starts before the user approves the previous one.** A phase that fails is fixed and presented again. A phase is never waived to keep a schedule.

## 10. Sources and provenance

This page derives its scope and rules from the approved parity pages and ADRs:

- [Acceptance](acceptance.md)
- [Runtime](runtime.md)
- [Settings and localisation](settings-localisation.md)
- [Formats and DLC](formats-dlc.md)
- [World](world.md)
- [Content inventory](content-inventory.md)
- [Rendering](rendering.md)
- [Physics](physics.md)
- [Actors and animation](actors-animation.md)
- [AI and navmesh](ai-navmesh.md)
- [Combat](combat.md)
- [Items](items.md)
- [Quests and dialogue](quests-dialogue.md)
- [Scripting](scripting.md)
- [UI and input](ui-input.md)
- [Audio](audio.md)
- [Save model](save-model.md)
- [Platform](platform.md)
- [Formats](../formats/)
- [ADRs](../adr/)

No original asset, copied code, decompiler identifier, local path or retail data path is used in this page.
