# 0010: Own-format save model

## Status

Accepted. Phase 4 decision, 2026-12-10.

## Context

OpenFNV needs save/load behaviour equivalent to Fallout: New Vegas without reading, writing or converting the original `.fos` format. Static data is rebuilt from the plugins; only mutable state needs to persist.

## Decision

- The save is a single `.ofsave` file in a per-user OpenFNV save directory.
- State is stored as deltas from the loaded plugin data. Static forms, terrain, navmesh, models, textures, dialogue text, script bytecode and derived caches are rebuilt, not copied.
- Forms are identified by origin plugin plus 24-bit object ID, never by compile index. Runtime-created objects use persisted runtime IDs.
- The container has a versioned header, ordered chunks, per-chunk compression and CRC-32, a whole-file SHA-256, bounded decoding and explicit size limits.
- Writes are atomic: temporary file, flush, rename, then backup rotation.
- `autosave`, `quicksave` and `systemsave` are single rolling slots. Manual saves are numbered.
- A load blocks when a required master or form is missing. Unresolved optional keys warn and are dropped.
- Unknown optional chunks are preserved verbatim on re-save.
- Playtime pauses in menus and the console, pending an oracle check.
- Autosave waits for the save barrier. A non-modal menu autosave is added only if the oracle shows the original does it.
- `.fos` is never read, written, converted or hashed by OpenFNV. The retail game may write and load its own `.fos` as an opaque oracle artifact; the harness never opens it.
- Equivalence is tested by state transplant and by comparing observable behaviour against the opaque retail checkpoint.

## Consequences

The save format is ours and can evolve through explicit schema versions. Save size stays tied to changed state, not the full world. Missing content fails loudly for required data and degrades explicitly for optional data. No original save file enters the repository.
