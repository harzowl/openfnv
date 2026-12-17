# Save

`openfnv-save` owns OpenFNV's own versioned save format and its file and directory helpers. It is exposed as `openfnv::save`. The host pause menu and developer console write `.ofsave` files under `<data-dir>/saves` and load them back through the session. OpenFNV does not read or write retail Fallout: New Vegas `.fos` saves.

## Format

An OpenFNV save is a small MessagePack payload with a fixed magic and wire version header. The save document, header, place and state types derive serde directly using named fields; field adapters in `serde_fields` handle domain types from `openfnv-core` and `openfnv-data` without adding serde to those crates. Additive fields can load from older saves with serde defaults. The current layout is:

| Part     | Content                                                                                                  |
| -------- | -------------------------------------------------------------------------------------------------------- |
| Header   | 8-byte magic `OPENFNV\0` followed by a little-endian `u32` format version (`2`)                          |
| Payload  | MessagePack map with `header`, `plugins` and `state` fields                                              |
| Metadata | Save number, player name, location and `hhh.mm.ss` play time                                             |
| State    | Place (interior cell or exterior worldspace/grid), feet position, reference rotation and changed globals |
| Plugins  | Plugin names in load order                                                                               |

The decoder rejects short input, bad magic, unsupported versions, files above 64 MiB, malformed MessagePack, trailing bytes and invalid state values such as non-finite positions, rotations or globals. The format is versioned; additive fields keep the same wire version, while breaking field changes bump it and require a migration.

`SaveDocument` combines a `Header`, plugin list and `SaveState`. `SaveState` stores only the state the session currently restores:

- `Place::Interior` by cell FormID, or `Place::Exterior` by worldspace FormID and grid square.
- The player's reference-space feet position and reference rotation.
- Changed global values as FormID and `f32` pairs; the session writes `GameHour` and `GameDaysPassed`.

`Header::new` fills the save number, player name, location and formatted play time. The session currently writes the placeholder name `Courier` until character creation supplies an identity; `TODO(#27)` tracks that work in the session save path.

## Files and directories

`write_document` serializes the document and writes it atomically through a sibling temporary file, flush and rename, creating the parent directory when needed. `read_save` parses the full file into header, plugin list and domain state. `read_metadata` reads only the header fields for save lists. `list_saves` scans a directory for `.ofsave` files, keeps corrupt files visible with a `None` header and sorts newest first. `file_name` builds a scrubbed `Save <n> - <player>, <location>, <hh.mm.ss>.ofsave` name. `saves_directory` returns the `saves` child of the data directory.

## Tests

The codec tests round-trip header, state and plugins for interior and exterior places, check play-time formatting and parsing, verify generated names, listing order and corrupt-file handling, exercise serde additive-field defaults, and reject bad magic, versions, headers, truncation, trailing bytes and invalid state values.
