# 0008: Settings are OpenFNV TOML

## Status

Accepted. User decision on 2026-12-09.

## Context

The original game reads `Fallout.ini`, `FalloutPrefs.ini`, an optional custom INI, registry values, `GMST` records and defaults built into the executable. Those files are the authority for which settings exist, what they default to and how they affect behaviour.

Parity is about observable behaviour, not about preserving the original's configuration file format. Reimplementing INI parsing, writing, launcher presets and migration rules would add a second configuration system and make the player's settings depend on files we do not own.

## Decision

- `openfnv.toml` is the only runtime settings file. It is typed, documented and versioned with OpenFNV.
- The original INI files are a reference source. They tell us which options exist, their defaults, their precedence and their consumers. We reproduce the effects, not the files.
- OpenFNV does not read or write `Fallout.ini`, `FalloutPrefs.ini` or `FalloutCustom.ini` as its configuration, and INI file fidelity is not an acceptance requirement.
- Every original option that changes observable behaviour is carried as a TOML setting. Options whose only consumer is the original launcher, installer or editor are documented but need not be exposed.
- Plugin activation is a structured TOML section, not a mirrored INI key. GMST values come from the original data, and persistent player-facing GMST overrides are not part of the settings schema. Localisation configuration is deferred until that surface is mapped; when it lands it will also be structured TOML.
- The data audit reports the original values it finds as evidence. Importing them to seed a TOML file is optional tooling, not a parity deliverable.
- Console and script functions that read or set an INI key remain an observable part of the original game. If base-game content depends on them, they act on the session settings view; they still never write the original files.

## Consequences

There is one settings system to document, validate and test. Settings can use clear names and types instead of the original's prefixes and sections. Each carried option still needs an oracle check for its default and effect. No migration tool is required for parity.
