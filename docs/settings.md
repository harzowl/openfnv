# Settings and directories

OpenFNV owns its settings through one generated schema. The decision is recorded in [ADR 0016](adr/0016-own-settings-and-ini-provenance.md). OpenFNV does not read or write `Fallout.ini`, `FalloutPrefs.ini`, `FalloutCustom.ini` or retail registry values. The platform directory rules remain from [ADR 0002](adr/0002-settings-and-platform-directories.md).

## Settings

The schema declares every configurable engine and gameplay option, including values whose originals live in retail INI files. It reproduces their retail defaults and observable normalization in the setting's semantic effect. `openfnv.toml`, `--set`, environment aliases and compiled defaults are the only sources; see [Configuration](design/configuration.md).

The optional `#[config(legacy_field = "...")]` attribute records the original game setting name for the generated reference. It is documentation only and does not read or change retail files. Parity scenarios pin equivalent values on both sides; a player's retail INI files do not change OpenFNV.

Console `SetINI`/`GetINI` commands resolve original setting names (with an optional `:category` suffix) to the schema field carrying matching `legacy_field` metadata and read or write the session's live settings view. `RefreshINI` restores the live view from the loaded configuration or the last `SaveIniFiles` snapshot, and `SaveIniFiles` updates that in-memory snapshot. These commands never read or write `Fallout.ini`, `FalloutPrefs.ini` or `FalloutCustom.ini`; see [Host](design/host.md).

## Directories

Paths are resolved with `etcetera`; do not read XDG or AppData variables by hand.

| Purpose     | Linux                                                | Windows                        |
| ----------- | ---------------------------------------------------- | ------------------------------ |
| Config      | `$XDG_CONFIG_HOME/openfnv` or `~/.config/openfnv`    | `%APPDATA%\openfnv`            |
| Data        | `$XDG_DATA_HOME/openfnv` or `~/.local/share/openfnv` | `%LOCALAPPDATA%\openfnv`       |
| Cache       | `$XDG_CACHE_HOME/openfnv` or `~/.cache/openfnv`      | `%LOCALAPPDATA%\openfnv\cache` |
| Saves       | `data directory/saves`                               | `data directory/saves`         |
| Logs        | data directory                                       | data directory                 |
| Screenshots | data directory                                       | data directory                 |
| Traces      | data directory                                       | data directory                 |

macOS uses its platform application-support directories when support lands. The
game's settings file lives under the platform config directory
([ADR 0015](adr/0015-engine-settings-generation.md)); logs, saves and traces stay
in the data directory.

## Engine settings

The game executable reads `openfnv.toml` from the platform config directory by
default. The generated [configuration reference](configuration.md) lists every
current section, flag, environment alias, TOML key, default and accepted value.

The framework rules live in [Configuration design](design/configuration.md).
Hand-written pages link to the generated reference instead of repeating the
current setting list.

## Writes

OpenFNV's own user data is written atomically: temporary file, flush, rename, then backup rotation where the file is user data. OpenFNV never writes retail INI files.
