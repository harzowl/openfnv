# 0016 Own game settings and record original INI names as provenance

- **Status:** Accepted
- **Date:** 2026-12-14

## Context

ADR 0008 made OpenFNV read and write the retail Fallout INI files during parity
so the oracle and the engine share configuration. That couples the engine to
another configuration system, its file layout, precedence and writes, and makes
the player's retail files part of OpenFNV's runtime inputs.

OpenFNV's generated schema already declares documentation, defaults, precedence,
CLI and in-game controls in one place. Original INI keys remain useful evidence
for which settings exist, what they default to and which behaviour they control.

## Decision

- OpenFNV does not read or write `Fallout.ini`, `FalloutPrefs.ini`,
  `FalloutCustom.ini` or retail registry values as configuration.
- Every setting that affects observable behaviour is declared in OpenFNV's
  generated settings schema, including values whose originals live in the
  retail INI files. `openfnv.toml`, `--set`, environment aliases and compiled
  defaults are the only sources.
- Where the original uses a retail INI setting, the schema reproduces its
  default and observable normalization in the setting's semantic effect.
- `#[config(legacy_field = "...")]` records the original setting name for the
  generated reference. It is documentation only; it does not read, validate
  against or change parsing or precedence.
- Console and script commands that change an original INI key, when they land,
  act on the session's settings view and never read or write the retail files.
- Parity scenarios set OpenFNV's schema explicitly or rely on compiled defaults
  that match retail. The oracle may use its own files; the comparison pins the
  equivalent values.
- The platform directory, atomic write and backup rules from ADR 0002 and the
  schema generation rules from ADR 0015 remain in force.

## Alternatives

- **Read the retail INI files during parity.** It keeps one input file set, but
  adds a second configuration system, handles files OpenFNV does not own and
  makes runtime behaviour depend on the player's retail configuration.
- **Import retail INI values once into `openfnv.toml`.** A separate converter
  can be useful later, but it does not belong in runtime configuration and
  cannot stay in sync without becoming a loader.

## Consequences

ADR 0008 is superseded. OpenFNV owns one settings schema for engine and
gameplay options, and original INI names survive as documentation metadata.
Behaviour changes when a player edits only the retail INI; OpenFNV relies on its
own schema and matches retail defaults unless a test sets a value explicitly.
