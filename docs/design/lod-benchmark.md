# LOD calibration and traversal benchmark

Status: prototype. The harness and the in-game route live on a throwaway
`prototype/446-lod-bench` branch, not on `main`. The validated decisions move to
`main`; the prototype does not.

## What it does

`tools/lod_bench.py` runs the release game on a fixed camera route and writes one
HTML report:

- frame-time p50, p95 and p99, average fps, 1% low and worst frame;
- flatness: p99/p50, max/p50 and the number of spikes above twice the median;
- the same numbers for the route window only, excluding the loading screen;
- an SVG frame-time chart;
- a gallery of screenshots taken at fixed route times;
- a metadata table with build, resolution, vsync and whatever else the run records.

A route drives the camera directly through a temporary in-game bench mode. It does
not send synthetic input and it does not change gameplay: the player is placed in
flight, moved along the route, and the app exits when the route ends. The route
starts after the world is ready, and the harness trims the trace to the
`bench_route_start` and `bench_route_end` markers.

## Run

```sh
OPENFNV_GAME_DATA_DIR=<retail data> \
  python3 tools/lod_bench.py run \
  --scene Goodsprings \
  --output /tmp/openfnv-bench \
  --duration 20 \
  --warmup 3 \
  --shot-every 5 \
  --width 2560 --height 1440
```

The default is 2560x1440 with vsync off and shadows off. Pass `--vsync` to keep
presentation capped.

The harness starts a nested headless Sway, sizes its output to the requested
resolution, so it does not take the desktop. It also runs the game through
`nix develop`, which supplies the Wayland and graphics libraries. Without the
output resize Sway clamps the window to 1280x720. The output directory gets the
route, the trace, the screenshots and `report.html`.

## Route

The default route is a three-segment flight: straight, a gentle right turn, then a
gentle left turn. Shots are taken every `--shot-every` seconds from one second in.
The route is written to `<output>/route.json`, so a run is reproducible.

Pass `--route <file>` to use a hand-written route. The format is:

```json
{
  "warmup": 3,
  "tail": 3,
  "width": 2560,
  "height": 1440,
  "vsync": false,
  "altitude": 5000,
  "speed": 500,
  "ground_follow": false,
  "segments": [
    {
      "seconds": 8,
      "yaw_rate_degrees": 0,
      "pitch_degrees": -5,
      "speed": 2500,
      "climb": 0
    }
  ],
  "shots": [{ "at": 4, "name": "pose-01" }]
}
```

`yaw_rate_degrees` turns at that rate for the segment. `pitch_degrees` is absolute.
`climb` adds hover height. `speed` is the flight speed. The camera holds a fixed
altitude above the spawn unless `ground_follow` is set; the raycast follow can put
the camera inside a hill when the terrain collider is not ready, so the default
route stays well above the terrain. Shot names must be plain file stems.

## Report

`report.html` is self-contained apart from its `report-assets/` directory. Compare
runs by 1% low and p99 first, then look at the screenshots at the same pose. A
faster run with a visible LOD difference is not a win.

To compare two images directly:

```sh
python3 tools/lod_bench.py diff before.png after.png
```

That reports the mean absolute difference and the changed-pixel fraction. It is a
prototype metric; the calibration set and the acceptance tiers still decide the
threshold.

## Scenes

Goodsprings is the default target. The busy scenes are chosen by worldspace and
cell EDID, not guessed by the harness:

```sh
python3 tools/lod_bench.py run --scene Freeside \
  --worldspace FreesideWorld --cell <cell EDID> ...
```

The scene list, the route for each busy scene, and the representative model set are
part of the calibration work. A scene that cannot be named exactly is left out
rather than approximated.

## Limits

- The route is a scripted camera, not player input. It measures rendering and
  streaming, not game feel.
- The camera route does not exercise NPCs, combat or physics clutter yet.
- The perceptual threshold is not fixed here. The calibration set picks it.
- The trace records OpenFNV spans, not per-system Bevy spans, so it does not
  distort the frame rate it measures.
- This is prototype code. It should be replaced by a real benchmark command when
  the new renderer needs one.
