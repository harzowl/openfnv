# ESM/ESP container and record structure

## Question

What is the exact binary layout of the plugin container and its records, including the file header, record headers, flags, FormIDs, compression, group nesting, masters, and localized strings?

## Answer

A plugin is a little-endian, tightly packed tree of records and groups. There is no global index, no padding between items, and no checksum. The first record is the plugin header; everything after it is either a record or a `GRUP` group. All size fields are unsigned and must be bounds-checked against the remaining file.

The three size rules are different and easy to mix up:

| Item | Size field covers |
| --- | --- |
| Record | The data only. The 24-byte record header is excluded. |
| Group | The whole group, including its 24-byte group header. |
| Subrecord | The data only. The 6-byte subrecord header is excluded. |

### File header record

The file starts with a normal 24-byte record whose signature is `TES4`. Its FormID is zero. The record's data is a sequence of subrecords:

| Subrecord | Layout | Meaning |
| --- | --- | --- |
| `HEDR` | `f32` version, `u32` record count, `u32` next object ID | Plugin version, number of records and groups after the header, and the next free object ID. |
| `CNAM` | null-terminated string | Author. Optional. |
| `SNAM` | null-terminated string | Description. Optional. |
| `MAST` | null-terminated string | Master filename, one per master, in declared order. |
| `DATA` | `u64` | Size data for the preceding `MAST`. Usually zero in Fallout 3/New Vegas files. |
| `ONAM` | array of `u32` FormIDs | Overridden reference-type records. Optional. |
| `SCRN` | bytes | Screenshot. Optional. |
| `OFST`, `DELE` | unknown | Present in some files. Preserve or skip by size. |

The header record's flags are also the file flags. `0x00000001` marks a master file. `0x00000080` marks a localized plugin. The file extension is not authoritative; the flag is. Other bits should be preserved even when their meaning is unknown.

`HEDR` is not a complete iteration bound: its record count includes groups as well as records. Iterate until the file or the enclosing group is exhausted. The original engine treats version `1.34` as the newest supported version and warns above it; Fallout 3 content can be older. Read the float, log it, and do not hard-code one value.

### Common record header

Fallout 3/New Vegas records use a 24-byte header:

| Offset | Type | Name |
| --- | --- | --- |
| 0 | `char[4]` | Signature, for example `CELL`, `LAND`, `STAT`, `REFR`. |
| 4 | `u32` | Data size. Excludes this header. |
| 8 | `u32` | Flags. |
| 12 | `u32` | FormID. |
| 16 | `u32` | Revision / version-control value. Usually zero. |
| 20 | `u16` | Form version. Fallout 3/New Vegas records use 15 in practice. |
| 22 | `u16` | Unknown. Usually zero. |

The important record flags for a reader are:

| Flag | Meaning |
| --- | --- |
| `0x00000001` | Master file, on the `TES4` header record. |
| `0x00000020` | Deleted. |
| `0x00000400` | Persistent reference / quest item. |
| `0x00000800` | Initially disabled. |
| `0x00001000` | Ignored. |
| `0x00008000` | Visible when distant. |
| `0x00040000` | Record data is compressed. |

Flag meanings are contextual by record type. Keep the raw `u32` and let typed record code interpret it later.

### Groups

A group header is also 24 bytes, but the fields have different meanings:

| Offset | Type | Meaning |
| --- | --- | --- |
| 0 | `char[4]` | Always `GRUP`. |
| 4 | `u32` | Group size, including this header. |
| 8 | `u32` | Label. A record type, a FormID, or packed grid coordinates depending on group type. |
| 12 | `i32` | Group type. |
| 16 | `u32` | Revision / date stamp. |
| 20 | `u16` + `u16` | Remaining version-control and unknown bytes. |

Group types:

| Type | Label | Meaning |
| --- | --- | --- |
| 0 | four-character record signature | Top-level type group. |
| 1 | `WRLD` FormID | World children. |
| 2 | `i32` | Interior cell block. |
| 3 | `i32` | Interior cell sub-block. |
| 4 | packed `i8` grid coordinates | Exterior cell block. |
| 5 | packed `i8` grid coordinates | Exterior cell sub-block. |
| 6 | `CELL` FormID | Cell children container. |
| 7 | `DIAL` FormID | Topic children. |
| 8 | `CELL` FormID | Cell persistent children. |
| 9 | `CELL` FormID | Cell temporary children. |
| 10 | `CELL` FormID | Cell visible-distant children. |

Groups nest. Top-level groups normally hold one record type each, but `WRLD`, `CELL`, and `DIAL` introduce child groups. The cell hierarchy is a container inside a container:

```text
CELL
  GRUP type 6 (cell children, label = CELL FormID)
    GRUP type 8 (persistent children)
    GRUP type 9 (temporary children: LAND, PGRD, placed references)
    GRUP type 10 (visible-distant children)
```

Do not assume a type 6 group holds records directly. The original engine walks into it and then expects the type 8/9/10 child groups. Empty child groups may be absent. For an exterior worldspace cell, the path starts:

```text
WRLD record
  GRUP type 1 (world children, label = WRLD FormID)
    GRUP type 4 (exterior block, grid coordinates)
      GRUP type 5 (exterior sub-block, grid coordinates)
        CELL record
          GRUP type 6 (cell children)
```

Group size is the safe recursion bound. Reject a group smaller than 24 bytes, a group that extends past its parent or the file, or a nesting depth that grows without consuming input.

### Subrecords

A record's data is a sequence of subrecords:

| Offset | Type | Meaning |
| --- | --- | --- |
| 0 | `char[4]` | Subrecord signature, for example `EDID`, `FULL`, `DATA`, `MODL`. |
| 4 | `u16` | Data size. |
| 6 | bytes | Data. |

If a subrecord is larger than 65,535 bytes, it is preceded by an `XXXX` subrecord whose data is a `u32` real size. The following subrecord then has a size of zero, and its actual size comes from `XXXX`. This is rare in Fallout 3/New Vegas but should be handled defensively. There is no padding, and zero-length subrecords are legal.

Subrecord meaning is `(record signature, subrecord signature)`. A generic container layer should expose raw signature/size/data triples and let record-specific parsers interpret them. It should not drop unknown subrecords silently when a caller asks for the raw record.

### FormIDs and masters

A FormID is a `u32`: the low 24 bits are an object ID, and the high 8 bits identify the plugin that defines it. Inside a plugin file, the high byte is an index into that plugin's `MAST` list, not the final load-order slot:

| Stored high byte | Meaning |
| --- | --- |
| `0` | First entry in `MAST`. |
| `1` | Second entry in `MAST`. |
| ... | ... |
| `n - 1` | Last of `n` masters. |
| `n` | The plugin itself. |

The original engine remaps the high byte to the load-order index assigned to that master (or to the current plugin) when the record is read. A plugin with two masters, for example, can contain `0x00xxxxxx` (first master), `0x01xxxxxx` (second master), and `0x02xxxxxx` (its own records). At runtime those become the compile indices assigned by the load order.

Master filenames are compared case-insensitively. Missing masters are reported by the original engine and the affected records fall back to the current plugin's index; for our first slice, treat a missing master as a hard load error with the filename in the message. `DATA` is an eight-byte size value and is not the master index.

A FormID of zero is not universally invalid: the `TES4` header and some `GMST` records use it. Do not use zero as a global "null record" test.

### Compression

If a non-group record has flag `0x00040000`, its data is:

```text
u32 uncompressed size
u8  compressed payload[...]
```

The compressed payload is a zlib stream (the zlib wrapper, not raw deflate). The `u32` size is the size of the decompressed subrecord stream, not the compressed size. The record's data size includes the four-byte size prefix. The record header itself is never compressed.

Inflate into a buffer of exactly the declared size and require the stream to end cleanly after producing that many bytes. Treat zlib errors, truncation, and extra output as record failures. The original engine decompresses lazily, caches one decompressed record buffer, and frees it when moving on; a modern reader can do the same or decompress only the records it actually visits.

The compression bit is ignored on `GRUP`; groups are not compressed.

### Localized strings

The format supports a localized mode through flag `0x00000080` on the `TES4` header. When that flag is set, string-typed subrecords hold a `u32` string ID instead of inline text. The text lives beside the plugin in language-named tables:

```text
<plugin>_<language>.STRINGS
<plugin>_<language>.DLSTRINGS
<plugin>_<language>.ILSTRINGS
```

The table layout is an 8-byte header (`u32` count, `u32` data size), then a directory of `(u32 string ID, u32 offset)` pairs, then the data area at `8 + count * 8`. Offsets are relative to the data area. `.STRINGS` entries are null-terminated bytes. `.DLSTRINGS` and `.ILSTRINGS` entries have a `u32` length that includes the terminating null, followed by that many bytes.

Language selection comes from the game configuration or the filename suffix, not from the plugin header. Which subrecord types become IDs is schema-dependent; examples include name and description fields such as `FULL` and `DESC`, but a reader must know the record schema to decide.

Fallout: New Vegas base content does not use this path. Its text is stored inline in subrecords, normally as Windows-1252 bytes with a null terminator, and the original engine's Fallout 3/New Vegas loaders read those fields as bytes. The localized path is still part of the container format and must be detected. For the first slice, a loud "localized plugin not supported yet" error is better than silently decoding string IDs as text. If localized data becomes a target, add a string-table resolver behind the same subrecord API.

## Required data

The container layer needs to expose, at minimum:

| Value | Why |
| --- | --- |
| Plugin flags, `HEDR` version, record count, next object ID | Validate the file and log what is loaded. |
| Author, description | Diagnostics and provenance. |
| Ordered master filenames | Resolve file-local FormID high bytes. |
| Record signature, data size, raw flags, FormID, revision, form version, file offset, data slice | Feed typed parsers and debug tooling. |
| Group signature, size, label, type, header offset, nesting path | Walk records and locate cell/world children. |
| Subrecord signature, size, data slice | Generic access; typed parsers interpret. |
| Decompressed record buffer when the compressed flag is set | Make the subrecord stream look ordinary. |
| A FormID resolver with a load-order context | Convert file-local IDs to runtime IDs. |

The container layer should not own record-specific parsing. It should preserve raw bytes so a later `CELL`, `LAND`, `STAT`, or `REFR` parser can read the same record without a second pass over the file.

## What the first slice needs

1. Open a plugin, verify the `TES4` signature, parse the header record, and store its masters and flags.
2. Build a load-order context. For base-game-only testing, `FalloutNV.esm` has no masters and its own records use high byte `0`; implement the general master mapping anyway so DLC masters work later.
3. Walk top-level groups and records with a bounded iterator. Track the group path and skip unknown record types by size.
4. Parse record headers and expose flags, FormID, form version, raw data, and file offset.
5. Provide a subrecord cursor that handles 16-bit sizes, `XXXX` extended sizes, zero-length data, and bounds checks.
6. Decompress records on demand when flag `0x00040000` is set, with a strict size and zlib check.
7. Locate one exterior worldspace cell through the `WRLD` -> world children -> exterior block -> exterior sub-block -> `CELL` path, then descend into its type 6 cell-children container to reach `LAND` and placed references.
8. Reject or clearly warn on localized plugins for now; base-game content is inline text.
9. Keep the parser zero-copy where practical. The base master is large, and copying every subrecord into owned buffers wastes memory before any rendering happens.
10. Cover the container with synthetic fixtures: minimal header, nested groups, compressed record, `XXXX` subrecord, truncated header, group that overruns its parent, and a missing master.

No writing, saving, ESL/light-master handling, or localized string-table support is needed for the first slice. Those can sit behind the same container API later.

## Edge cases

- A record or group that claims a size past the end of the file or past its enclosing group. Reject rather than clamp silently.
- A group smaller than its 24-byte header, or a group whose payload does not exactly fill the declared size.
- Recursive or deeply nested groups that consume no bytes. Bound the depth and require forward progress.
- Truncated record or subrecord headers at EOF.
- Zero-length subrecords, including empty strings and sentinel fields.
- `XXXX` followed by a missing or zero-sized target subrecord.
- Compressed record with a wrong decompressed size, corrupt zlib stream, or trailing output.
- Compression flag set on a group. Ignore it; groups are not compressed.
- FormID high byte outside the master list. The original engine falls back to the current plugin; we should warn and either do the same or fail the load.
- FormID zero in a record that legitimately uses it. Do not reject globally.
- Duplicate FormIDs across plugins. In load order the later plugin overrides the earlier one; the container layer should not merge records.
- Deleted and ignored records. Keep them parseable, but typed/runtime code may skip them.
- Cell block and sub-block labels are coordinates, not FormIDs. Reading every group label as a FormID corrupts cell traversal.
- Type 6 cell-children container with missing or empty type 8/9/10 child groups.
- Inline strings that are not null-terminated within their subrecord, or that contain Windows-1252 bytes above `0x7F`. Use the declared size and do not validate as UTF-8.
- Localized flag set but the matching string tables are absent. Fail with the expected table name.
- Header record itself marked compressed. Not expected in Fallout 3/New Vegas; reject rather than guessing.

## Uncertainties

- Public sources disagree on whether Fallout 3/New Vegas ever set the localized flag. The shipped content we target is inline text and the original engine's Fallout 3/New Vegas loaders read it inline. Treat localized plugins as a separate, deferred path until real localized data is available to test.
- `HEDR` version values vary between Fallout 3-era files, New Vegas files, and patched/updated masters. The safe rule is to read the float, log it, and warn above `1.34` rather than branch on an exact value.
- Public group documentation describes type 6 as holding cell-child records, while the original engine's traversal treats it as a container for the type 8/9/10 groups. Follow the size fields and the observed structure; do not assume the short description is literal.
- The exact meaning of the group header's last eight bytes is not needed for this slice. Preserve them.
- The `XXXX` extended-size path is rarely exercised by Fallout 3/New Vegas data. Implement it, but expect fixture tests to be the main coverage until a real example appears.
- Whether every string-typed subrecord becomes an ID in localized mode is schema-dependent. xEdit tracks this per field, not by a blanket rule.

## Sources

- fopdoc, Fallout: New Vegas record format: <https://tes5edit.github.io/fopdoc/FalloutNV/Records.html>
- fopdoc, Fallout: New Vegas groups: <https://tes5edit.github.io/fopdoc/FalloutNV/Groups.html>
- fopdoc, Fallout: New Vegas `TES4` header record: <https://tes5edit.github.io/fopdoc/FalloutNV/Records/TES4.html>
- ReverseEngineering.wiki, Bethesda plugin container: <https://reverseengineering.wiki/index.php/Format:Bethesda_plugin_(ESP,_ESM,_ESL)>
- ReverseEngineering.wiki, localized string tables: <https://reverseengineering.wiki/index.php/Format:Bethesda_localized_strings_(STRINGS,_DLSTRINGS,_ILSTRINGS)>
- Observed behaviour of the original engine's loader: header parsing, group traversal, FormID remapping, zlib record inflation, and inline string reads. No original source was copied.
