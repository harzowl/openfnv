# BSA archives

Fallout: New Vegas ships assets in BSA archives, version `0x68`. The reader indexes the archive once and reads file bytes on demand. The code is in [`openfnv-formats-bsa`](../../crates/openfnv-formats-bsa/).

## Header

The header is 36 bytes, little-endian:

| Offset | Size | Field                                            |
| ------ | ---: | ------------------------------------------------ |
| 0x00   |    4 | signature `BSA\0`                                |
| 0x04   |    4 | version, `0x68`                                  |
| 0x08   |    4 | folder-record offset, `0x24`                     |
| 0x0c   |    4 | archive flags                                    |
| 0x10   |    4 | folder count                                     |
| 0x14   |    4 | file count                                       |
| 0x18   |    4 | folder-name bytes, excluding the length prefixes |
| 0x1c   |    4 | file-name bytes, including NUL terminators       |
| 0x20   |    2 | content-type flags                               |
| 0x22   |    2 | padding                                          |

Archive flags that change how bytes are read: `0x1` folder names, `0x2` file names, `0x4` compressed by default, `0x100` embedded names in each data block. `0x40` marks an Xbox 360 archive; this reader rejects it.

## Layout

1. Header.
2. Folder records, 16 bytes each.
3. For each folder: its name when the folder-name flag is set, then its file records.
4. File-name table when the file-name flag is set.
5. File data.

The folder name is interleaved with that folder's file-record block; it is not a single table after every file record. The reader was checked against a retail archive.

## Records

A folder record is a 64-bit folder hash, a 32-bit file count and a 32-bit offset into the file-name table. The reader builds its own index and does not rely on that offset.

A file record is a 64-bit file hash, a 32-bit size word and a 32-bit data offset. The size word holds the on-disk payload length in its low 30 bits. Bit `0x40000000` toggles compression and bit `0x80000000` marks a secondary archive; the offset uses its low 31 bits.

## Compression

The record's compression bit is a toggle against the archive default (`0x4`). A compressed payload is a four-byte uncompressed size followed by a zlib stream. The reader caps the decoder at the declared size and rejects a length mismatch. A declared size above 64 MiB is rejected before the decoder starts.

## Limits

- An archive header may declare at most 1,000,000 folder records and 10,000,000 file records.
- Header counts, folder-name bytes and file-name bytes are checked against the archive length before their tables are allocated. The file-name table is capped at 64 MiB.
- A compressed payload may inflate to at most 64 MiB; a larger declaration fails with `DecompressedTooLarge` before allocation.
- A file record's payload offset and size must fit inside the archive before the payload buffer is allocated. An embedded-name prefix must fit inside its record.

## Embedded names

When archive flag `0x100` is set, every data block starts with a one-byte length and that many bytes of the full path. The file record's size includes the prefix. The reader subtracts it before reading or decompressing the payload.

## Name hashes

The 64-bit hash stores four prefix bytes and a 32-bit rolling value:

| Byte | Field                       |
| ---- | --------------------------- |
| 0    | last character              |
| 1    | second-to-last character    |
| 2    | length before the extension |
| 3    | first character             |
| 4..7 | rolling hash                |

The rolling hash is `hash * 0x1003F + byte` over the middle of the name. A file hash hashes the stem and adds the extension's rolling hash. The extension also adjusts the prefix bytes. Known vectors are tested in the crate, including `foo.dds`, `foo.nif`, `foo.kf`, `foo.wav` and `race_sex_menu.xml`.

Names are lower-case and use backslashes. Folder-name lengths include the NUL terminator. The file-name table is a run of NUL-terminated root names in folder and file order; trailing NUL padding is accepted.

## Reader

```rust
use openfnv::formats::bsa::{Archive, ArchivePath};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let archive = Archive::open("Fallout - Misc.bsa")?;
    let path = ArchivePath::parse("menus\\main\\hud_main_menu.xml")?;

    if let Some(entry) = archive.find(&path) {
        let _bytes = archive.read_entry(entry)?;
    }

    let _files = archive.list_all();
    Ok(())
}
```

## Tests

- Synthetic archives cover uncompressed files, compressed files, embedded names, omitted folder names, omitted file names, bad signatures, unsupported versions, Xbox archives and truncated data.
- Hardening tests cover absurd header counts and name tables, truncation at header and record boundaries, oversized payload ranges, embedded names larger than their records, the decompression limit, layout round-trips and seeded byte mutations.
- The real-archive test runs only when `OPENFNV_GAME_DATA_DIR` points at a legally owned installation. No game data is committed.
