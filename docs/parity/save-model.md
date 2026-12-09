# Save model

Research ticket #185. This page defines OpenFNV's own save container and the state it carries. The target is behavioural equivalence with Fallout: New Vegas save/load, not byte compatibility. OpenFNV never reads, writes, converts or hashes a `.fos` file.

Settled decisions live in [ADR 0010](../adr/0010-own-format-save.md); the decisions section below is the research record.

The container is a single `.ofsave` file. It stores a checkpoint of mutable state as deltas from the loaded plugin data. Static forms, terrain, navmesh geometry, models, textures, dialogue text, script bytecode and derived caches are rebuilt from the plugins; they are not copied into the save.

## Sources and tags

- `[documented]` — owned by GECK, the Fallout Wiki, fopdoc, a public standard or public format documentation.
- `[observed]` — reproduced in the retail game. This page has no new retail capture.
- `[decomp lead]` — a hypothesis from the local decompilation, cited only to locate a behaviour to probe. It is never authority, evidence or implementation guidance.
- `[hypothesis]` — unconfirmed and not tied to a decompilation lead.

The save-visible field lists live on the owning pages. This page links them and decides how those fields are stored, identified and loaded. It does not restate the actor, quest, inventory or world rules.

Provenance notes for the claims this page does make:

- The original header is public: magic, header size, format version, screenshot dimensions, save index, character name, karma title, level, location, playtime and the plugin list. The original preview is raw interlaced RGB. `[documented: Fallout Wiki, FOS file format]`
- The original save is a changed-form checkpoint: changed actors, references, containers, quests and globals are stored against the plugin baseline. The public xEdit save schema names the record families. `[documented: xEdit FNV save definitions]`
- FormIDs are 32-bit with an 8-bit compile index; `FF` is the dynamic range. A save records the plugin list, and a load matches saved plugin names to the current load order instead of trusting a saved byte. `[documented: Fallout Wiki, Form ID]` `[documented: Fallout Wiki, FOS file format]` `[hypothesis]` The exact missing-plugin and override consequences are probes. `[Formats and DLC](formats-dlc.md#masters-and-formids)`
- The global time multiplier resets to 1.0 on load. `[documented: GECK, SetGlobalTimeMultiplier]` The save/load units do not serialise the random generator. `[decomp lead: save/load units and random service]` **Hypothesis.** A load must not restore an RNG stream position unless a retail probe proves one is saved.
- Quest stages are saved as a high-water mark plus per-stage done bits, and the cell change map is purged after `iHoursToRespawnCell`. Both are decomp leads recorded on their owning pages. `[decomp lead]` **Hypothesis.** `[Quests and dialogue](quests-dialogue.md#save-visible-quest-state)` `[World](world.md#save-visible-world-state)`
- A load restores default worn items, death state, process level, actor values and animation in an order that matters. `[decomp lead: actor load path]` **Hypothesis.** `[Actors and animation](actors-animation.md#load-ordering)`

## What equivalence means

A save/load pair is equivalent when the state before the save and the state after the load produce the same observable result for the scenario matrix in [Acceptance](acceptance.md). The file layout, compression, chunk order and extension are free. The following are not free:

- Every script-visible value survives: actor values, inventory counts, quest stage and stage-done bits, globals, script locals, enabled/disabled/dead state, lock and open state.
- The next simulation step starts from the same logical state: position, rotation, velocity where saved, process tier, package, target, path and active effects.
- A load exits menus, conversations and loading screens the way the original does, resets the time multiplier, and does not carry stale references from the session being replaced.
- Missing content behaves the same: the load reports missing plugins and drops what cannot resolve, or blocks when the player or a required owner is missing.
- Save-list metadata is legible: character, level, location, playtime, save kind and a preview.

The file is never the contract. The canonical state document `openfnv.parity.state/1` is the comparison contract for state, and the frame and audio channels are the contract for presentation. The save file is one mechanism for reaching a checkpoint.

## State to save

The save is a set of deltas from the compiled plugin baseline. A record exists only when its runtime value differs from what the plugins and current settings would rebuild. Omitting an unchanged record is not an optimisation; it is the reset rule.

| Domain | State that must survive | Chunk | Owning page |
| --- | --- | --- | --- |
| Load order and identity | Ordered plugin names, content hashes for diagnostics, origin plugin and object ID for every saved form, runtime IDs for created forms and references. | `LOAD`, `REFS` | This page; [Formats and DLC](formats-dlc.md#load-order) |
| Globals and clock | `GLOB` values, game days, game hour and timescale. The time multiplier is reset, not saved. RNG is not saved. | `GLOB` | [Runtime](runtime.md#the-idle) |
| Player identity and progression | Player reference, name, race, sex, appearance coefficients, level, XP, SPECIAL, skills, tag skills, perks, traits, karma, reputation, faction membership, hardcore flag and needs, addictions, quick keys, camera mode and Pip-Boy light/radio. | `PLAY`, `ACTR` | [UI and input](ui-input.md), [Actors and animation](actors-animation.md) |
| Player and reference state | Transform, parent cell, enabled/deleted, lock, open, terminal, door, ownership, health, destruction stage and typed extra data. | `REFS` | [World](world.md#references-persistent-temporary-visible-distant) |
| Inventory | Per changed holder: full resolved stack list with base form, count, condition, ownership, rank, equipped slot, weapon mods, loaded ammo, uses, hotkey, stack script state, merchant caps and stock. | `INV` | [Items and crafting](items.md#save-visible-inventory-state) |
| Quests | Running, enabled, completed, failed, highest stage, stage done bits and log dates, stage-item log dates, objective state and display flag. | `QST` | [Quests and dialogue](quests-dialogue.md#save-visible-quest-state) |
| Dialogue and progression | Per-info said-once and once-a-day state, challenge progress and flags, misc stats. Achievements are not save state. | `DLG`, `PROG` | [Quests and dialogue](quests-dialogue.md#save-state), [Achievements](quests-dialogue.md#achievements) |
| Scripts | Per-owner locals, quest delay setting, active-effect instances and their locals. No bytecode, VM stack, event queue or optimisation cache. | `SCR` | [Scripting](scripting.md#scopes-and-variables), [Quest timing](scripting.md#quest-timing) |
| Actors and AI | Life state, death flag, killer, actor-value pools, disposition and crime counters, process tier, package stack and timers, detection and combat target, mover, path request/solution, furniture/sit-sleep state, force-run/sneak, animation sub-buffer, ragdoll pose, head-track target. | `ACTR` | [Actors and animation](actors-animation.md#save-visible-actor-state), [AI and navmesh](ai-navmesh.md) |
| World deltas | Cell seen data, detach and reset times, cell and worldspace overrides, sky and weather blend, map markers, occupied region, region pass counters, navmesh obstacles and closed-door cuts, water overrides. | `WORLD` | [World](world.md#save-visible-world-state) |
| Metadata | Save kind, slot sequence, display name, character name, level, karma title, location, playtime, writer build, state schema, thumbnail. Creation time is in the container header. | `META`, `THMB` | [UI and input](ui-input.md) |

### What is rebuilt, not saved

- Base forms, records, groups, strings, scripts and dialogue text from the plugins.
- Cell, worldspace, landscape and navmesh geometry; terrain LOD; models and textures.
- Reference 3D, skeletons, animation graphs, physics bodies and collision shapes; ragdoll poses are saved as bone transforms and the bodies are rebuilt.
- Audio voices, music state, radio stream position, mix levels and device state.
- Menu stack, HUD state, input state, console history and loading-screen state.
- Derived values: item value from condition, weapon damage from mods, actor-value maxima, quest title, location name and map label.
- Platform achievements and account state.

### State that needs an oracle check

These are not safe defaults. The schema reserves fields for them, and the loader uses the confirmed rule once a probe settles it.

- Whether velocity and mover state survive a mid-air or mid-path save, or the actor resumes at rest. `[hypothesis]`
- Whether a conversation, its previous-topic history and its camera survive a save made mid-dialogue. `[hypothesis]`
- Whether FaceGen expression, phoneme and morph weights survive, or only the base face coefficients. `[hypothesis]`
- Whether the player's first-person rig state, iron-sight blend and camera recoil survive. `[hypothesis]`
- Whether pending script events, delayed one-shot actions and effect-local timers survive. `[hypothesis]`
- Whether playtime advances while a menu, console or loading screen is open. `[hypothesis]`

## Form and reference identity

Identity is the part that must outlive a load-order change. It has three forms.

| Type | Fields | Used for | Persisted as |
| --- | --- | --- | --- |
| `FormKey` | Origin plugin name, 24-bit object ID | Base forms, quests, cells, worldspaces, static references, dialogue infos, challenges, globals | Plugin name plus object ID |
| `RuntimeId` | `u64`, allocated monotonically per save lineage | References and forms created at runtime, effect instances, stack instances | Integer |
| `RefKey` | `Persistent(FormKey)` or `Runtime(RuntimeId)` | Any reference-valued field: player, actors, holders, aliases, owners, combat targets, script ref locals | Tagged union |

Rules:

1. **Never persist a compile index.** A load-order byte is a session detail. At the save boundary, convert every runtime `FormId` to its `FormKey` by resolving the low 24 bits and the origin plugin, not the winning plugin. At load, rebuild compile indices from the current plugin order and resolve `FormKey` back to a runtime `FormId`.
2. **Origin, not winner.** An override record keeps the origin plugin's object-ID space even when a later plugin supplies the winning definition. `FormKey` identifies that space. The current load order decides which definition wins, which is what the original does when an override is added or removed. The pre-order packs are the exception: they declare new forms in the base master's ID space, so their origin is the base master and the loaded definition comes from whichever loaded file supplies that object ID. `[observed: Formats and DLC](formats-dlc.md#masters-and-formids)`
3. **Plugin names are case-insensitive.** Store the canonical lower-case filename and compare case-insensitively. A renamed file is a missing plugin, not the same plugin.
4. **Content hashes are diagnostics.** `LOAD` records a SHA-256 of each plugin for reproducibility and warnings. A hash mismatch does not change identity and does not block a load; the original judges content by filename and form resolution, not by a whole-file hash.
5. **Runtime IDs are never reused.** A destroyed dynamic reference retires its `RuntimeId`. A new dynamic reference gets the next value from `REFS.next_runtime_id`. Allocation order is deterministic on load: ascending `RuntimeId`.
6. **Dynamic `FF` FormIDs are session values.** When a script or console needs a numeric FormID for a runtime-created form, the engine allocates from the `FF` range in `RuntimeId` order. The save stores the `RuntimeId`, not the `FF` FormID. This keeps identity stable when the composition of dynamic objects changes.
7. **Stack identity is separate.** An inventory stack is not a reference. It gets a persisted `StackId` scoped to its holder. A split, merge or transfer preserves the surviving stack identity where possible; a new stack gets a new ID. Script locals on an item stack are keyed by `StackKey(holder RefKey, StackId)`.

### Load-order changes

- **Reorder only.** Every `FormKey` still resolves. Compile indices change; object IDs do not. Runtime IDs are unaffected.
- **Add a plugin.** Existing keys still resolve. New definitions are available. A saved form that the new plugin overrides now reads the new definition, matching the original winner rule.
- **Remove a plugin.** The affected keys become unresolved. `bDisplayMissingContentDialogue` defaults on, so the load reports the missing content before continuing. `[documented: GECK, INI Settings]` The default policy is to continue for non-required content and drop what cannot resolve; player, quest and other required owners block with an explicit error.
- **Rename a plugin.** Treated as remove plus add. There is no filename alias table.
- **Change a plugin's bytes.** Warn on the content hash, then resolve forms normally. A form that disappeared is unresolved and follows the missing-content path.
- **Never force the saved order.** `LOAD` is a record of what the save was made with and a source of missing-content diagnostics. The current session's load order wins, as it does in the original.

If a required owner is missing, the load is rejected before the live world is touched. If only data is missing, the load proceeds with a warning and the dropped keys are listed. This mirrors the original's content-missing question without copying `.fos` behaviour.

## Container

The container is a chunked binary file. The chunk directory is at the end so the writer can stream chunks without knowing their compressed sizes first. All integers are little-endian.

### Header

The header is fixed at 64 bytes.

| Offset | Size | Field | Meaning |
| ---: | ---: | --- | --- |
| 0 | 8 | `magic` | ASCII `OFNVSAVE` |
| 8 | 2 | `format_major` | Container major version; a reader accepts only its own major |
| 10 | 2 | `format_minor` | Additive container revision |
| 12 | 2 | `header_size` | 64 |
| 14 | 2 | `header_flags` | Bit 0: deterministic writer; other bits reserved zero |
| 16 | 4 | `chunk_count` | Number of chunk-table entries |
| 20 | 8 | `chunk_table_offset` | Absolute offset of the directory |
| 28 | 2 | `chunk_table_entry_size` | 48 |
| 30 | 2 | reserved | Zero |
| 32 | 8 | `file_size` | Total bytes, including the footer |
| 40 | 8 | `created_unix_ms` | Wall-clock creation time, metadata only |
| 48 | 8 | `chunk_table_size` | `chunk_count * 48` |
| 56 | 8 | reserved | Zero |

### Chunk directory

Each entry is 48 bytes.

| Offset | Size | Field | Meaning |
| ---: | ---: | --- | --- |
| 0 | 4 | `kind` | ASCII FourCC, for example `META` |
| 4 | 2 | `chunk_version` | Schema version of this chunk |
| 6 | 2 | `flags` | Bit 0 required, bit 1 compressed, other bits reserved zero |
| 8 | 1 | `compression` | 0 none, 1 zlib |
| 9 | 3 | reserved | Zero |
| 12 | 8 | `offset` | Absolute file offset, 8-byte aligned |
| 20 | 8 | `stored_size` | Bytes on disk, excluding padding |
| 28 | 8 | `uncompressed_size` | Bytes after decompression |
| 36 | 4 | `crc32` | CRC-32 of the uncompressed payload |
| 40 | 8 | reserved | Zero |

Chunks are written in the canonical order below. Padding between chunks is zero and is not counted in `stored_size`. The directory is sorted by canonical order, not by offset.

### Footer

The footer is 48 bytes: ASCII `OFNVEND` plus a NUL byte, a SHA-256 digest of every byte from offset 0 to the start of the footer, a CRC-32 of the digest field, and four reserved bytes. The digest detects truncation and whole-file corruption; the per-chunk CRC locates the damaged chunk. SHA-256 follows FIPS 180-4.

### Chunks

| Kind | Required | Contents |
| --- | --- | --- |
| `META` | Yes | State schema, save kind, slot sequence, display name, metadata projections and writer build. |
| `LOAD` | Yes | Ordered plugin names, content hashes, master flags, load-order fingerprint. |
| `THMB` | No | Thumbnail dimensions, pixel format, stride, zlib-compressed RGB8 pixels. |
| `GLOB` | Yes | `GLOB` values, game days, game hour and timescale. |
| `PLAY` | Yes | Player identity, progression, reputation, hardcore state, quick keys, presentation preferences. |
| `INV` | No | Changed holder inventories, equipment, merchant stock, stack instances. |
| `QST` | No | Quest flags, stage high-water, stage bits and log dates, objective state. |
| `DLG` | No | Said-once and once-a-day dialogue state. |
| `PROG` | No | Challenge progress and flags, misc stat counters. |
| `SCR` | No | Script-instance locals and quest delays. |
| `REFS` | Yes | Changed references, transforms, enable/lock/open state, ownership, extra data, dynamic creation records, runtime-ID counter. |
| `ACTR` | No | Changed actor state, active effects, process and AI state, animation and ragdoll state. |
| `WORLD` | Yes | Cell and worldspace deltas, sky and weather, seen data, detach times, map markers, region and navmesh runtime state. |

A writer emits every non-`THMB` chunk, even when its array is empty. A reader treats an absent optional chunk as empty. An absent required chunk is a format error for that version.

`META` carries projections for the save list: character name, level, karma title, location and playtime. The container header carries creation time. Gameplay code reads the owning chunk (`PLAY`, `ACTR`, `WORLD`) and treats `META` projections as a cache. A mismatch is logged and repaired on the next save; it does not change loaded state.

### Encoding

Chunks use an explicit typed encoder, not a generic reflected object graph. Primitives:

- Fixed-width signed and unsigned integers, little-endian.
- `f32` for positions, rotations, scales and game-hour values; `f64` for absolute game days and playtime seconds.
- Length-prefixed UTF-8 strings of at most 1 MiB, no embedded NUL.
- Arrays as `u32` count followed by entries.
- Maps as `u32` count followed by key-sorted entries; the sort key is part of the schema.
- Booleans as one byte, 0 or 1.
- Enums as `u16`, append-only, with reserved ranges for future values.

Floats must be finite. Non-finite values, duplicate map keys, out-of-range enums and counts that exceed the remaining payload are format errors. The writer sorts every map and every set-like array by its declared key so equal state produces equal chunks.

### Compression and checksums

- Compression is zlib (RFC 1950) around a DEFLATE stream (RFC 1951), matching the engine's existing deflate dependency. It is per chunk, not per record.
- If compression does not make the chunk smaller, the writer stores it uncompressed and clears the compressed flag.
- `THMB` is stored without chunk compression because its pixel payload is already zlib-compressed.
- The writer computes CRC-32 over the uncompressed bytes. The reader decompresses into a buffer bounded by `uncompressed_size`, verifies the CRC, and only then decodes.
- The footer SHA-256 is verified before any chunk is decoded. A bad digest is a corrupt save, not a partial load.
- Limits: at most 64 chunks, at most 256 MiB uncompressed per chunk, at most 1 GiB per file, and no more than 8 bytes of padding after a chunk. A declared size above a limit is rejected before allocation.

### Atomic write and backups

A save is written to a temporary file in the same directory as the target:

1. Serialise the header placeholder and chunks.
2. Write the chunk directory and footer digest.
3. Seek back and write the final header with the real offsets and sizes.
4. Flush and `fsync` the file.
5. Close it.
6. Rotate the target to its backup name, then rename the temporary file onto the target. `rename` within one filesystem is atomic. `[documented: rename(2)]`
7. `fsync` the directory.

If any step fails, the temporary file is removed and the previous target is untouched. A crashed process leaves a `.tmp` file, never a half-written target.

Backups follow `iSaveGameBackupCount`, default 1. `[documented: GECK, INI Settings]` A value of 0 keeps no previous file. Rotation applies to manual, quick, auto and system slots. The backup name is stable (`<slot>.bak`) rather than an unbounded history; `bUseSaveGameHistory` is not implemented until a separate history UI exists.

### Slots and naming

Save files live under the user's OpenFNV save directory, never under the game data directory. File names are ASCII and stable:

```text
manual-0001.ofsave
manual-0002.ofsave
quicksave.ofsave
autosave.ofsave
systemsave.ofsave
```

The display name is in `META`; the file name is not user text. Manual saves allocate the next free sequence. Quick, auto and system saves overwrite their fixed slot.

## Metadata, thumbnails and playtime

`META` fields:

| Field | Use |
| --- | --- |
| `state_schema` | State major and minor version. |
| `save_kind` | Manual, Quick, Auto, System. |
| `slot_sequence` | Numeric order for manual saves; zero for fixed slots. |
| `display_name` | User-visible name; defaults to the character name and sequence. |
| `character_name` | Projection for the save list. |
| `level` | Projection for the save list. |
| `karma_title` | Projection for the save list. |
| `location_name` | Projection for the save list; the cell or worldspace display name. |
| `playtime_seconds` | Persisted playtime, not game time. |
| `writer_build` | OpenFNV build string for diagnostics. |

The original header exposes the same list-level facts, so they are part of the equivalence claim even though the container is different. `[documented: Fallout Wiki, FOS file format]`

### Thumbnail

- Captured from the last presented frame at the save barrier. The save never re-renders the world or advances time to make a preview.
- Fixed 512 by 288 pixels, RGB8, row-major, top-left origin. A frame with another aspect ratio is letterboxed with black bars rather than cropped.
- The payload is zlib-compressed RGB bytes with no alpha. `THMB` stores width, height, pixel format, stride and the compressed byte count.
- A headless or dedicated run may omit `THMB`; the save still succeeds. The load list shows a placeholder.
- Thumbnail pixels are presentation evidence, not state. A load never depends on them. No retail screenshot or asset is stored in the repository.

### Playtime

Playtime is persisted in seconds and displayed as `HHH.MM.SS`, matching the original header's play-time field. `[documented: Fallout Wiki, FOS file format]`

- It increments while the simulation is running and the game is not in a menu, console or loading screen. It is wall-clock play time, not game time and not timescale-scaled.
- It survives save and load and moves backwards when an older save is loaded, because it is part of that save's state.
- The exact menu and console pause rule is a hypothesis. The UI check compares formatting and monotonicity; it does not require exact wall-clock equality across the two engines.

## Save, quicksave, autosave, system save and load

All save kinds write the same payload. Only the slot and trigger differ. The public pages establish the files and commands but do not define a reduced payload for quick or auto saves, so the design does not invent one. Treating kind as slot policy is a hypothesis until a retail comparison shows otherwise. `[documented: Fallout Wiki, FOS file]` `[hypothesis]`

| Kind | Slot | Trigger | Overwrite | Notes |
| --- | --- | --- | --- | --- |
| Manual | `manual-NNNN` | Save menu or `SaveGame` | Existing slot with confirmation; new slot otherwise | Allocates the next sequence. |
| Quick | `quicksave` | Quick-save binding, `Quicksave` if exposed | Yes | Quick-load uses this slot; absent means unavailable. |
| Auto | `autosave` | `bSaveOnWait`, `bSaveOnRest`, `bSaveOnTravel`, `bSaveOnInteriorExteriorSwitch`, `Autosave`, or a quest/script request | Yes | One pending request collapses to one save. |
| System | `systemsave` | `SystemSave` | Yes | Shown in the load list, not the save list. The base game calls it before the Hoover Dam battle. |
| Forced | `manual-NNNN` | `ForceSave` | New slot | Behaves like a manual save and respects `bAllowScriptedForceSave`. |

The INI settings are owned by [Settings and localisation](settings-localisation.md): `bSaveOnInteriorExteriorSwitch`, `bSaveOnWait`, `bSaveOnTravel`, `bSaveOnRest`, `bAllowScriptedAutosave`, `bAllowScriptedForceSave` and `iSaveGameBackupCount`. `[documented: GECK, INI Settings]` The script commands are owned by [Scripting](scripting.md#save-load-and-settings). `[documented: GECK, Autosave, ForceSave, SystemSave, SaveGame]`

### Save barrier

A save request is serviced at a barrier, never in the middle of a script, a cell load or a physics step. The barrier is an OpenFNV design choice; the observable requirement is that a save and its file describe one consistent instant. Where the original places its own boundary is a probe, not an assumption.

- The barrier is after the frame's script tail and before the next simulation tick. All state chunks therefore describe one logical instant.
- No menu, modal message box, loading screen or cell transition may be active. A request that arrives during one is queued.
- Auto and quick requests that arrive while queued collapse into one request for the latest state. A manual request keeps its place but does not create a second file for the same barrier.
- A save that cannot be serviced (read-only directory, disk full, no permission) fails with a reason and leaves the previous file intact. `ForceSave` fails while a message box is open; `[documented: GECK, ForceSave]` the same barrier is used for the other kinds.
- The thumbnail is taken from the last presented frame at the barrier, so it matches the state being written.

### Load

A load is validated completely before the live session is changed.

1. Read and verify the header, footer digest, chunk directory, bounds, CRC and chunk versions.
2. Build a load plan from `LOAD`: canonical plugin names, current compile indices, missing plugins and content-hash warnings.
3. Resolve every `FormKey` and `RuntimeId` in `REFS`, `ACTR`, `INV`, `QST`, `DLG`, `PROG`, `SCR` and `WORLD`. Collect unresolved keys.
4. Reject the load if the player, a required quest owner or a required reference is missing. Otherwise warn and drop unresolved optional keys.
5. Construct a new world from the plugins. Do not mutate the live world yet.
6. Apply `GLOB`, `WORLD`, `REFS`, `PLAY`, `INV`, `ACTR`, `QST`, `DLG`, `PROG`, then `SCR`. World and references exist before actors; the player reference exists before player progression; actors exist before AI and active effects; quests exist before script owners; script locals are applied last.
7. Rebuild derived state: animation graphs, physics bodies, navmesh obstacles, item-derived stats, quest titles and collision. Decoding and applying data never executes a script.
8. Validate invariants: one player, every inventory holder exists, every script owner exists, every effect instance has a target, no duplicate runtime IDs.
9. Swap the new world in atomically. If any step fails, discard it and keep the current session.
10. Enter the world at the saved cell and position. Reset the time multiplier to 1.0. Do not restore the RNG stream. Let normal attach and `OnLoad` blocks fire when the world attaches; do not synthesise them.
11. The first tick after load is a normal tick from the restored clock. Pending script events are rebuilt from the restored owners, not replayed from a serialised queue. `[hypothesis]` Whether the original survives a pending one-shot action across a save is a probe.

Loading from the main menu follows the same plan with no live world to preserve. Loading from in-game must tear down the old world's references, 3D, physics and audio so no stale handle survives.

## Migration and schema versioning

Versions are independent per layer:

- **Container major/minor** in the header. Major covers the header, directory, checksum or footer layout. Minor covers additive container features.
- **Chunk version** in each directory entry. The chunk payload schema.
- **State schema** in `META`, a human-readable major/minor for the whole state document. It increments when a cross-chunk rule changes.

Rules:

1. A reader accepts only its own container major. A newer major is rejected with a clear message; it is not guessed.
2. A newer container minor is read when every required chunk version is within the reader's supported range. Unknown optional chunks are skipped with a warning. A newer required chunk is a rejection.
3. A newer state-schema minor is read if the required chunk versions are supported. Unknown fields cannot appear inside a known chunk version; a field addition is a chunk-version increment.
4. An older save is migrated in memory through a chain of one-step migrations, oldest first. The file is never modified on load. The next save writes the current schema.
5. Fields are never renumbered. Enums are append-only and reserve ranges. FourCCs are never reused. A removed chunk stays readable as optional for at least one major version before deletion at the next major.
6. A migration that cannot preserve a fact fails with a named gap. It does not invent a default for a gameplay-visible field.
7. Unknown optional chunks are dropped on re-save. Preserving them could carry stale state across a schema change, and the reader cannot validate it.
8. `writer_build` is diagnostic only. A different OpenFNV build does not block a load; the schema versions do.

Migration fixtures are OpenFNV saves from every released schema, not retail saves. Each fixture has a canonical state golden and a negative control.

## Proving equivalence without `.fos`

The proof uses the retail game as an oracle and the save/load operation as a black box. OpenFNV never reads, writes, parses, converts, hashes or diffs `.fos` bytes.

### Lanes

1. **Retail save/reload, opaque.** The retail game makes a save through its own UI or console. The harness restarts it, loads through the UI, and reads state with the console and external capture. The harness never opens the file. OpenFNV does the same with `.ofsave`. Both sides materialise the checkpoint from their own file.
2. **State transplant, no save file.** The scenario starts both sides from the same engine-neutral state using console commands and world setup. This lane proves the state model without any save file, and is the fallback if the project forbids the oracle from writing its own save.
3. **Cross-process persistence.** Quit and relaunch both engines between the save and the load. This proves the state reached disk rather than surviving in memory.
4. **Save-list presentation.** Capture the load menu and compare visible fields: name, level, location, playtime format and preview presence. Image and text tolerances come from [Acceptance](acceptance.md#images).
5. **Format conformance.** OpenFNV-only round trips, mutation tests and a second independent reader for `.ofsave`. This is a unit and format check, not a parity oracle.

### Scenario matrix

Each row is run at a named boundary with `openfnv.parity.state/1`, plus frame and audio where the presentation matters.

| Scenario | Save point | What it proves |
| --- | --- | --- |
| New character | After character creation, before the first quest stage | Name, race, sex, appearance, SPECIAL, skills, traits, level, starting inventory. |
| Quest mid-flight | Low stage then high stage, with a low stage set again | High-water mark, per-stage done bits, log dates, objective display. |
| Dialogue and challenges | After one info, before a second speaker; after a partial challenge | Said-once scope, once-a-day expiry, challenge progress and flags. |
| Inventory detail | Damaged weapon with mods and loaded ammo, stolen stack, merchant stock | Counts, condition, ownership, rank, equipped slot, mods, ammo, caps. |
| Actor mid-state | Dying, dead, sitting, mid-path, in combat, ragdoll settling | Life state, actor values, process tier, package, target, path, pose. |
| Cell reset | Loot a container, leave for more than `iHoursToRespawnCell`, return | Detach time, reset rule, changed-reference purge. |
| World state | Weather transition, map marker, seen grid, disabled reference, navmesh cut | Sky blend, markers, seen bits, enable state, obstacles. |
| Script state | Quest local changed, delay changed, active effect with locals | Locals, delay, effect instance and effect locals. |
| Load-order change | Reorder the same plugins; remove an add-on | Identity survives reorder; missing content matches the content-missing rule. |
| Save kinds | Manual, quick, auto, system, forced | Slot policy, overwrite, backup and trigger. |
| Corruption | Flip a chunk byte, truncate the footer, exceed a bound | Rejection, no live-world mutation, backup listed. |
| Migration | Load each schema fixture, re-save, reload | Same canonical state after migration. |

### Comparators

- **State.** Exact at rest after normalisation; bounded for simulated state. FormIDs compare as `FormKey`, not as compile-index values. Maps and sets compare sorted. Missing or extra keys fail.
- **Round trip.** `state(save) == state(load(save))`. A second save from the loaded state must be semantically equal; with the clock, thumbnail and save metadata fixed, the domain chunks must be byte-identical.
- **Load order.** The same `FormKey` resolves to the same record across a reorder. A removed plugin produces the documented missing-content result. A `RuntimeId` maps to one reference before and after a save.
- **Metadata.** Text fields compare exactly; playtime compares as a formatted string with a declared tolerance; preview compares as an image at the structural tier.
- **Negative controls.** Every comparator has a fixture that must fail: one changed field for state, one missing chunk, one extra plugin, one flipped CRC and one reordered map.

The claim is scoped to the matrix. It does not claim byte compatibility, `.fos` compatibility or the exact thumbnail pixels of the retail game.

### `.fos` prohibition

- No `.ofsave` reader or writer accepts a `.fos` path or payload. No test fixture contains one.
- The word "save" in the parser means `openfnv` state. A CI check rejects a tracked `.fos` file and rejects a save-format dependency on a retail save extension.
- The oracle's own save file is a private runtime artefact. It is never copied, committed, uploaded or placed in the evidence store; only console output, frames, audio and UI captures are evidence.
- If the project adopts a stricter rule that the oracle may not write its own save, lane 2 remains and lanes 1 and 3 are dropped. The design does not depend on reading the retail file.

## Build order

1. **Format crate.** Header, directory, footer, zlib chunks, CRC-32, SHA-256 and bounded decoding, with synthetic fixtures and mutation tests.
2. **State model.** `FormKey`, `RuntimeId`, `RefKey`, `StackId`, chunk payload types and the canonical encoder. One snapshot/restore trait per subsystem, implemented by the owning subsystem rather than a central mirror.
3. **Identity and load plan.** Plugin resolution, missing-content policy, runtime-ID allocation and load-order remap.
4. **Snapshot coverage.** Player, inventory, quests, scripts, actors and AI, world, references, globals. Each subsystem owns its fields; this page owns the container and the join.
5. **Slot manager and atomic IO.** Manual, quick, auto, system and forced saves, backups, temp files and fsync.
6. **Load orchestration.** Plan, build, apply, validate and swap, with rollback on failure.
7. **UI.** Save and load lists from `META` and `THMB`, overwrite confirmation, corrupt and missing-content messages.
8. **Differential harness.** Lanes 1 to 5, the scenario matrix, negative controls and the private evidence discipline in [Acceptance](acceptance.md#keeping-acceptance-honest).

## Decisions for the maintainer

These are policy choices this page cannot settle from public documentation. The defaults above are the recommendation.

1. **Extension and directory.** Accept `.ofsave` under a per-user OpenFNV save directory, or use a directory-of-parts design instead of one file?
2. **Missing content.** Continue with a warning and drop unresolved optional keys, or block every load whose saved plugin set is incomplete?
3. **Slot policy.** Keep single rolling `autosave`, `quicksave` and `systemsave` slots as recommended, or allow numbered variants of each?
4. **Inventory representation.** Store a full resolved stack list for changed holders, or reproduce the original's signed delta from the base container list?
5. **Unknown chunks.** Drop unknown optional chunks on re-save as recommended, or preserve them verbatim for forward compatibility?
6. **Oracle save policy.** Is the retail game allowed to write and load its own `.fos` as an opaque oracle checkpoint, with the harness never opening it? If not, the cross-process lane is removed and only state transplant remains.
7. **Playtime rule.** Should playtime pause in menus and the console as recommended, or count wall-clock time from launch?
8. **Autosave while a menu is open.** Wait for the save barrier as recommended, or allow a non-modal menu autosave if the oracle shows that the original does?

## Sources

### Public documentation

- Fallout Wiki, [FOS file format](https://fallout.wiki/wiki/FOS_file_format) — original header fields, preview dimensions and plugin list.
- Fallout Wiki, [FOS file](https://fallout.wiki/wiki/FOS_file) — manual, quick and auto saves as individual files.
- Fallout Wiki, [Form ID](https://fallout.wiki/wiki/Form_ID) — 32-bit FormID, compile index, `FF` dynamic range and module ceiling.
- GECK Wiki, [SaveGame](https://geckwiki.com/index.php/SaveGame), [LoadGame](https://geckwiki.com/index.php/LoadGame), [Autosave](https://geckwiki.com/index.php/Autosave), [ForceSave](https://geckwiki.com/index.php/ForceSave), [SystemSave](https://geckwiki.com/index.php/SystemSave) — save kinds and commands.
- GECK Wiki, [INI Settings](https://geckwiki.com/index.php/INI_Settings) — `iSaveGameBackupCount`, `bUseSaveGameHistory`, `bDisplayMissingContentDialogue`, `bAllowScriptedAutosave`, `bAllowScriptedForceSave`, `bSaveOnWait`, `bSaveOnRest`, `bSaveOnTravel`, `bSaveOnInteriorExteriorSwitch`, `iHoursToRespawnCell`.
- GECK Wiki, [Complete List of GameSettings](https://geckwiki.com/index.php?title=Complete_List_of_GameSettings) — `SYS`, `AUTO` and the save-menu strings.
- GECK Wiki, [SetGlobalTimeMultiplier](https://geckwiki.com/index.php/SetGlobalTimeMultiplier) — reset to 1.0 on load.
- GECK Wiki, [SetQuestDelay](https://geckwiki.com/index.php/SetQuestDelay), [ResetQuest](https://geckwiki.com/index.php/ResetQuest), [GetLifeState](https://geckwiki.com/index.php/GetLifeState), [SetZoneRespawns](https://geckwiki.com/index.php/SetZoneRespawns).
- fopdoc, [Fallout: New Vegas records](https://tes5edit.github.io/fopdoc/FalloutNV/Records.html) — record and subrecord schema.
- xEdit, [Fallout: New Vegas save definitions](https://github.com/TES5Edit/TES5Edit/blob/fd1e3602/Core/wbDefinitionsFNVSaves.pas) — changed-form families and save-visible fields.
- FIPS 180-4, [Secure Hash Standard](https://csrc.nist.gov/pubs/fips/180-4/upd1/final) — SHA-256.
- RFC 1950, [ZLIB Compressed Data Format](https://www.rfc-editor.org/rfc/rfc1950) and RFC 1951, [DEFLATE](https://www.rfc-editor.org/rfc/rfc1951).
- RFC 1952, [GZIP File Format Specification](https://www.rfc-editor.org/rfc/rfc1952) — CRC-32 polynomial and bit order.
- `rename(2)`, [Linux manual page](https://man7.org/linux/man-pages/man2/rename.2.html) — atomic replacement within a filesystem.
- Semantic Versioning 2.0.0, [semver.org](https://semver.org/) — version axes.

### Internal pages

- [Acceptance](acceptance.md) — oracle, state schema, comparisons, tolerances and evidence discipline.
- [Runtime](runtime.md) — plugin initialisation, clock, scripts, RNG and 64-bit hazards.
- [Formats and DLC](formats-dlc.md) — load order, masters and FormIDs.
- [World](world.md) — reference lifetime, reset, streaming and save-visible world state.
- [Actors and animation](actors-animation.md) — actor state, process and animation save fields.
- [AI and navmesh](ai-navmesh.md) — packages, detection, pathing and saved AI state.
- [Items and crafting](items.md) — inventory stacks, extras and holder state.
- [Quests and dialogue](quests-dialogue.md) — quest, dialogue and challenge state.
- [Scripting](scripting.md) — scopes, locals, quest timing and event blocks.
- [UI and input](ui-input.md) — save and load menus and the preview surface.
- [Settings and localisation](settings-localisation.md) — INI settings and save policy.
