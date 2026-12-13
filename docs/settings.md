# Settings and directories

During parity, game settings come from the original Fallout INI files. The decision is recorded in [ADR 0008](adr/0008-parity-ini-configuration.md). The platform directory rules remain from [ADR 0002](adr/0002-settings-and-platform-directories.md).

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

macOS uses its platform application-support directories when support lands.

## Overrides

| What            | Flag                 | Environment         |
| --------------- | -------------------- | ------------------- |
| Data directory  | `--data-dir <path>`  | `OPENFNV_DATA_DIR`  |
| Cache directory | `--cache-dir <path>` | `OPENFNV_CACHE_DIR` |

The editor and launcher use their own prefix when they exist.

## Writes

OpenFNV's own user data is written atomically: temporary file, flush, rename, then backup rotation where the file is user data. INI writes preserve the file's layout, ordering, comments and unknown keys.
