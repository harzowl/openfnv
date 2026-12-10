# 0012: Oracle, GMST extraction, substitutes and Bink

## Status

Accepted. Phase 4 decision, 2026-12-10.

## Context

The implementation plan names several decisions that must be settled before Phase 5. This ADR records the ones that are policy, not oracle probes.

## Decision

### Canonical oracle and load order

- The canonical oracle is the retail PC build 1.4.0.525, English data, with the ten official masters.
- The content set is the base game, the four story add-ons, Gun Runners' Arsenal and the four pre-order packs.
- The archive set is 22 files: 21 content archives plus the 83-byte archive-invalidation marker. The oracle manifest records which set each run used.
- The recorded load order is master flag first, then file timestamp, ties by file name: `FalloutNV.esm`, `GunRunnersArsenal.esm`, `LonesomeRoad.esm`, `OldWorldBlues.esm`, `HonestHearts.esm`, `DeadMoney.esm`, `MercenaryPack.esm`, `TribalPack.esm`, `CaravanPack.esm`, `ClassicPack.esm`.
- Probe D2 confirms the retail runtime order. If it differs, the oracle manifest is corrected; the order is not guessed again.

### GMST defaults and strings

- GMST values are resolved from plugin `GMST` records first, then from a private runtime table extracted from the player's `FalloutNV.exe`.
- The extractor reads the key/default initializers at runtime, including the `s*` strings. It does not ship original strings, does not write them to the repository, and does not require the player to launch the game.
- The local decompilation's setting initializers locate the key/default pairs for the canonical build. They are leads for the extractor, not code to copy.
- Extracted values are checked against the plugin records, the public GECK defaults and a small set of oracle probes.
- A different executable build needs its own locator or is unsupported until one is added.
- Missing settings fall back to a documented public default only where one exists; otherwise the name is reported unresolved.

### Substitutes and Bink

- Own shader implementations target the retail result.
- SpeedTree and FaceGen use independent substitutes, but they must pass the same small L4 visual tolerance as the original. A substitute is not a blanket known difference.
- The Bink intro uses an independent decoder. No licensed RAD runtime is used. The intro is not recorded as a known difference.
- If a substitute or the Bink decoder cannot meet its gate, that area blocks the release claim instead of being silently accepted.

### Languages

- All eight shipped PC languages are in scope: English, French, German, Italian, Spanish, Czech, Polish and Russian.
- Localized content is read from localized plugins, `.STRINGS`/`.DLSTRINGS`/`.ILSTRINGS` tables, `_lang.esp` plugins, fonts and voice archives.
- Japanese is console-only in the original release. It is out of scope unless the user supplies the data and explicitly extends the scope.

## Consequences

The oracle has a named build and order. GMST strings come from the player's own executable, so the repository stays free of original text. Substitutes and the Bink decoder carry real gates instead of being excused. The language matrix is the eight PC languages.
