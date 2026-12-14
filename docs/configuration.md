<!-- Generated from the OpenFNV settings schema. Do not edit. -->

# OpenFNV configuration

OpenFNV reads engine settings from `openfnv.toml` in the platform config directory.
The default is `<config-dir>/openfnv/openfnv.toml`; a missing default file is ignored.
Game settings are separate and remain the retail INI files.

## Precedence

1. Dedicated command-line option.
2. `--set section.field=value`.
3. `OPENFNV_*` environment variable.
4. `[section] field = ...` in `openfnv.toml`.
5. Built-in default.

A dedicated option and `--set` for the same field are rejected together.

## Paths

Filesystem paths used by OpenFNV.

### `--game-data-dir <GAME_DATA_DIR>`

- Environment: `OPENFNV_GAME_DATA_DIR`
- TOML: `paths.game_data_dir`
- Override: `--set paths.game_data_dir=<VALUE>`
- Required

Directory containing FalloutNV.esm and the game archives.

Required; there is no platform default for game data.

```sh
openfnv --game-data-dir "/path/to/Fallout New Vegas/Data"
```

### `--data-dir <DATA_DIR>`

- Environment: `OPENFNV_DATA_DIR`
- TOML: `paths.data_dir`
- Override: `--set paths.data_dir=<VALUE>`
- Default: platform data directory

Directory for logs, saves and trace reports.

Defaults to the platform data directory and is created on first run.

```toml
[paths]
data_dir = "/home/user/.local/share/openfnv"
```

## Diagnostics

Diagnostic output and tracing.

### `--trace [<TRACE>]`

- Environment: `OPENFNV_TRACE`
- TOML: `diagnostics.trace`
- Override: `--set diagnostics.trace=<VALUE>`
- Default: off

Which trace event groups to record.

`off` disables tracing, `all` records every OpenFNV span and frame, and
`cpu`, `gpu` and `frame` select one group. A bare `--trace` means all.

```sh
openfnv --trace frame
```

Possible values:

- `off` — Tracing is disabled.
- `all` — Record every OpenFNV span and frame.
- `cpu` — Record CPU-side spans and frames.
- `gpu` — Record only render spans and frames.
- `frame` — Record only frame durations.

### `--trace-out <TRACE_OUT>`

- Environment: `OPENFNV_TRACE_OUT`
- TOML: `diagnostics.trace_out`
- Override: `--set diagnostics.trace_out=<VALUE>`
- Default: a timestamped file under <data-dir>/traces/

Where `--trace` writes the report; a missing parent directory is created.

Defaults to a timestamped file under the data directory's `traces/`.

```sh
openfnv --trace-out /tmp/OpenFNV-trace.json
```
