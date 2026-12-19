# Save

`openfnv-save` owns OpenFNV's own versioned save format and its file and directory helpers. It is exposed as `openfnv::save`. The host pause menu and developer console write `.ofsave` files under `<data-dir>/saves` and load them back through the session. The debug F5/F9 keys write and load `<data-dir>/saves/quicksave.ofsave` with the same format and queue save/load toasts. OpenFNV does not read or write retail Fallout: New Vegas `.fos` saves.

## Format

An OpenFNV save is a small MessagePack payload with a fixed magic and wire version header. The save document, header, place and state types derive serde directly using named fields; field adapters in `serde_fields` handle domain types from `openfnv-core` and `openfnv-data` without adding serde to those crates. Save encoding writes a `Transform` and its `Rotation` as flat named fields while runtime state keeps those owners; the flat wire map is an explicit encoding boundary. Additive fields can load from older saves with serde defaults. The current layout is:

| Part     | Content                                                                                                                           |
| -------- | --------------------------------------------------------------------------------------------------------------------------------- |
| Header   | 8-byte magic `OPENFNV\0` followed by a little-endian `u32` format version (`2`)                                                   |
| Payload  | MessagePack map with `header`, `plugins` and `state` fields                                                                       |
| Metadata | Save number, player name, location and `hhh.mm.ss` play time                                                                      |
| State    | Place (interior cell or exterior worldspace/grid), feet position, reference rotation, changed globals and dynamic inventory state |
| Plugins  | Plugin names in load order                                                                                                        |

The decoder rejects short input, bad magic, unsupported versions, files above 64 MiB, malformed MessagePack, trailing bytes and invalid state values such as non-finite positions, rotations, globals or item conditions. The format is versioned; additive fields keep the same wire version, while breaking field changes bump it and require a migration. Empty inventory state is omitted when encoding so existing save bytes remain stable.

`SaveDocument` combines a `Header`, plugin list and `SaveState`. `SaveState` stores only the state the session currently restores:

- `Place::Interior` by cell FormID, or `Place::Exterior` by worldspace FormID and grid square.
- The player's reference-space feet position and reference rotation.
- Changed global values as FormID and `f32` pairs; the session writes `GameHour` and `GameDaysPassed`.
- Dynamic inventory state: holder stacks with item, count, condition, equipped flag and optional owner/leveled-list source; item value overrides; reference barter gold, merchant container and minimal-use overrides; the player sold-stolen total and power-armor flag.
- Character identity and creation state: name, sex, race, SPECIAL, tag skills, traits, Hardcore, level, XP and committed appearance preset selections.
- Script runtime state: changed globals, quest stages and objectives, script locals, reference overrides, furniture assignments, disabled controls, image-space modifiers, player scale, speaking state and time multipliers.
- Opening state: say-once responses, exit-conversation flag, active trigger references, shown tutorial message forms and each actor's script package, selected package, idle and look target.
- Weather state: active climate, default and regional picks, forced override, current/previous transition, fade share, roll seed and flash strength. Package destinations are recomputed from the saved package form when loaded.

`Header::new` fills the save number, player name, location and formatted play time using the current character sheet.

## Files and directories

`write_document` serializes the document, creates the parent directory, flushes and fsyncs a sibling temporary file, streams any existing target into the sibling `<name>.ofsave.bak` backup through another synced temp rename, renames the new file into place, and fsyncs the parent directory. Reads, writes and metadata scans share a process-wide save I/O lock so concurrent callers never observe a partial rotation or rename.

`read_save` parses the full file into header, plugin list and domain state. `read_metadata` reads only a bounded 8 KiB prefix and stops after the header map entry for save lists; header text fields are capped at 1 KiB each. `list_saves` scans a directory for `.ofsave` files, keeps corrupt files visible with a `None` header and sorts newest first; `sort_saves` is the shared ordering used by the scanner and host cache. `file_name` builds a scrubbed `Save <n> - <player>, <location>, <hh.mm.ss>.ofsave` name. `saves_directory` returns the `saves` child of the data directory.

## Legacy wire versions

`SaveDocument::from_bytes` and `read_metadata` migrate earlier saves instead of rejecting them. Wire version 1 (`OFNVSV`, 38-byte fixed debug record) migrates to a synthetic save header with its cell, feet pose and rotation. Legacy wire version 2 (`OFNVSV` hand-rolled header, state and plugin lists) decodes into the current document layout. Fixtures for v1, legacy v2 and current MessagePack v2 live under `crates/openfnv-save/tests/fixtures/`.

## Host save lifecycle

The host `SaveCatalog` runs directory scans on a named background job worker built through its `bon` builder with an optional `SaveCatalogPolicy::default()` and caches the latest successful entry list per directory. Opening or refreshing a save/load page requests a rescan without blocking the frame; completed scans update the menu only when the directory matches and the entries changed. A save written by the menu updates the cache immediately before the background rescan confirms it.

The save and load pages paginate at eight rows per page with previous/next rows, so a directory with hundreds of saves never spawns one entity per file. UI pagination and revision-cached text state live in `openfnv-ui`.

## Tests

The codec tests round-trip header, state, plugins and dynamic inventory state for interior and exterior places, check play-time formatting and parsing, verify generated names, listing order and corrupt-file handling, exercise serde additive-field defaults, reject bad magic, versions, headers, truncation, trailing bytes and invalid state values including non-finite item conditions, decode every wire-version fixture, verify backup rotation, and run concurrent readers/writers against one save. World tests round-trip weather selection and transition snapshots. Opening tests restore Doc Mitchell's package and idle assignment and the chair furniture override from the three opening checkpoints, and resume the opening from the stage-55 autosave.
