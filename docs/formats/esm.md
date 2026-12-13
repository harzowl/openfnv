# ESM/ESP plugins

Fallout: New Vegas loads `FalloutNV.esm` and the official add-ons through the same plugin container. The reader indexes the record and group tree once and reads record payloads on demand. The code is in [`openfnv-formats-esm`](../../crates/openfnv-formats-esm/).

## Header record

A plugin starts with a `TES4` record. Records and groups share a 24-byte header:

| Offset | Size | Field |
| --- | ---: | --- |
| 0x00 | 4 | signature |
| 0x04 | 4 | data size |
| 0x08 | 4 | record flags |
| 0x0c | 4 | FormID |
| 0x10 | 4 | revision |
| 0x14 | 2 | form version |
| 0x16 | 2 | unknown |
| 0x18 | data size | data |

In the retail `FalloutNV.esm` the header record has data size 30, flags `0x1`, FormID 0, revision 0, form version 2 and unknown 0. The header data is a run of ordinary subrecords.

| Subrecord | Size | Meaning |
| --- | ---: | --- |
| `HEDR` | 12 | `f32` version, `u32` record count, `u32` next object ID |
| `CNAM` | variable | author, NUL-terminated |
| `SNAM` | variable | description, NUL-terminated |
| `MAST` | variable | one master filename, NUL-terminated |
| `DATA` | 8 | size data for the preceding master |

The retail header is version 1.34, record count 542,016, next object ID `0xff17ba48`, author `ipely`, and no masters. The record count includes groups: the file has 465,016 records and 77,000 groups.

Flags interpreted by the reader:

| Flag | Meaning |
| ---: | --- |
| `0x1` | Master file |
| `0x80` | Localized plugin |
| `0x40000` | Record data is compressed |

A localized plugin stores 32-bit string-table indices instead of inline strings. The reader rejects the localized flag until [the string-resolution work](https://github.com/harzowl/openfnv/issues/28) exists, so a localized plugin never produces plausible-looking garbage. A compressed `TES4` header is rejected as malformed: the header must be readable before the rest of the file can be indexed.

## Records

A record header uses the shared layout. The FormID in the file is file-local. Its high byte selects a position in the plugin's `MAST` list, or the plugin itself when it equals the master count. The `LoadOrder` type maps that position to the load-order index:

```rust
use openfnv::formats::esm::{FormId, LoadOrder, Plugin};

let plugin = Plugin::open("FalloutNV.esm")?;
let order = LoadOrder::new(vec!["FalloutNV.esm".to_string()])?;
let resolved = plugin.resolve(&order, FormId::from_raw(0x0000_0800))?;
```

The original engine rewrites the FormID while reading the header. The reader keeps it file-local and resolves it through the explicit load order, which keeps the file bytes authoritative and makes a missing master an error instead of a silent remap.

## Groups

A `GRUP` header is also 24 bytes, with different field meanings:

| Offset | Size | Field |
| --- | ---: | --- |
| 0x00 | 4 | signature `GRUP` |
| 0x04 | 4 | group size, including this header |
| 0x08 | 4 | label |
| 0x0c | 4 | group type |
| 0x10 | 4 | revision |
| 0x14 | 2 | unknown |
| 0x16 | 2 | unknown |

The label is read through the group type:

| Type | Label | Meaning |
| ---: | --- | --- |
| 0 | four-character signature | Top-level group for one record type |
| 1 | `WRLD` FormID | World children |
| 2 | `i32` | Interior cell block |
| 3 | `i32` | Interior cell sub-block |
| 4 | two `i16` coordinates | Exterior cell block |
| 5 | two `i16` coordinates | Exterior cell sub-block |
| 6 | `CELL` FormID | Cell children container |
| 7 | `DIAL` FormID | Topic children |
| 8 | `CELL` FormID | Persistent cell children |
| 9 | `CELL` FormID | Temporary cell children |
| 10 | `CELL` FormID | Visible-distant cell children |

An exterior label packs X in the high 16 bits and Y in the low 16 bits, both signed. Retail blocks use both halves and negative coordinates, so the pair cannot be read as bytes. The label is a block coordinate, not an individual cell coordinate; use the cell's `XCLC` when an exact position is needed.

Groups nest. The reader records each group's depth and parent index, rejects a group smaller than its header, a group that runs past its parent, an unknown group type, and nesting deeper than 32 levels.

## Subrecords

A record body is a run of subrecords, each with a six-byte header:

| Offset | Size | Field |
| --- | ---: | --- |
| 0x00 | 4 | signature |
| 0x04 | 2 | data size |
| 0x06 | data size | data |

An `XXXX` subrecord carries a `u32` extended size for the subrecord that follows. Its own size must be 4. The following subrecord's 16-bit size is then ignored; the extended value is authoritative. This lets a subrecord exceed the 65,535-byte limit of the 16-bit field.

## Compression

A record with flag `0x40000` stores a `u32` uncompressed size followed by a zlib stream. The four-byte prefix is included in the record's data size. The reader caps the output at the declared size plus one byte, so a stream that expands to more or less than declared is an error.

Retail data contains 33,179 compressed records. Every one inflates except a single `LAND` record whose Adler-32 trailer is corrupt; its deflate payload is valid and produces exactly the declared size. The original engine treats a zlib stream error as a failed decompression, so the reader rejects it too. The audit is an ignored real-data test, not a fallback path.

## Reader

```rust
use openfnv::formats::esm::Plugin;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let plugin = Plugin::open("FalloutNV.esm")?;
    let header = plugin.header();

    for info in plugin.records() {
        for subrecord in plugin.subrecords(info)? {
            let _data = subrecord.data();
        }
    }

    let _masters = &header.masters;
    let _groups = plugin.groups();
    Ok(())
}
```

## Tests

- Synthetic plugins cover the retail header values, master lists, record and group indexing, nested groups, every group label layout, subrecords, `XXXX` extended sizes, compressed records, bad compressed sizes, load-order resolution and malformed containers.
- The real-plugin test asserts the retail header, the record-plus-group count and a decompressed record. It runs only when `OPENFNV_GAME_DATA_DIR` points at a legally owned installation. No game data is committed.
- The ignored real-data audit inflates every compressed record and records the one corrupt trailer.
