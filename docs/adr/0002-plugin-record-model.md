# 0002: Plugin record model

## Status

Accepted.

## Context

The format crate has to read a plugin, find a worldspace and a cell, and hand typed data to the game without copying the whole master or leaking lifetimes into every caller. The format research fixes the container layout: 24-byte record and group headers, nested groups, file-local FormIDs, zlib-compressed records, and Windows-1252 inline text.

The first slice needs `WRLD`, `CELL`, `LAND`, `REFR`, `STAT`, `MSTT`, `SCOL`, `LTEX`, and `TXST`. Everything else can wait.

## Decision

- `Plugin` owns the file bytes in a `Vec<u8>` and builds a private index of groups and records in one pass. The index stores headers, offsets, and group parents. It does not copy record data.
- Callers ask for a record by `FormId` and get an owned typed value. The public model is one enum:

  ```rust
  pub enum Record {
      Worldspace(Worldspace),
      Cell(Cell),
      Landscape(Landscape),
      Reference(Reference),
      Static(Static),
      MovableStatic(MovableStatic),
      StaticCollection(StaticCollection),
      LandscapeTexture(LandscapeTexture),
      TextureSet(TextureSet),
  }
  ```

  Unknown signatures are skipped at trace level and are not exposed.
- Groups are typed too. `Group` carries a `GroupKind` enum and a `GroupLabel` enum (`Signature`, `FormId`, or `Grid { x, y }`), because the label means different things per kind.
- `FormId` is file-local: the high byte indexes the plugin's master list. `ResolvedFormId` is load-order local. `LoadOrder::resolve` converts one to the other, and nothing rewrites IDs during parsing.
- `LoadOrder` takes an explicit ordered slice of plugins. It checks duplicates, missing masters, masters after dependents, and the 255 limit. The app discovers plugins and reads the active plugin list; formats does not scan directories.
- Text is a `GameString` newtype. It strips one trailing NUL, decodes Windows-1252, and derefs to `str`. Typed records hold `GameString`, not `String` or byte arrays.
- Compressed records are inflated per access into a `Cow<[u8]>`: borrowed when uncompressed, owned when decompressed. There is no cache. The decompressed size is capped at 64 MiB. A bad zlib Adler-32 trailer is logged at debug level and accepted, because shipped data contains them.
- Structural damage returns a typed `FormatError` with an offset. Unknown signatures and subrecords are skipped quietly. Localized plugins return `UnsupportedLocalized` for now.
- Accept plugin version `<= 1.34`; reject higher.

## Consequences

The public API has no lifetimes, no raw record bag, and no reflection. One cell costs an index pass over the plugin plus typed parsing for the records that cell touches.

If reading the whole master into memory becomes a problem, a mmap-backed loader can replace the `Vec<u8>` behind the same API. That call needs the `unsafe` policy in `CONTRIBUTING.md`.
