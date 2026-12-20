# Diagnostics and tracing

OpenFNV always writes a console log and a daily file log. `--trace` adds a Chrome
Trace Event Format report on top. The default filter keeps log events to state
transitions and batch results; hot per-frame detail is a trace span, so it costs
nothing unless tracing is enabled.

Settings are generated from one schema; see the
[configuration reference](../configuration.md). `--trace` is the command-line
form, `OPENFNV_TRACE` the environment alias and `diagnostics.trace` the TOML key.

## Logs

The daily file is `openfnv-<UTC date>.log` under `logs/` in the OpenFNV data
directory (for example `logs/openfnv-2026-12-20.log`):

| Platform | Default data directory                               |
| -------- | ---------------------------------------------------- |
| Linux    | `$XDG_DATA_HOME/openfnv` or `~/.local/share/openfnv` |
| macOS    | `~/Library/Application Support/openfnv`              |
| Windows  | `%LOCALAPPDATA%\openfnv`                             |
| Fallback | `$TMPDIR/openfnv`                                    |

Set `--data-dir` or `OPENFNV_DATA_DIR` to override it. The shared
`repo_tools::trace` writer is non-blocking and rotates on the UTC date
boundary, so a slow disk does not stall the frame thread. Console output
mirrors the same events on stderr. Set `RUST_LOG` to override the filter for a
run.

The shared trace runtime installs the panic hook that logs the panic through
`tracing` before the default handler prints it. Bevy's `LogPlugin` is disabled
so the app owns the subscriber and the hook. Crash reports and minidumps stay
local; there is no telemetry.
Expected startup data failures print one `error:` line to stderr and exit with
status 2 instead of panicking, without printing host paths.

## Log levels

| Level   | Use                                                          |
| ------- | ------------------------------------------------------------ |
| `error` | A failed operation that leaves the session unusable          |
| `warn`  | A skipped asset, model, reference or unsupported record      |
| `info`  | Startup, session ready, cell/scene/collision ready, door use |
| `debug` | Batch counts, palette changes, per-cell load detail          |
| `trace` | Per-frame spans and hot subsystem detail                     |

Default: `info`, with OpenFNV crates at `debug`. The debug events are batch and
cell boundaries, not per entity, mesh, triangle or frame.

Rules:

- Log once per batch, not once per item in a loop. Include counts and a cell or
  model identifier after the loop.
- Never log inside a per-frame system at info or debug. Use a trace span.
- Do not log absolute retail or home paths. Log a file name or a FormID.
- Do not log asset contents, user names or save contents.
- Keep warnings actionable and avoid repeating the same warning every frame;
  move repeated warnings to a cell or load boundary.

## Tracing

```sh
cargo run --release -p openfnv-app -- \
  --game-data-dir "/path/to/Fallout New Vegas/Data" \
  --trace all
```

The report is written under `logs/traces/` in the data directory. The file
name is printed at startup; set `--trace-out` or `OPENFNV_TRACE_OUT` to choose
another path. Open the JSON in <https://ui.perfetto.dev> or `chrome://tracing`.

`--trace` selects a group. A bare `--trace` means `all`. The generated
[configuration reference](../configuration.md#diagnostics) lists the current
values and what each records.

Summarise it without a browser:

```sh
python3 tools/trace_report.py <trace>
python3 tools/trace_report.py <trace> --frames
python3 tools/trace_report.py <trace> --span build_world_scene
```

The report prints frame percentiles, stalls, the longest spans, aggregate hot
spots, recorded span fields and the latest instant metric events; recorded
`args.fields` values such as cache residency counters are never discarded.

| Span                              | Covers                                                    |
| --------------------------------- | --------------------------------------------------------- |
| `frame`                           | One complete frame with `frame_us`                        |
| `step_session`                    | Input forwarding and the fixed session step               |
| `refresh_collision`               | Static collider rebuild after a cell change               |
| `rebuild_scene`                   | Scene extraction and Bevy asset/entity rebuild            |
| `build_world_scene`               | Terrain, static and persistent-reference scene data       |
| `build_collision_world`           | Collider extraction for the cell window                   |
| `update_camera`                   | Camera and sky-dome placement                             |
| `update_weather`                  | Clear colour, distance fog, ambient and directional light |
| `update_sky_dome`                 | Sky gradient rebuild when the palette changes             |
| `activate_door` / `teleport_door` | Door activation and pose switch                           |
| `load_plugins`                    | Startup plugin header and shared component indexing       |
| `load_cell_payload`               | Lazy cell terrain/reference materialisation               |
| `cache residency`                 | Instant cache/chunk bounds, hits, misses and evictions    |

Span fields recorded after creation with `span.record` replace earlier values
of the same name in the report. The `cache residency` trace event carries the
chunk, asset and model counters described in the
[streaming design](streaming.md#cache-and-residency-metrics).

The frame event is a complete event (`ph = "X"`), so its duration appears as a
bar. Other spans use begin/end pairs.

## Tracing performance rules

- Keep the default filter to OpenFNV targets. Enabling Bevy's ECS, render and
  PBR spans records hundreds of thousands of events per second; the old project
  measured a drop from about 260 fps to about 150 fps and removed the Chrome
  layer for that reason.
- Keep spans coarse. Do not add a span per entity, mesh, triangle, collider or
  fixed substep.
- Record numbers and short names. Avoid formatting paths or debug structures
  into a field unless the value is already a cheap copy.
- The trace layer is installed only when `--trace` is not `off`; otherwise the
  hot trace spans are filtered out even when logging is active.
- Write through a buffered file and the trace filter. The filter, not the
  writer, keeps the frame path clear.
- Use `RUST_LOG` when a wider trace is required, and expect it to change the
  frame rate. Do not use a wider filter as evidence for an FPS comparison.

## Adding a span

Instrument a batch or phase, not a loop body:

```rust
let span = tracing::trace_span!(
    "build_static_colliders",
    cells = tracing::field::Empty,
    colliders = tracing::field::Empty
);
let _enter = span.enter();
// ...
span.record("colliders", colliders.len());
```

Use `trace_span!` for per-frame work and `info_span!` for one-off startup work.
The crate must depend on `tracing` to emit spans.
