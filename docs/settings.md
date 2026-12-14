# Settings and directories

During parity, game settings come from the original Fallout INI files. The decision is recorded in [ADR 0008](adr/0008-parity-ini-configuration.md). OpenFNV's own engine settings use one generated schema; see [Configuration](design/configuration.md). The platform directory rules remain from [ADR 0002](adr/0002-settings-and-platform-directories.md).

## Game settings

The game reads and writes `Fallout.ini`, `FalloutPrefs.ini` and `FalloutCustom.ini` with the retail file set, precedence and built-in defaults. Console commands and scripts that read or change an INI key act on the same settings and persist the same way as the original.

OpenFNV does not add a parallel TOML game-settings schema during parity. A TOML layer is post-parity and needs a new decision.

## Directories

Paths are resolved with `etcetera`; do not read XDG or AppData variables by hand.

| Purpose     | Linux                                                | Windows                        |
| ----------- | ---------------------------------------------------- | ------------------------------ |
| Config      | `$XDG_CONFIG_HOME/openfnv` or `~/.config/openfnv`    | `%APPDATA%\openfnv`            |
| Data        | `$XDG_DATA_HOME/openfnv` or `~/.local/share/openfnv` | `%LOCALAPPDATA%\openfnv`       |
| Cache       | `$XDG_CACHE_HOME/openfnv` or `~/.cache/openfnv`      | `%LOCALAPPDATA%\openfnv\cache` |
| Saves       | data directory                                       | data directory                 |
| Logs        | data directory                                       | data directory                 |
| Screenshots | data directory                                       | data directory                 |
| Traces      | data directory                                       | data directory                 |

macOS uses its platform application-support directories when support lands. The
game's engine settings file lives in the data directory beside logs and traces
([ADR 0015](adr/0015-engine-settings-generation.md)); the config directory is
reserved for future per-app configuration.

## Engine settings

The game executable reads `openfnv.toml` from the data directory by default and
generates its command-line options, environment variables and TOML keys from one
schema. Arguments win over `--set`, then environment variables, then the file,
then defaults. See [Configuration](design/configuration.md).

| What           | Flag                                  | Environment             | TOML                    |
| -------------- | ------------------------------------- | ----------------------- | ----------------------- |
| Config file    | `--config <path>`                     | `OPENFNV_CONFIG`        | n/a                     |
| Game data      | `--game-data-dir <path>`              | `OPENFNV_GAME_DATA_DIR` | `paths.game_data_dir`   |
| Data directory | `--data-dir <path>`                   | `OPENFNV_DATA_DIR`      | `paths.data_dir`        |
| Trace groups   | `--trace [off\|all\|cpu\|gpu\|frame]` | `OPENFNV_TRACE`         | `diagnostics.trace`     |
| Trace report   | `--trace-out <path>`                  | `OPENFNV_TRACE_OUT`     | `diagnostics.trace_out` |
| Any setting    | `--set section.field=value`           | n/a                     | n/a                     |

A bare `--trace` means `all`; there is no `0`, `1`, `true` or `false` alias. The
editor and launcher use their own prefix when they exist.

## Writes

OpenFNV's own user data is written atomically: temporary file, flush, rename, then backup rotation where the file is user data. INI writes preserve the file's layout, ordering, comments and unknown keys.
