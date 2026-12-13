# Save

The first walking skeleton needs a debug save that restores the cell and player pose. The retail save container is deferred; this format is ours and lives in [`openfnv-save`](../../crates/openfnv-save/), exposed as `openfnv::save`.

## Debug format

A debug save is one fixed 38-byte little-endian record:

| Offset | Size | Field                  |
| -----: | ---: | ---------------------- |
|      0 |    6 | magic `OFNVSV`         |
|      6 |    4 | version, currently 1   |
|     10 |    4 | cell FormID            |
|     14 |   12 | position `f32` x, y, z |
|     26 |   12 | rotation `f32` x, y, z |

The decoder requires the exact length. A shorter input reports `TooShort` before the magic check, a wrong magic reports `BadMagic`, an unknown version reports `UnsupportedVersion`, and any other length reports `WrongLength`. File reads and writes report the path and the operating-system error.

The format is versioned rather than self-describing. A new version needs a new magic or an explicit migration; it must never reinterpret version 1 bytes.

## Scope

The debug save stores only the cell and pose. Inventory, actor values, quests, references and the world clock return with the retail format work. The format is not compatible with `FalloutNV` saves and never claims to be.

## Tests

The codec round-trips the state and rejects each malformed form. The file layer round-trips through a temporary directory and reports a missing file.
