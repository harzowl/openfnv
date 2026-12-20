<!-- Generated from the OpenFNV settings schema. Do not edit. -->

# OpenFNV configuration

OpenFNV reads its settings from `openfnv.toml` in the platform config directory.
The default is `<config-dir>/openfnv/openfnv.toml`; a missing default file is ignored.
The schema rejects unknown keys by dotted path.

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

- `off` - Tracing is disabled.
- `all` - Record every OpenFNV span and frame.
- `cpu` - Record CPU-side spans and frames.
- `gpu` - Record only render spans and frames.
- `frame` - Record only frame durations.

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
- In-app control: `slider`
- In-app range: 50 to 1000 (step 0.5)

Character movement speed in game units per second.

The slider covers 50 to 1000; the default matches the player
controller's normal ground speed.

### `debug.game_hour`

- TOML: `debug.game_hour`
- Override: `--set debug.game_hour=<VALUE>`
- Default: 10
- In-app control: `slider`
- In-app range: 0 to 24 (step 0.25)
- In-app format: `clock`

Game hour displayed and edited by the time slider.

The session clock advances after edits and writes the current hour back
so the slider follows time of day.

### `debug.flying`

- TOML: `debug.flying`
- Override: `--set debug.flying=<VALUE>`
- Default: false
- In-app control: `toggle`

Whether debug flight is enabled for the player.

### `debug.hdr_override`

- TOML: `debug.hdr_override`
- Override: `--set debug.hdr_override=<VALUE>`
- Default: false
- In-app control: `toggle`

Whether the debug HDR sliders override the resolved image-space HDR values.

### `debug.hdr_target_luminance`

- TOML: `debug.hdr_target_luminance`
- Override: `--set debug.hdr_target_luminance=<VALUE>`
- Default: 1.2
- In-app control: `slider`
- In-app range: 0.1 to 4 (step 0.05)

Override for the HDR target luminance.

### `debug.hdr_upper_luminance_clamp`

- TOML: `debug.hdr_upper_luminance_clamp`
- Override: `--set debug.hdr_upper_luminance_clamp=<VALUE>`
- Default: 1
- In-app control: `slider`
- In-app range: 0.1 to 3 (step 0.05)

Override for the HDR upper luminance clamp.

### `debug.hdr_eye_adapt_speed`

- TOML: `debug.hdr_eye_adapt_speed`
- Override: `--set debug.hdr_eye_adapt_speed=<VALUE>`
- Default: 0.9
- In-app control: `slider`
- In-app range: 0 to 1 (step 0.01)

Override for the HDR eye-adaptation speed exponent.

### `debug.hdr_bright_clamp`

- TOML: `debug.hdr_bright_clamp`
- Override: `--set debug.hdr_bright_clamp=<VALUE>`
- Default: 0.6
- In-app control: `slider`
- In-app range: 0 to 2 (step 0.01)

Override for the HDR bright-pass clamp.

### `debug.hdr_bright_scale`

- TOML: `debug.hdr_bright_scale`
- Override: `--set debug.hdr_bright_scale=<VALUE>`
- Default: 2
- In-app control: `slider`
- In-app range: 0 to 6 (step 0.05)

Override for the HDR bright-pass scale.

### `debug.hdr_blur_radius`

- TOML: `debug.hdr_blur_radius`
- Override: `--set debug.hdr_blur_radius=<VALUE>`
- Default: 7
- In-app control: `slider`
- In-app range: 0 to 7 (step 0.5)

Override for the HDR bloom blur radius.

### `debug.hdr_min_exposure`

- TOML: `debug.hdr_min_exposure`
- Override: `--set debug.hdr_min_exposure=<VALUE>`
- Default: 0.5
- In-app control: `slider`
- In-app range: 0.1 to 2 (step 0.05)

Override for the minimum HDR exposure multiplier.

### `debug.hdr_max_exposure`

- TOML: `debug.hdr_max_exposure`
- Override: `--set debug.hdr_max_exposure=<VALUE>`
- Default: 2
- In-app control: `slider`
- In-app range: 1 to 8 (step 0.05)

Override for the maximum HDR exposure multiplier.

## Gameplay

Gameplay timing and simulation settings.

### `gameplay.quest_script_delay`

- Legacy field: `fQuestScriptDelayTime`
- TOML: `gameplay.quest_script_delay`
- Override: `--set gameplay.quest_script_delay=<VALUE>`
- Default: 5

Default delay between quest script updates in seconds.

Quests with their own non-zero script delay keep that delay. This
setting supplies the default and the startup stagger scale.

### `gameplay.crosshair`

- Legacy field: `bCrossHair`
- TOML: `gameplay.crosshair`
- Override: `--set gameplay.crosshair=<VALUE>`
- Default: true
- In-app control: `toggle`
- In-app page: `Gameplay`

Whether the HUD crosshair reticle is visible.

Mirrors the retail `bCrossHair` display option and its HUD visibility
flag. Turning it off hides the reticle while leaving all other HUD
state unchanged.

## Display

Monitor and window presentation options.

In-app page: `Display`.

### `display.vsync`

- Legacy field: `iPresentInterval`
- TOML: `display.vsync`
- Override: `--set display.vsync=<VALUE>`
- Default: true
- In-app control: `toggle`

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

In-app page: `Graphics`.

### `graphics.antialiasing`

- Legacy field: `iMultiSample`
- TOML: `graphics.antialiasing`
- Override: `--set graphics.antialiasing=<VALUE>`
- Default: off
- In-app control: `options`

Multisample anti-aliasing mode for the 3D scene.

The retail display option accepts off, 2x, 4x and 8x samples. The
original engine defaults to off; the high and very high presets use
4x MSAA.

```toml
[graphics]
antialiasing = "off"
```

Possible values:

- `off` - No multisampling.
- `msaa2` - Two-sample MSAA.
- `msaa4` - Four-sample MSAA.
- `msaa8` - Eight-sample MSAA.

### `graphics.bloom`

- TOML: `graphics.bloom`
- Override: `--set graphics.bloom=<VALUE>`
- Default: false
- Conflicts: `auto_exposure`
- In-app control: `toggle`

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
- In-app control: `toggle`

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

- Legacy field: `uGridsToLoad`
- TOML: `graphics.grids_to_load`
- Override: `--set graphics.grids_to_load=<VALUE>`
- Default: 5
- In-app: hidden

Number of exterior cells loaded along each side of the player cell.

The original engine uses a 5 by 5 window by default. It raises values
below 5 to 5 and rounds even values up to the next odd count, producing
a square window centred on the player cell.

```toml
[graphics]
grids_to_load = 5
```

### `graphics.precipitation`

- Legacy field: `bPrecipitation`
- TOML: `graphics.precipitation`
- Override: `--set graphics.precipitation=<VALUE>`
- Default: true
- In-app control: `toggle`

Whether weather precipitation models are rendered.

The retail engine gates the precipitation subsystem on its original
`bPrecipitation` option. Turning it off removes precipitation roots and
hides precipitation while leaving weather, sky and image-space effects
unchanged.

```toml
[graphics]
precipitation = false
```

## Lod

Draw distances, fades and level-of-detail thresholds.

### `lod.split_distance_multiplier`

- Legacy field: `fSplitDistanceMult`
- TOML: `lod.split_distance_multiplier`
- Override: `--set lod.split_distance_multiplier=<VALUE>`
- Default: 1.5

Corner-radius multiplier used to split terrain LOD nodes.

A terrain LOD node splits while the view is nearer than its corner
radius times this value. The retail VeryHigh profile sets
`fSplitDistanceMult` to 1.5; `Fallout_default.ini` lists 0.75.

### `lod.morph_start_distance_multiplier`

- Legacy field: `fMorphStartDistanceMult`
- TOML: `lod.morph_start_distance_multiplier`
- Override: `--set lod.morph_start_distance_multiplier=<VALUE>`
- Default: 0.7

Parent-radius start distance for terrain LOD geomorphing.

Geomorphing reaches its zero factor at the parent's radius times this
value. The retail engine defaults `fMorphStartDistanceMult` to 0.7.

### `lod.morph_end_distance_multiplier`

- Legacy field: `fMorphEndDistanceMult`
- TOML: `lod.morph_end_distance_multiplier`
- Override: `--set lod.morph_end_distance_multiplier=<VALUE>`
- Default: 0.65

Parent-radius end distance for terrain LOD geomorphing.

Geomorphing remains at one closer than the parent's radius times this
value. The retail engine defaults `fMorphEndDistanceMult` to 0.65.

### `lod.display_lod_land`

- Legacy field: `bDisplayLODLand`
- TOML: `lod.display_lod_land`
- Override: `--set lod.display_lod_land=<VALUE>`
- Default: true

Whether distant terrain LOD geometry is displayed.

`bDisplayLODLand` is 1 in Fallout_default.ini. Turning it off retires
terrain LOD chunks while leaving distant object blocks under their own
controls.

### `lod.display_lod_buildings`

- Legacy field: `bDisplayLODBuildings`
- TOML: `lod.display_lod_buildings`
- Override: `--set lod.display_lod_buildings=<VALUE>`
- Default: true

Whether distant object block geometry is displayed.

`bDisplayLODBuildings` is 1 in the effective Fallout_default.ini
`[LOD]` section and disables distant object blocks when cleared.

### `lod.use_distant_object_blocks`

- Legacy field: `bUseDistantObjectBlocks`
- TOML: `lod.use_distant_object_blocks`
- Override: `--set lod.use_distant_object_blocks=<VALUE>`
- Default: true

Whether distant object blocks are loaded instead of ordinary object LOD.

`bUseDistantObjectBlocks` is 1 in Fallout_default.ini `[TerrainManager]`
and gates the merged level-4 distant-object block stream.

### `lod.land_drop_amount`

- Legacy field: `fLODLandDropAmount`
- TOML: `lod.land_drop_amount`
- Override: `--set lod.land_drop_amount=<VALUE>`
- Default: 230

Vertical drop in world units applied to terrain LOD inside the detail range.

`fLODLandDropAmount` is 230 in Fallout_default.ini and arrives in the
distant-land shader as `GeomorphParams.y`.

### `lod.terrain_texture_fade_millis`

- Legacy field: `uTerrainTextureFadeTime`
- TOML: `lod.terrain_texture_fade_millis`
- Override: `--set lod.terrain_texture_fade_millis=<VALUE>`
- Default: 1000

Milliseconds a terrain LOD quarter takes to fade from its parent's maps.

The retail engine default for `uTerrainTextureFadeTime` is 1000 ms.

### `lod.keep_low_detail_terrain`

- Legacy field: `bKeepLowDetailTerrain`
- TOML: `lod.keep_low_detail_terrain`
- Override: `--set lod.keep_low_detail_terrain=<VALUE>`
- Default: true

Whether low-detail terrain nodes retained outside the active window stay resident.

The retail engine default for `bKeepLowDetailTerrain` is enabled.

### `lod.object_fade_multiplier`

- Legacy field: `fLODFadeOutMultObjects`
- TOML: `lod.object_fade_multiplier`
- Override: `--set lod.object_fade_multiplier=<VALUE>`
- Default: 15

Fade-distance multiplier for static objects, doors and activators.

Matches the retail VeryHigh profile's `fLODFadeOutMultObjects` of 15.
`Fallout_default.ini` lists 5. The engine multiplies each model's
bound-radius range by this value before testing its fade distance.

### `lod.item_fade_multiplier`

- Legacy field: `fLODFadeOutMultItems`
- TOML: `lod.item_fade_multiplier`
- Override: `--set lod.item_fade_multiplier=<VALUE>`
- Default: 15

Fade-distance multiplier for placed items.

Matches the retail VeryHigh profile's `fLODFadeOutMultItems` of 15.
`Fallout_default.ini` lists 3.

### `lod.actor_fade_multiplier`

- Legacy field: `fLODFadeOutMultActors`
- TOML: `lod.actor_fade_multiplier`
- Override: `--set lod.actor_fade_multiplier=<VALUE>`
- Default: 15

Fade-distance multiplier for actors.

Matches the retail VeryHigh profile's `fLODFadeOutMultActors` of 15.
`Fallout_default.ini` lists 6.

### `lod.bound_radius_multiplier`

- Legacy field: `fLODBoundRadiusMult`
- TOML: `lod.bound_radius_multiplier`
- Override: `--set lod.bound_radius_multiplier=<VALUE>`
- Default: 10

Multiplier turning a model's bound radius into its fade range.

The retail model loader scales a model's world-bound radius by
`fLODBoundRadiusMult`, 10, before applying the fade range.

### `lod.fade_out_percent`

- Legacy field: `fLODFadeOutPercent`
- TOML: `lod.fade_out_percent`
- Override: `--set lod.fade_out_percent=<VALUE>`
- Default: 0.6

Fraction of a model's fade range where its fade begins.

The retail model loader sets the near fade distance to the fade range
times `fLODFadeOutPercent`, 0.6, and the far distance to the range.

### `lod.minimum_near_distance`

- Legacy field: `iFadeNodeMinNearDistance`
- TOML: `lod.minimum_near_distance`
- Override: `--set lod.minimum_near_distance=<VALUE>`
- Default: 500

Smallest allowed near fade distance in world units.

`iFadeNodeMinNearDistance` defaults to 500 in the retail INI and raises
smaller near distances, with a far distance of at least twice it.

### `lod.fade_in_threshold`

- Legacy field: `fFadeInThreshold`
- TOML: `lod.fade_in_threshold`
- Override: `--set lod.fade_in_threshold=<VALUE>`
- Default: 0.7

Fade target above which a node starts fading in.

`fFadeInThreshold` is 0.7 in Fallout_default.ini.

### `lod.fade_out_threshold`

- Legacy field: `fFadeOutThreshold`
- TOML: `lod.fade_out_threshold`
- Override: `--set lod.fade_out_threshold=<VALUE>`
- Default: 0.3

Fade target below which a node starts fading out.

`fFadeOutThreshold` is 0.3 in Fallout_default.ini.

### `lod.fade_in_seconds`

- Legacy field: `fFadeInTime`
- TOML: `lod.fade_in_seconds`
- Override: `--set lod.fade_in_seconds=<VALUE>`
- Default: 1.2

Seconds a large faded object takes to reach full visibility.

The retail engine's `fFadeInTime` defaults to 1.2 seconds. The shipped
INI misspells the key as `fFadeInTimet`, so the engine default applies.

### `lod.fade_out_seconds`

- Legacy field: `fFadeOutTime`
- TOML: `lod.fade_out_seconds`
- Override: `--set lod.fade_out_seconds=<VALUE>`
- Default: 2

Seconds a large faded object takes to fade out completely.

`fFadeOutTime` is 2.0 seconds in Fallout_default.ini.

### `lod.fade_distance_multiplier`

- Legacy field: `fDistanceMultiplier`
- TOML: `lod.fade_distance_multiplier`
- Override: `--set lod.fade_distance_multiplier=<VALUE>`
- Default: 1

Scale applied to near and far fade distances.

`fDistanceMultiplier` is 1 in Fallout_default.ini.

### `lod.block_load_distance`

- Legacy field: `fBlockLoadDistance`
- TOML: `lod.block_load_distance`
- Override: `--set lod.block_load_distance=<VALUE>`
- Default: 125000

Distance within which distant object LOD blocks are kept.

`[TerrainManager] fBlockLoadDistance` is 125000 in retail.

### `lod.block_load_distance_low`

- Legacy field: `fBlockLoadDistanceLow`
- TOML: `lod.block_load_distance_low`
- Override: `--set lod.block_load_distance_low=<VALUE>`
- Default: 50000

Distance within which distant object LOD blocks use their ordinary model.

The retail VeryHigh profile sets `fBlockLoadDistanceLow` to 50000;
farther blocks use the high model out to `block_load_distance`.

### `lod.tree_load_distance`

- Legacy field: `fTreeLoadDistance`
- TOML: `lod.tree_load_distance`
- Override: `--set lod.tree_load_distance=<VALUE>`
- Default: 40000

Distance within which distant tree LOD blocks are kept.

The retail VeryHigh profile sets `[TerrainManager] fTreeLoadDistance`
to 40000; `Fallout_default.ini` lists 25000 as its fallback.

### `lod.grass_start_fade_distance`

- Legacy field: `fGrassStartFadeDistance`
- TOML: `lod.grass_start_fade_distance`
- Override: `--set lod.grass_start_fade_distance=<VALUE>`
- Default: 7000

Distance where grass begins fading out.

The retail VeryHigh profile sets `[Grass] fGrassStartFadeDistance`
to 7000.

### `lod.grass_fade_range`

- Legacy field: `fGrassFadeRange`
- TOML: `lod.grass_fade_range`
- Override: `--set lod.grass_fade_range=<VALUE>`
- Default: 1000

Length of the grass fade-out range in world units.

`[Grass] fGrassFadeRange` is 1000 in Fallout_default.ini.
