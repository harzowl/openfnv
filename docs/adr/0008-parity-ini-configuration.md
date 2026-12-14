# 0008 Read the original INI configuration during parity

- **Status:** Superseded by [0016](0016-own-settings-and-ini-provenance.md)
- **Date:** 2026-12-13

## Context

ADR 0002 chose per-app TOML settings and treated the original INI files as evidence only. Parity changes that requirement. The retail game reads `Fallout.ini`, `FalloutPrefs.ini` and `FalloutCustom.ini`, applies its own precedence and built-in defaults, and lets console commands and scripts change INI keys during a session.

If OpenFNV reads a separate TOML file, the retail oracle and our engine start from different inputs. A mismatch in option handling then hides behind a mismatch in configuration, and console or script changes cannot be compared at all.

The platform directory rules and atomic writes for OpenFNV's own data do not depend on where game settings come from.

## Decision

- During parity, the game reads and writes the original Fallout INI files as its configuration. It reproduces the retail file set, precedence, defaults and observable write behaviour.
- Console and script commands that read or change an INI key act on the same settings and persist the same way as the original.
- Plugin activation uses the original game's activation inputs during parity.
- OpenFNV does not add a separate TOML game-settings schema during parity. A TOML game-settings layer is a post-parity decision that supersedes this ADR. Engine settings such as paths and diagnostics are separate; see [ADR 0015](0015-engine-settings-generation.md).
- Platform config, data and cache directories for OpenFNV's own files still use `etcetera`. The directory rules in ADR 0002 remain in force.
- Use a maintained INI reader when it reproduces the retail format. If none does, write the smallest reader that matches the observable behaviour and test it against the retail files.

## Alternatives

- Keep TOML as the game settings source. It gives a clean schema, but changes the inputs the oracle sees and makes INI-driven behaviour unprovable.
- Read both and merge them. It creates a precedence the original does not have and a second place for configuration bugs.
- Read the INI files but never write them. Console changes and settings round-trips would diverge from the original.

## Consequences

The retail oracle and OpenFNV share the same configuration files, so option behaviour can be compared directly. INI writes must preserve layout, ordering, comments and unknown keys. `figment` and TOML settings stay unused for game settings until parity ends. ADR 0002 is superseded for the settings source, but its platform directory and atomic-write rules remain in force.
