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

- The primary source is the public GECK **Complete List of GameSettings**. The generated table carries every documented setting, its type, default and provenance.
- Plugin `GMST` records still win over the table. Session `setgs`/script overrides win over both.
- Canonical GMST Editor IDs are used as-is for lookup, scripts, conditions, console and plugin records. GMSTs do not get snake_case aliases at this stage; internal Rust fields may still use snake_case, but the public key is the original ID.
- `s*` strings are read from the player's install at runtime. The repository does not vendor original game text.
- The executable extractor remains a fallback for settings absent from the GECK table and a check for string values. It does not require the player to launch the game.
- Missing settings fall back to a documented public default only where one exists; otherwise the name is reported unresolved.

### Substitutes and Bink

- Own shader implementations target the retail result.
- SpeedTree and FaceGen use independent substitutes, but they must pass the same small L4 visual tolerance as the original. A substitute is not a blanket known difference.
- The Bink intro uses the GPL-3.0-or-later `infinitier_bik_decoder` crate for Bink 1 video and audio, behind an OpenFNV-owned movie boundary. No licensed RAD runtime is used. The intro is not recorded as a known difference.
- The crate is a codec dependency, not another game implementation. If it cannot decode the shipped intro correctly, the fallback is our own decoder.
- If a substitute or the Bink path cannot meet its gate, that area blocks the release claim instead of being silently accepted.

### Languages

- All eight shipped PC languages are in scope: English, French, German, Italian, Spanish, Czech, Polish and Russian.
- Localized content is read from localized plugins, `.STRINGS`/`.DLSTRINGS`/`.ILSTRINGS` tables, `_lang.esp` plugins, fonts and voice archives.
- Japanese is console-only in the original release. It is out of scope unless the user supplies the data and explicitly extends the scope.

## Consequences

The oracle has a named build and order. GMST defaults come from the public GECK table, and strings come from the player's install, so the repository stays free of original text. Substitutes and the Bink decoder carry real gates instead of being excused. The language matrix is the eight PC languages.
