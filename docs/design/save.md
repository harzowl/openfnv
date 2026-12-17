# Save

`openfnv-save` owns OpenFNV's own versioned save format and its file and directory helpers. It is exposed as `openfnv::save`. The host pause menu and developer console write `.ofs` saves under `<data-dir>/saves` and load them back through the session. OpenFNV does not read or write retail Fallout: New Vegas `.fos` saves.

## Format

An OpenFNV save is a little-endian binary document with magic `OFNVSV` and format version `2`. Every field is written in order:

| Section   | Content                                                                                                                             |
| --------- | ----------------------------------------------------------------------------------------------------------------------------------- |
| Header    | Magic `OFNVSV`, `u32` version, `u32` save number, player name, location and `hhh.mm.ss` play time                                   |
| Place     | `u8` kind (`0` interior, `1` exterior); interior stores a cell FormID, exterior stores a worldspace FormID and two grid coordinates |
| Transform | Six `f32` values: feet position x, y, z and reference rotation pitch, roll, yaw                                                     |
| Globals   | `u32` count followed by FormID and `f32` value pairs for changed globals                                                            |
| Plugins   | `u32` count followed by plugin names in load order                                                                                  |

Strings are a `u32` byte length followed by UTF-8 bytes. The decoder rejects short input, bad magic, unsupported versions, truncated fields, invalid counts, invalid UTF-8, unknown place kinds, invalid header values and trailing bytes. The format is versioned; a future version must either migrate or reject older files rather than reinterpret them.

`SaveDocument` combines a `Header`, plugin list and `SaveState`. `SaveState` stores only the state the session currently restores:

- `Place::Interior` by cell FormID, or `Place::Exterior` by worldspace FormID and grid square.
- The player's reference-space feet position and reference rotation.
- Changed global values as FormID and `f32` pairs; the session writes `GameHour` and `GameDaysPassed`.

`Header::new` fills the save number, player name, location and formatted play time. The session currently writes the placeholder name `Courier` until character creation supplies an identity; `TODO(#27)` tracks that work in the session save path.

## Files and directories

`write_document` serializes the document and writes it atomically through a sibling temporary file, flush and rename, creating the parent directory when needed. `read_save` parses the full file into header, plugin list and domain state. `read_metadata` reads only the header fields for save lists. `list_saves` scans a directory for `.ofs` files, keeps corrupt files visible with a `None` header and sorts newest first. `file_name` builds a scrubbed `Save <n> - <player>, <location>, <hh.mm.ss>.ofs` name. `saves_directory` returns the `saves` child of the data directory.

## Tests

The codec tests round-trip header, state and plugins for interior and exterior places, check play-time formatting and parsing, verify generated names, listing order and corrupt-file handling, and reject bad magic, versions, headers, truncation, trailing bytes and unknown place data.
