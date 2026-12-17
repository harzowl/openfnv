<!-- Generated from the OpenFNV settings schema. Do not edit. -->

# OpenFNV configuration

OpenFNV reads its settings from `openfnv.toml` in the platform config directory.
The default is `<config-dir>/openfnv/openfnv.toml`; a missing default file is ignored.
OpenFNV does not read or write the retail game INI files.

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

## Debug

Temporary debug session controls.

### `debug.move_speed`

- TOML: `debug.move_speed`
- Override: `--set debug.move_speed=<VALUE>`
- Default: 308
- In-game control: `slider`
- In-game range: 50 to 1000 (step 0.5)

Character movement speed in game units per second.

The slider covers 50 to 1000; the default matches the player
controller's normal ground speed.

### `debug.game_hour`

- TOML: `debug.game_hour`
- Override: `--set debug.game_hour=<VALUE>`
- Default: 10
- In-game control: `slider`
- In-game range: 0 to 24 (step 0.25)
- In-game format: `clock`

Game hour displayed and edited by the time slider.

The session clock advances after edits and writes the current hour back
so the slider follows time of day.

### `debug.flying`

- TOML: `debug.flying`
- Override: `--set debug.flying=<VALUE>`
- Default: false
- In-game control: `toggle`

Whether debug flight is enabled for the player.

### `debug.hdr_override`

- TOML: `debug.hdr_override`
- Override: `--set debug.hdr_override=<VALUE>`
- Default: false
- In-game control: `toggle`

Whether the debug HDR sliders override the resolved image-space HDR values.

### `debug.hdr_target_luminance`

- TOML: `debug.hdr_target_luminance`
- Override: `--set debug.hdr_target_luminance=<VALUE>`
- Default: 1.2
- In-game control: `slider`
- In-game range: 0.1 to 4 (step 0.05)

Override for the HDR target luminance.

### `debug.hdr_upper_luminance_clamp`

- TOML: `debug.hdr_upper_luminance_clamp`
- Override: `--set debug.hdr_upper_luminance_clamp=<VALUE>`
- Default: 1
- In-game control: `slider`
- In-game range: 0.1 to 3 (step 0.05)

Override for the HDR upper luminance clamp.

### `debug.hdr_eye_adapt_speed`

- TOML: `debug.hdr_eye_adapt_speed`
- Override: `--set debug.hdr_eye_adapt_speed=<VALUE>`
- Default: 0.9
- In-game control: `slider`
- In-game range: 0 to 1 (step 0.01)

Override for the HDR eye-adaptation speed exponent.

### `debug.hdr_bright_clamp`

- TOML: `debug.hdr_bright_clamp`
- Override: `--set debug.hdr_bright_clamp=<VALUE>`
- Default: 0.6
- In-game control: `slider`
- In-game range: 0 to 2 (step 0.01)

Override for the HDR bright-pass clamp.

### `debug.hdr_bright_scale`

- TOML: `debug.hdr_bright_scale`
- Override: `--set debug.hdr_bright_scale=<VALUE>`
- Default: 2
- In-game control: `slider`
- In-game range: 0 to 6 (step 0.05)

Override for the HDR bright-pass scale.

### `debug.hdr_blur_radius`

- TOML: `debug.hdr_blur_radius`
- Override: `--set debug.hdr_blur_radius=<VALUE>`
- Default: 7
- In-game control: `slider`
- In-game range: 0 to 7 (step 0.5)

Override for the HDR bloom blur radius.

### `debug.hdr_min_exposure`

- TOML: `debug.hdr_min_exposure`
- Override: `--set debug.hdr_min_exposure=<VALUE>`
- Default: 0.5
- In-game control: `slider`
- In-game range: 0.1 to 2 (step 0.05)

Override for the minimum HDR exposure multiplier.

### `debug.hdr_max_exposure`

- TOML: `debug.hdr_max_exposure`
- Override: `--set debug.hdr_max_exposure=<VALUE>`
- Default: 2
- In-game control: `slider`
- In-game range: 1 to 8 (step 0.05)

Override for the maximum HDR exposure multiplier.

## Gameplay

Gameplay timing and simulation settings.

### `gameplay.quest_script_delay`

- Original INI: `fQuestScriptDelayTime`
- TOML: `gameplay.quest_script_delay`
- Override: `--set gameplay.quest_script_delay=<VALUE>`
- Default: 5

Default delay between quest script updates in seconds.

Quests with their own non-zero script delay keep that delay. This
setting supplies the default and the startup stagger scale.

## Display

Monitor and window presentation options.

In-game page: `Display`.

### `display.vsync`

- Original INI: `iPresentInterval`
- TOML: `display.vsync`
- Override: `--set display.vsync=<VALUE>`
- Default: true
- In-game control: `toggle`

Whether frame presentation waits for vertical synchronization.

Enabled by default, matching the retail display option and the default
60 fps frame cap. Turning it off uses Bevy's unsynchronized present
mode so tearing is possible.

```toml
[display]
vsync = true
```

## Graphics

Graphics features for the 3D scene.

In-game page: `Graphics`.

### `graphics.antialiasing`

- Original INI: `iMultiSample`
- TOML: `graphics.antialiasing`
- Override: `--set graphics.antialiasing=<VALUE>`
- Default: off
- In-game control: `options`

Multisample anti-aliasing mode for the 3D scene.

The retail display option accepts off, 2x, 4x and 8x samples. The
original engine defaults to off; the high and very high presets use
4x MSAA.

```toml
[graphics]
antialiasing = "off"
```

Possible values:

- `off` — No multisampling.
- `msaa2` — Two-sample MSAA.
- `msaa4` — Four-sample MSAA.
- `msaa8` — Eight-sample MSAA.

### `graphics.bloom`

- TOML: `graphics.bloom`
- Override: `--set graphics.bloom=<VALUE>`
- Default: false
- Conflicts: `auto_exposure`
- In-game control: `toggle`

Whether the standalone bloom mode runs.

Bloom mode adds the bright-pass glow without dynamic auto exposure.
It conflicts with `auto_exposure`: enabling one disables the other.
HDR auto exposure keeps its own image-space bright pass.

```toml
[graphics]
bloom = true
auto_exposure = false
```

### `graphics.auto_exposure`

- TOML: `graphics.auto_exposure`
- Override: `--set graphics.auto_exposure=<VALUE>`
- Default: true
- Conflicts: `bloom`
- In-game control: `toggle`

Whether the engine's HDR image-space auto exposure mode runs.

This is New Vegas's internal HDR eye adaptation: the average luminance
eases by `1 - eye_adapt_speed^seconds` and scales the scene against the
target luminance. It is not HDR output to a monitor. HDR mode includes
its own image-space bright pass. It conflicts with `bloom`: enabling
one disables the other.

```toml
[graphics]
auto_exposure = true
bloom = false
```

### `graphics.grids_to_load`

- Original INI: `uGridsToLoad`
- TOML: `graphics.grids_to_load`
- Override: `--set graphics.grids_to_load=<VALUE>`
- Default: 5
- In-game: hidden

Number of exterior cells loaded along each side of the player cell.

The original engine uses a 5 by 5 window by default. It raises values
below 5 to 5 and rounds even values up to the next odd count, producing
a square window centred on the player cell.

```toml
[graphics]
grids_to_load = 5
```

### `graphics.precipitation`

- Original INI: `bPrecipitation`
- TOML: `graphics.precipitation`
- Override: `--set graphics.precipitation=<VALUE>`
- Default: true
- In-game control: `toggle`

Whether weather precipitation models are rendered.

The retail engine gates the precipitation subsystem on its original
`bPrecipitation` option. Turning it off removes precipitation roots and
hides precipitation while leaving weather, sky and image-space effects
unchanged.

```toml
[graphics]
precipitation = false
```
