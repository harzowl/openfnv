# Save

`openfnv-save` owns the Fallout: New Vegas `.fos` save container and its file and directory helpers. It is exposed as `openfnv::save`. The host pause menu and developer console write saves under `<data-dir>/saves` with generated retail-style file names and load them back through the session.

## Container layout

The codec follows the retail 1.4.0.525 layout: header, screenshot, minor version, plugin list, file location table, two global data blocks, change forms, form and worldspace id arrays and save history.

| Section                 | Content                                                                                                                                               |
| ----------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------- |
| Magic and header length | `FO3SAVEGAME` followed by a little-endian `u32` header buffer length                                                                                  |
| Header pipe             | Version `0x30`, 64-byte language field, screenshot dimensions, save number, player name, karma title, level, location and `hhh.mm.ss` play time       |
| Screenshot              | Raw RGB pixels; an empty document screenshot serializes as black                                                                                      |
| Minor version           | `0x1B` (decimal 27)                                                                                                                                   |
| Plugin block            | `u32` pipe length, plugin count and pipe wide strings in load order                                                                                   |
| File location table     | 0x6E bytes: offsets for form ids, history, both global data blocks and change forms, plus their counts at `0x00`..`0x1C` and zero padding from `0x20` |
| Globals before forms    | Typed entries (`u32` kind, `u32` byte size, raw pipe buffer)                                                                                          |
| Change forms            | Three-byte save reference id, `u32` flags, the type and length-width byte, version and raw pipe buffer                                                |
| Globals after forms     | Second typed global data block                                                                                                                        |
| Form and worldspace ids | Counted `u32` arrays; form id array element `i` maps to save reference id `i + 1`                                                                     |
| History                 | `u32` pipe length, count and pipe wide strings through the end of the file                                                                            |

Pipe values use the game's `|` field separator after each value, `vsval` variable-size integers for counts, three-byte save reference ids and pipe wide strings. The parser validates every section boundary and rejects truncation, trailing bytes, moved offsets and non-zero location-table padding.

## Domain state

`SaveDocument` combines a `Header`, plugin list, `SaveState` and optional screenshot. `SaveState` stores only the state the session currently restores:

- `Place::Interior` by cell FormID, or `Place::Exterior` by worldspace FormID and grid square.
- The player's reference-space feet position and reference rotation.
- Changed global values as FormID and `f32` pairs; the session writes `GameHour` and `GameDaysPassed`.

The encoder writes the location into global data kind `1`, the changed globals into kind `3` and an empty PC temporary-effects block of kind `1000` after the forms. The player change form uses the base plugin player FormID `0x14`, save type `ACHR` (`1`), move flag `0x2` and minor version 27, with the location transform inside its pipe buffer. The session restores the cell or exterior grid, feet pose, clock globals and header play time; inventory, actor values, quests and other world state are not decoded into domain state yet.

`Header::new` fills the supported version, `ENGLISH` language, 512 by 288 screenshot dimensions, empty karma title, level 1 and formatted play time. The session currently writes the placeholder name `Courier` until character creation supplies an identity; `TODO(#27)` tracks that work in the session save path.

## Files and directories

`write_document` serializes the container and writes it atomically through a sibling temporary file, flush and rename, creating the parent directory when needed. `read_save` parses the full container into header, plugin list and domain state. `read_metadata` reads only the header block for save lists without loading the body. `list_saves` scans a directory for `.fos` files, keeps corrupt files visible with a `None` header and sorts newest first. `file_name` builds a scrubbed `Save <n> - <player>, <location>, <hh.mm.ss>.fos` name. `saves_directory` returns the `saves` child of the data directory.

## Tests

The codec tests round-trip container sections and domain state for interior and exterior places, check play-time formatting and parsing, verify generated names, listing order and corrupt-file handling, and reject bad magic, versions, minor versions, section offsets, table padding, truncation and trailing bytes.
