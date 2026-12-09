# BSA archives and virtual path resolution

## Overview

A BSA is a single file with a fixed header, an array of folder records, the file
records for each folder, optional name tables, and then the raw file data. The
engine never needs to read the whole archive: it reads the header and record
tables once, keeps an index, and slices the data on demand. Path lookup is a
two-stage hash (`folder`, then `file`), and the public contract should hide all
of that behind one virtual asset source.

### Container layout

In order:

1. header (36 bytes)
2. folder records, `folderCount` of them, 16 bytes each
3. file record blocks, one per folder, in folder order
4. folder name table, only if archive flag `0x1` is set
5. file name table, only if archive flag `0x2` is set
6. file data, in file record order

The version that ships with the base game is `0x68` (104). The engine should
accept `<= 0x68` for our scope and reject anything else with a clear error.

Version `0x68` is little-endian in the base game. Archive flag `0x40` marks an
Xbox 360 archive, where numbers and 64-bit hashes are byte-swapped; we can
reject that flag for the first slice.

### Header

All fields little-endian:

| Offset | Size | Field | Notes |
| --- | --- | --- | --- |
| 0x00 | 4 | signature | ASCII `BSA\0`, i.e. `0x00415342` little-endian |
| 0x04 | 4 | version | `0x68` for the base game |
| 0x08 | 4 | folder offset | `0x24` |
| 0x0c | 4 | archive flags | see below |
| 0x10 | 4 | folder count | |
| 0x14 | 4 | file count | |
| 0x18 | 4 | folder name bytes | sum of the length-prefixed folder names |
| 0x1c | 4 | file name bytes | includes the NUL terminators |
| 0x20 | 2 | file flags | content type bits |
| 0x22 | 2 | padding | |

Archive flags:

| Bit | Meaning |
| --- | --- |
| `0x1` | folder names are present |
| `0x2` | file names are present |
| `0x4` | files are compressed by default |
| `0x8` | retain folder names (cache hint only) |
| `0x10` | retain file names (cache hint only) |
| `0x20` | retain file name offsets (cache hint only) |
| `0x40` | Xbox 360, big-endian numbers and hashes |
| `0x80` | retain strings during startup (cache hint only) |
| `0x100` | each data block is prefixed with its full path (version `0x68` only) |
| `0x200` | Xbox 360 XMem compression |

Only `0x1`, `0x2`, `0x4` and `0x100` change how bytes are read. The `0x8`..`0x20`
and `0x80` flags are cache hints from the original loader; our reader can ignore
them and always build its own index.

File flags (content type, `u16`): meshes `0x1`, textures `0x2`, menus `0x4`,
sounds `0x8`, voices `0x10`, shaders `0x20`, trees `0x40`, fonts `0x80`,
miscellaneous `0x100`. A caller can request a content type and the resolver
should prefer archives that declare it, but fall back to any archive that has
the hash. That fallback matters because loose archives and newer files are not
always tagged correctly.

### Folder and file records

Every record is 16 bytes.

Folder record:

| Size | Field |
| --- | --- |
| 8 | folder name hash |
| 4 | file count |
| 4 | offset to this folder's file records |

File record:

| Size | Field |
| --- | --- |
| 8 | file name hash |
| 4 | size and flags |
| 4 | data offset |

In the size field the low 30 bits are the uncompressed size, `0x40000000` is the
per-file compression toggle, and `0x80000000` is a secondary-archive marker
that the original loader stores in the same word. Mask it off when reading size
and offset; never treat the raw 32-bit value as a byte count.

The `0x40000000` bit is a toggle, not an absolute flag:

- archive flag `0x4` set (compressed by default): file bit set means *not*
  compressed;
- archive flag `0x4` clear: file bit set means compressed.

The folder's `offset` is the absolute byte position of its file record block.
The original loader reads folders sequentially, so treat the offset as a
validation/seek hint rather than the primary traversal mechanism.

Folder records are sorted by 64-bit hash, and each folder's file records are
sorted by 64-bit hash. A reader may binary-search on disk, but building an
in-memory `HashMap<PathKey, Record>` once is simpler, allows duplicate handling,
and removes the need to trust the archive's sort order. I would do the map.

### Name tables

If flag `0x1` is set, the folder name table is `folderCount` entries, each a
one-byte length followed by that many bytes. The bytes are lower-case and use
backslashes, with no trailing separator. The length counts the trailing NUL. A
zero length is valid retail data for a root-level folder; treat it as an empty
name, not as a corrupt record.

If flag `0x2` is set, the file name table is one run of NUL-terminated names,
lower-case, in the same folder/file order as the records. It stores only the
root file name, never the folder path. Read exactly `fileCount` names; retail
archives may pad the rest of the table with NUL bytes, but any other trailing
data is malformed.

An uncompressed file record with a zero size word is a valid empty file. Only
compressed records need the four-byte uncompressed-size word.

Name tables are diagnostic and enumeration data. Lookup must work even when
they are absent, because the hashes are all that is required to find a record.
When names are present, use them to verify a hash match: a collision should log
the two names and fall through to the next archive rather than return the wrong
file.

### Compression and data blocks

For an uncompressed file, data starts at `offset` and runs for `size` bytes.

For a compressed file the block is:

1. `u32` original uncompressed size
2. a zlib stream

Decompress lazily on first read. Validate the decompressed length against the
recorded size; a mismatch is a corrupt archive, not a short read.

If archive flag `0x100` is set, every data block begins with a one-byte length
and that many bytes of full path before the payload. Version `0x68` is the only
version where this flag is meaningful; older versions clear it.

### Hashing

Each folder and file record holds an 8-byte hash. Write it as four prefix bytes
followed by a 32-bit rolling value, in little-endian order:

| Byte | Prefix field |
| --- | --- |
| 0 | last character |
| 1 | second-to-last character |
| 2 | length of the hashed string (before the extension) |
| 3 | first character |
| 4..7 | rolling hash, `u32` |

All characters are lower-cased ASCII before hashing.

The rolling value uses the classic Bethesda multiplier `0x1003F`:

```text
hash = (hash * 0x1003F + byte) mod 2^32
```

But it does not cover the whole string. The prefix already encodes the first
character, the last two characters and the length, so the rolling part covers
only the middle:

- a string of 1–3 characters has a rolling value of zero and is identified by
  the prefix alone;
- for a longer string, hash the characters at indices `1 .. len-3` inclusive,
  i.e. skip the first character and the last two.

Folders: hash the whole lower-case folder path with backslashes as separators,
for example `textures\effects`.

Files: hash the stem (file name without extension) the same way as a folder,
then *add* a separate rolling hash of the extension, including the dot, for
example `.dds`. It is the sum of two independent rolling values, not one hash
over the concatenated string. The extension also feeds a three-bit extension
index into the high bit of the first character, the last character and the
second-to-last character, so `foo.nif` and `foo.dds` get different prefix bytes
even when the stems match. The original table covers the common content types
(empty, `.nif`, `.kf`, `.dds`, `.wav`, `.adp`); we should reproduce it exactly
and treat anything else as index zero.

A file hash is all zero when the stem is empty, the stem is 260 or more bytes,
or the extension is 16 or more bytes. Reject such records rather than look them
up.

To resolve a path:

1. split into folder path and file name plus extension;
2. hash the folder path and find the folder record;
3. hash the file name and find the file record within that folder;
4. if names are loaded, verify the name before accepting the match.

The original engine additionally uses the hash prefix to short-circuit
comparisons (length and a couple of characters before the full 64-bit compare).
That is an optimisation, not part of the contract.

### Path normalisation

The virtual namespace is rooted at the game's `Data` directory. There is one
canonical form:

- relative to `Data`, never absolute;
- backslash separators;
- lower-case;
- no drive letter, no leading separator, no leading `data\`;
- no `.` or `..` segments.

The original loader accepts several sloppy forms and normalises them before
hashing:

- skips a drive prefix such as `C:`;
- drops one leading backslash;
- drops a leading `Data\` or `data\`;
- lower-cases the result;
- in a texture-specific helper, optionally drops a leading `textures\` as well.

A normalised type in the engine should own all of this. Parsers and loaders
should never do ad-hoc `replace('\\', '/')` or `to_lowercase()` on their own.
Construct the path once, reject anything that escapes the root, and hash the
canonical bytes.

Forward slashes from our own code and from cross-platform data should be folded
to backslashes at construction. Hashing must operate on the folded form.

### Archive priority

The loader keeps an ordered list of open archives and returns the first record
it finds. Order is deliberate:

- base-game archives sit at the back;
- update and user archives are inserted in front of the base game;
- later, higher-priority content therefore overrides earlier content.

When the same `folder + file` hash pair exists in more than one archive, the
first archive in priority order wins. This is the BSA-to-BSA override rule; it
is independent of loose files.

Content-type matching has a quirk worth reproducing: the loader first searches
archives whose declared type matches the requested type, then falls back to
archives that do not match. Without the fallback, a mistagged archive silently
disappears.

### Loose files and precedence

The default configuration has both archive use and older-file invalidation on.
With those defaults, a loose file at `Data\<path>` wins over an archive entry.

The mechanism is worth stating because it explains why:

- archive lookup happens before loose-file lookup;
- but when older-file invalidation is on and the entry has not yet been checked,
  the loader looks for `Data\<path>` on disk and marks the archive entry
  invalid if it exists;
- an invalid entry is skipped, so the lookup falls through to the loose file.

In other words, with defaults, precedence is:

1. loose file, if present;
2. first non-invalidated archive match in priority order;
3. not found.

With older-file invalidation off, archives are consulted first and a loose file
is only a fallback when no archive has the path. With archive use off, only
loose files are consulted. The original engine also has a bulk startup pass that
compares loose file write times with the archive's own modification time; that
is an optimisation for invalidation lists, not the per-lookup rule. We should
model the per-lookup rule (presence of the loose file) and keep the bulk pass
out of the first implementation.

For reproducibility, expose these as explicit configuration:

- `use_archives` (default on)
- `loose_files_override` (default on, matching the base-game defaults)
- archive priority order (default: user/update before base game)

Do not bury the choice in load order side effects.

### Lookup contract to expose

The BSA parser belongs in `openfnv-formats`; the engine gets a source abstraction
in the asset layer. The rest of the codebase should only see the abstraction.

Suggested shape:

```rust
/// A canonical, root-relative asset path.
pub struct AssetPath {
    /// Lower-case, backslash-separated.
    raw: String,
}

impl AssetPath {
    pub fn parse(input: &str) -> Result<Self, PathError>;
    pub fn as_str(&self) -> &str;
}

pub struct AssetLocation {
    pub kind: AssetKind,   // Loose | Archived
    pub size: u64,         // uncompressed
    // archive id, offset and compressed flag for diagnostics
}

pub trait AssetSource: Send + Sync {
    /// Resolve and open. NotFound is Ok(None); I/O and corruption are Err.
    fn open(&self, path: &AssetPath) -> Result<Option<AssetReader>, AssetError>;

    /// Cheap existence check using the same resolution order.
    fn exists(&self, path: &AssetPath) -> bool;

    /// Where it would come from, for logs and the debug viewer.
    fn locate(&self, path: &AssetPath) -> Option<AssetLocation>;

    /// Enumerate a folder when both name tables and loose scanning allow it.
    fn list(&self, dir: &AssetPath) -> Result<Vec<AssetPath>, AssetError>;
}
```

`AssetReader` should be an independent `Read + Seek` (or a checked `Vec<u8>`)
that owns its decompression state. Archives are immutable after load, so readers
can be opened concurrently; do not share a cursor.

Rules for the implementation:

- `open` is the only place that applies precedence.
- Normalisation lives in `AssetPath`; hash computation takes `AssetPath`, not a
  raw string.
- `open` returns `Ok(None)` for not-found. Missing files are routine; they must
  not be logged as errors.
- `locate` is diagnostic only and must not change selection.
- Decompression is lazy and bounded by the recorded size.
- The archive layer must not leak record offsets or compression flags into
  callers beyond `AssetLocation`.
- A corrupt archive is an `Err`, and one bad archive should not take down the
  rest of the source; log it and continue if possible.

## Required data

The parser must retain, per archive:

- version and archive flags;
- folder records: hash, file count, file record offset;
- file records: name hash, size, compressed bit, data offset, plus the resolved
  folder path and file name when the name tables exist;
- the archive's declared content-type flags;
- the source path or handle for diagnostics.

It must be able to answer: given a normalised `AssetPath`, is there a record in
this archive, and if so what is its size, offset, compression state and (if
known) real name. It must also support enumeration when names are present.

Tests can be built entirely from synthetic bytes: write a small archive with
two folders, a handful of files, one compressed file, and both name tables.
Then add a second archive containing the same path to exercise priority, and a
loose directory containing the same path to exercise the override. No game data
is needed.

## Edge cases

- Version below `0x68`: same record layout, but the embedded-name flag is not
  valid; clear it.
- Xbox 360 flag `0x40`: reject for the first slice rather than silently reading
  swapped numbers.
- Missing folder or file name table: lookup still works by hash; enumeration
  and name-verified collision handling do not.
- Embedded-name flag `0x100`: skip the one-byte length and path before the
  payload.
- Compression toggle inverted relative to the archive default.
- Zero-size entries: reject.
- Bit 31 of the size word: mask it off; never treat it as size.
- Hash collision, especially short names that rely on the prefix alone: verify
  the real name when available and fall through on mismatch.
- Stem length 260+, extension length 16+, empty stem: zero hash, unusable.
- Case and separator variants, drive prefixes, leading `data\`: normalise to
  one form, then hash.
- Same path in multiple archives: priority order decides.
- Loose file present but older than the archive: by the per-lookup rule it
  still wins; the mtime rule is a separate startup optimisation.
- Folder with zero files: legal, skip it.
- Archive declares the wrong content type: type-mismatched fallback must still
  find it.
- Texture paths that arrive with a leading `textures\`: normalise consistently
  so the same file is not looked up twice under two keys.

## Open questions

- Whether bit 31 of the size word is always a secondary-archive marker or is
  also used for embedded names in some builds. Masking it is safe either way.
- Folder record `offset` in `0x68`: absolute in practice, but some public
  documentation describes a relative form for later versions. Read records
  sequentially by count and use the offset only as a check.
- Exact extension index table. The common set is known, but a definitive list
  should be confirmed against real archives before relying on it for anything
  beyond collision avoidance.
- The bulk invalidation pass (mtime based) and the per-lookup check (presence
  based) can disagree. The per-lookup behaviour is the one that matters for
  file resolution; keep the bulk pass out until there is evidence we need it.
- How the official archive list is composed from configuration is a separate
  bootstrap concern. This report only fixes the ordering rule: higher priority
  first, base game last.

## Sources

- UESP, *Skyrim Mod:Archive File Format* — the `0x68` layout is shared by
  Fallout 3 and Fallout: New Vegas. Header, folder/file records, flags,
  compression and name blocks.
  <https://en.uesp.net/wiki/Skyrim_Mod:Archive_File_Format>
- ReverseEngineering.wiki, *TES4 BSA name hash* — 64-bit prefix layout, the
  `0x1003F` rolling hash, middle-only coverage, and the separate stem/extension
  hashes with the extension index.
  <https://reverseengineering.wiki/index.php/Fact:Bethesda_archive_(BSA_and_BA2)/behavior/TES4_BSA_name_hash>
- Behaviour cross-checked against the original engine.
