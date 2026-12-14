# 0002 Settings and platform directories

- **Status:** Superseded by [0015](0015-engine-settings-generation.md) and [0016](0016-own-settings-and-ini-provenance.md)
- **Date:** 2026-12-13

## Context

OpenFNV is a modern Rust application, not a copy of the original launcher or its INI machinery. The original game reads `Fallout.ini`, `FalloutPrefs.ini`, an optional custom INI, registry values, GMST records and defaults built into the executable. Those files are the authority for which options exist and what they default to. They are not our configuration format.

Each executable needs its own settings and its own writable files. Paths must follow the platform convention on Linux and Windows, with macOS planned. Hand-rolled path and config code is a portability and maintenance risk.

## Decision

- Each app has its own TOML settings file in the platform config directory:
  - game: `openfnv.toml`
  - editor: `openfnv-editor.toml`
  - launcher: `openfnv-launcher.toml`
  - additional tools: `openfnv-<tool>.toml`
- Settings are typed, documented and versioned with the app. Unknown keys warn; invalid values fail with a precise error.
- Configuration is layered: compiled defaults, then the settings file, then `OPENFNV_*` environment variables, then command-line flags. `figment` provides the layering; one settings crate owns the schema.
- The settings file lives in the platform config directory. Resolve it with `etcetera`, not by reading environment variables by hand:
  - Linux: `$XDG_CONFIG_HOME/openfnv` or `~/.config/openfnv`
  - Windows: `%APPDATA%\openfnv`
  - macOS: the platform application-support directory, when macOS support lands
- Writable runtime data lives in the platform data directory, resolved with `etcetera`:
  - Linux: `$XDG_DATA_HOME/openfnv` or `~/.local/share/openfnv`
  - Windows: `%LOCALAPPDATA%\openfnv`
  - macOS: the platform application-support directory, when macOS support lands

  Logs, saves, screenshots and traces live there. Caches go in the platform cache directory.

- Overrides: `--config <path>` or `OPENFNV_CONFIG`; `--data-dir <path>` or `OPENFNV_DATA_DIR`; `--cache-dir <path>` or `OPENFNV_CACHE_DIR`. Each app uses its own prefix for its own settings file.
- The original INI files are reference sources. OpenFNV does not read or write them as configuration. Every original option that changes observable behaviour is carried as a typed setting; launcher, installer and editor-only options are documented but need not be exposed.
- Plugin activation is structured TOML. GMST values come from game data. Console and script commands that read or set an original INI key act on the session settings view and never write the original files.
- User-data writes are atomic: temporary file, flush, rename, then backup rotation where the file is user data.
- Settings have a stable hash for diagnostics and captures.
- Use maintained crates for paths, config layering and diagnostics: `etcetera`, `figment`, `tracing`. Do not hand-roll platform directories or an INI parser.

## Alternatives

- Read the original INI files directly. It preserves file fidelity, but adds a second configuration system and makes the player's settings depend on files we do not own.
- One settings file for every app. It couples the editor and launcher to the game's schema and makes independent upgrades harder.
- Hand-rolled XDG and AppData code. It looks small until macOS, portable mode and tests arrive.

## Consequences

There is one settings schema per app, one path resolver, and one documented precedence. Original INI values remain evidence, not configuration. The settings crate becomes a dependency of every app, and a schema change is a deliberate versioned change.
