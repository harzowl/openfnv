# 0003: Asset source and path contract

## Status

Accepted.

## Context

Meshes, textures, sounds, and interface files live in BSA archives or as loose files under the data directory. Loaders should not know which.

Bevy's `AssetReader` is async and not object-safe, so the format crate cannot use it directly. Mods are out of scope for the first slice, but the contract has to leave room for them, including later DLLs and script extenders.

## Decision

- `AssetPath` is a newtype for a canonical, root-relative path: lower-case, backslash separators. `AssetPath::parse` folds `/`, strips one leading `data\`, rejects absolute paths and `..`, and owns the result.
- `AssetSource` lives in `openfnv-formats`, is synchronous, and is `Send + Sync`.
- `AssetSource::new(data_dir, archives, loose_override)` takes an explicit, ordered archive list. The app builds that list. For the base slice it scans `Data/*.bsa` and sorts by name. Later it reads the original archive list and the BSA for each active plugin.
- `open(&AssetPath) -> Result<Option<Arc<[u8]>>, AssetError>` is the only place precedence is applied. A loose file wins when `loose_override` is set; otherwise the first archive in order wins. Not found is `Ok(None)`.
- `exists` and `locate` use the same resolution order. `locate` is diagnostic and never changes selection.
- Each archive builds its hash index once at load. File bytes are cached in a bounded LRU keyed by `AssetPath`, with a configurable budget (start at 256 MiB). A hit returns an `Arc` clone, so callers share one copy.
- The cache belongs to one `AssetSource`. The data directory and archives must not change while it lives; rebuild the source if they do. That keeps a hit identical to a miss.
- Compressed BSA entries are inflated per file, bounded by the recorded size. A bad archive is logged and skipped; it must not take down the source.
- `AssetError` is a typed enum for I/O, bad archives, bad paths, decompression, and unsupported versions. Missing files are not errors.
- Bevy integration is a thin `AssetReader` adapter in `openfnv-engine` that returns an in-memory reader over the `Arc`. Add it when rendering lands; the sync source stays usable in tests and the cell loader.
- Mods, DLLs, and script extenders are later. No base-game-only assumption belongs in `AssetSource`; the source list and resolution order are data.

## Consequences

Every loader sees one path type and one lookup order. Tests use a temp directory and synthetic archives, no GPU. The cache is safe because inputs are immutable for the life of a source. The async adapter does not leak into the parser.
