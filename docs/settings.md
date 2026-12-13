# Settings and directories

OpenFNV follows the platform convention for its files. The decision is recorded in [ADR 0002](adr/0002-settings-and-platform-directories.md).

## Settings files

Each app has its own typed TOML file in the platform config directory:

| App | File |
| --- | --- |
| Game | `openfnv.toml` |
| Editor | `openfnv-editor.toml` |
| Launcher | `openfnv-launcher.toml` |
| Other tools | `openfnv-<tool>.toml` |

The files are versioned with the app. Unknown keys warn; invalid values fail with a precise error. The original `Fallout.ini`, `FalloutPrefs.ini` and `FalloutCustom.ini` are reference sources, not our configuration.

## Directories

Paths are resolved with `etcetera`; do not read XDG or AppData variables by hand.

| Purpose | Linux | Windows |
| --- | --- | --- |
| Config | `$XDG_CONFIG_HOME/openfnv` or `~/.config/openfnv` | `%APPDATA%\openfnv` |
| Data | `$XDG_DATA_HOME/openfnv` or `~/.local/share/openfnv` | `%LOCALAPPDATA%\openfnv` |
| Cache | `$XDG_CACHE_HOME/openfnv` or `~/.cache/openfnv` | `%LOCALAPPDATA%\openfnv\cache` |
| Saves | data directory | data directory |
| Logs | data directory | data directory |
| Screenshots | data directory | data directory |
| Traces | data directory | data directory |

macOS uses its platform application-support directories when support lands.

## Precedence

1. Compiled defaults
2. The app's TOML file
3. `OPENFNV_*` environment variables
4. Command-line flags

`figment` provides the layering. One settings crate owns the schema, so every app validates the same types.

## Overrides

| What | Flag | Environment |
| --- | --- | --- |
| Settings file | `--config <path>` | `OPENFNV_CONFIG` |
| Data directory | `--data-dir <path>` | `OPENFNV_DATA_DIR` |
| Cache directory | `--cache-dir <path>` | `OPENFNV_CACHE_DIR` |

The editor and launcher use their own settings file and their own environment prefix.

## Writes

User data is written atomically: temporary file, flush, rename, then backup rotation where the file is user data. Settings carry a stable hash for diagnostics and captures.
