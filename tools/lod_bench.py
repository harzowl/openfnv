#!/usr/bin/env python3
"""LOD calibration and traversal benchmark report.

Reads OpenFNV Trace Event Format reports, writes a self-contained HTML report
with frame-time charts and a screenshot gallery, and can compare two PNGs.

This is a prototype for the LOD calibration work. It only reads OpenFNV's own
outputs; it never reads retail game data.

Usage:
    python3 tools/lod_bench.py report \
        --trace baseline=/tmp/run/traces/OpenFNV-1.json \
        --screenshots /tmp/run/screenshots \
        --scene Goodsprings \
        --output /tmp/run/report.html

    python3 tools/lod_bench.py diff before.png after.png
"""

from __future__ import annotations

import argparse
import datetime as dt
import glob
import html
import json
import math
import os
import shutil
import struct
import subprocess
import sys
import time
import zlib
from dataclasses import dataclass
from pathlib import Path

TOOLS = Path(__file__).resolve().parent
sys.path.insert(0, str(TOOLS))

import trace_report  # noqa: E402

CHART_WIDTH = 960
CHART_HEIGHT = 280
CHART_PADDING_LEFT = 64
CHART_PADDING_RIGHT = 16
CHART_PADDING_TOP = 24
CHART_PADDING_BOTTOM = 40
FRAME_BUDGETS_MS = (1.67, 8.33, 16.67, 33.33, 50.0)


@dataclass
class Run:
    """One parsed trace."""

    label: str
    path: Path
    durations_ms: list[float]
    start_s: float
    end_s: float
    trimmed: bool = False

    @property
    def count(self) -> int:
        return len(self.durations_ms)

    @property
    def duration_s(self) -> float:
        return max(self.end_s - self.start_s, 1e-9)

    @property
    def average_fps(self) -> float:
        return self.count / self.duration_s

    @property
    def worst_ms(self) -> float:
        return max(self.durations_ms) if self.durations_ms else 0.0

    def percentile(self, fraction: float) -> float:
        if not self.durations_ms:
            return 0.0

        ordered = sorted(self.durations_ms)
        index = min(len(ordered) - 1, max(0, math.ceil(fraction * len(ordered)) - 1))

        return ordered[index]

    @property
    def median_ms(self) -> float:
        return self.percentile(0.50)

    @property
    def spike_count(self) -> int:
        limit = max(self.median_ms * 2.0, 1.0)

        return sum(1 for duration in self.durations_ms if duration > limit)

    @property
    def p99_over_median(self) -> float:
        return self.percentile(0.99) / max(self.median_ms, 1e-6)

    @property
    def max_over_median(self) -> float:
        return self.worst_ms / max(self.median_ms, 1e-6)

    @property
    def one_percent_low_fps(self) -> float:
        if not self.durations_ms:
            return 0.0

        ordered = sorted(self.durations_ms)
        count = max(1, math.ceil(len(ordered) * 0.01))
        slowest = ordered[-count:]
        mean = sum(slowest) / len(slowest)

        return 1000.0 / mean if mean > 0 else 0.0


def parse_trace(value: str) -> tuple[str, Path]:
    if "=" not in value:
        path = Path(value)

        return path.stem, path

    label, path = value.split("=", 1)

    return label, Path(path)


def load_run(label: str, path: Path) -> Run:
    events = trace_report.load_events(str(path))
    spans = trace_report.completed_spans(events)
    frames = [span for span in spans if span.name in trace_report.FRAME_SPANS]

    starts = [span for span in spans if span.name.startswith("bench_route_start")]
    ends = [span for span in spans if span.name.startswith("bench_route_end")]
    trimmed = bool(starts and ends)

    if trimmed:
        begin = min(span.start_us for span in starts)
        finish = max(span.end_us for span in ends)
        frames = [
            frame for frame in frames
            if frame.start_us >= begin and frame.end_us <= finish
        ]

    frames.sort(key=lambda span: span.start_us)

    if not frames:
        raise SystemExit(f"no main frames in {path}")

    return Run(
        label=label,
        path=path,
        durations_ms=[span.duration_ms for span in frames],
        start_s=frames[0].start_seconds,
        end_s=frames[-1].start_seconds + frames[-1].duration_us / 1_000_000.0,
        trimmed=trimmed,
    )


def _x(index: int, count: int) -> float:
    plot_width = CHART_WIDTH - CHART_PADDING_LEFT - CHART_PADDING_RIGHT
    if count <= 1:
        return CHART_PADDING_LEFT

    return CHART_PADDING_LEFT + plot_width * index / (count - 1)


def _y(ms: float) -> float:
    plot_height = CHART_HEIGHT - CHART_PADDING_TOP - CHART_PADDING_BOTTOM
    low = math.log10(0.5)
    high = math.log10(200.0)
    clamped = min(max(math.log10(max(ms, 0.5)), low), high)

    return CHART_PADDING_TOP + plot_height * (high - clamped) / (high - low)


def frame_chart(run: Run) -> str:
    plot_height = CHART_HEIGHT - CHART_PADDING_TOP - CHART_PADDING_BOTTOM
    points = []

    for index, ms in enumerate(run.durations_ms):
        points.append(f"{_x(index, run.count):.1f},{_y(ms):.1f}")

    grid = []
    for budget in FRAME_BUDGETS_MS:
        y = _y(budget)
        label = f"{budget:g} ms"
        grid.append(
            f'<line x1="{CHART_PADDING_LEFT}" y1="{y:.1f}" '
            f'x2="{CHART_WIDTH - CHART_PADDING_RIGHT}" y2="{y:.1f}" '
            f'class="grid"/>'
            f'<text x="{CHART_PADDING_LEFT - 8}" y="{y + 4:.1f}" '
            f'class="axis" text-anchor="end">{label}</text>'
        )

    return (
        f'<svg viewBox="0 0 {CHART_WIDTH} {CHART_HEIGHT}" '
        f'role="img" aria-label="frame time over the run">'
        f'<rect x="{CHART_PADDING_LEFT}" y="{CHART_PADDING_TOP}" '
        f'width="{CHART_WIDTH - CHART_PADDING_LEFT - CHART_PADDING_RIGHT}" '
        f'height="{plot_height}" class="plot"/>'
        + "".join(grid)
        + f'<polyline points="{" ".join(points)}" class="line"/>'
        + f'<text x="{CHART_PADDING_LEFT}" y="{CHART_HEIGHT - 12}" '
        f'class="axis">frame index, log time scale</text>'
        + "</svg>"
    )


def _stats_row(run: Run) -> str:
    return (
        "<tr>"
        f"<th scope=\"row\">{html.escape(run.label)}</th>"
        f"<td>{run.count}</td>"
        f"<td>{run.duration_s:.1f}</td>"
        f"<td>{run.average_fps:.1f}</td>"
        f"<td>{run.one_percent_low_fps:.1f}</td>"
        f"<td>{run.percentile(0.50):.2f}</td>"
        f"<td>{run.percentile(0.95):.2f}</td>"
        f"<td>{run.percentile(0.99):.2f}</td>"
        f"<td>{run.worst_ms:.2f}</td>"
        f"<td>{run.p99_over_median:.2f}</td>"
        f"<td>{run.max_over_median:.2f}</td>"
        f"<td>{run.spike_count}</td>"
        f"<td>{'route' if run.trimmed else 'full'}</td>"
        "</tr>"
    )


def _screenshot_groups(directory: Path) -> dict[str, list[Path]]:
    if not directory.is_dir():
        return {}

    groups: dict[str, list[Path]] = {}

    for path in sorted(directory.glob("*.png")):
        name = path.stem
        base = name.rstrip("0123456789-_")

        groups.setdefault(base or name, []).append(path)

    return groups


def _copy_assets(directory: Path, output: Path) -> tuple[str, dict[str, list[str]]]:
    groups = _screenshot_groups(directory)
    if not groups:
        return "", {}

    assets = output.parent / f"{output.stem}-assets"
    if assets.exists():
        shutil.rmtree(assets)
    assets.mkdir(parents=True)

    copied: dict[str, list[str]] = {}

    for group, paths in groups.items():
        names = []
        for path in paths:
            destination = assets / path.name
            shutil.copy2(path, destination)
            names.append(destination.name)
        copied[group] = names

    return str(assets.relative_to(output.parent)), copied


def _gallery(relative: str, groups: dict[str, list[str]]) -> str:
    if not groups:
        return "<p class=\"muted\">No screenshots were supplied.</p>"

    sections = []
    for group, names in groups.items():
        images = "".join(
            f'<figure><a href="{html.escape(relative)}/{html.escape(name)}">'
            f'<img loading="lazy" src="{html.escape(relative)}/{html.escape(name)}" '
            f'alt="{html.escape(name)}"></a>'
            f"<figcaption>{html.escape(name)}</figcaption></figure>"
            for name in names
        )
        sections.append(
            f"<section><h3>{html.escape(group)}</h3>"
            f'<div class="gallery">{images}</div></section>'
        )

    return "".join(sections)


def _meta_table(metadata: dict[str, str]) -> str:
    if not metadata:
        return ""

    rows = "".join(
        f"<tr><th scope=\"row\">{html.escape(key)}</th>"
        f"<td>{html.escape(value)}</td></tr>"
        for key, value in metadata.items()
    )

    return f"<table class=\"meta\">{rows}</table>"


def render_report(runs: list[Run], scene: str, groups: dict[str, list[str]],
                  relative: str, output: Path, metadata: dict[str, str]) -> None:
    rows = "".join(_stats_row(run) for run in runs)
    charts = "".join(
        f"<section><h3>{html.escape(run.label)}</h3>"
        f"{frame_chart(run)}</section>"
        for run in runs
    )
    generated = dt.datetime.now(dt.timezone.utc).strftime("%Y-%m-%d %H:%M UTC")

    document = f"""<!doctype html>
<html lang="en">
<meta charset="utf-8">
<title>OpenFNV LOD benchmark — {html.escape(scene)}</title>
<style>
:root {{ color-scheme: light dark; }}
body {{ font: 15px/1.5 system-ui, sans-serif; margin: 2rem auto; max-width: 1100px; padding: 0 1rem; }}
h1, h2, h3 {{ line-height: 1.2; }}
table {{ border-collapse: collapse; width: 100%; margin: 1rem 0 2rem; }}
th, td {{ padding: .35rem .6rem; border-bottom: 1px solid #8884; text-align: right; }}
th[scope=row] {{ text-align: left; }}
thead th {{ text-align: right; }}
.muted {{ color: #888; font-weight: normal; }}
svg {{ width: 100%; height: auto; display: block; }}
.plot {{ fill: #8881; stroke: #8884; }}
.grid {{ stroke: #8884; stroke-width: 1; stroke-dasharray: 3 3; }}
.line {{ fill: none; stroke: #2f81f7; stroke-width: 1.2; }}
.axis {{ fill: #888; font-size: 11px; }}
.gallery {{ display: grid; grid-template-columns: repeat(auto-fill, minmax(220px, 1fr)); gap: .75rem; }}
figure {{ margin: 0; }}
figure img {{ width: 100%; border-radius: 6px; border: 1px solid #8884; }}
figcaption {{ font-size: 12px; color: #888; overflow-wrap: anywhere; }}
.meta {{ width: auto; margin: 1rem 0 2rem; }}
.meta th {{ text-align: left; padding-right: 2rem; }}
</style>
<h1>OpenFNV LOD benchmark</h1>
<p><strong>Scene:</strong> {html.escape(scene)}<br>
<strong>Generated:</strong> {html.escape(generated)}</p>
{_meta_table(metadata)}
<h2>Frame time</h2>
<table>
<thead><tr><th scope="col">run</th><th>frames</th><th>seconds</th><th>avg fps</th>
<th>1% low</th><th>p50 ms</th><th>p95 ms</th><th>p99 ms</th><th>worst ms</th>
<th>p99/p50</th><th>max/p50</th><th>spikes</th><th>window</th></tr></thead>
<tbody>{rows}</tbody></table>
<p class="muted">1% low is the average frame rate of the slowest 1% of frames.
A spike is a frame above twice the median or above 1 ms. Flat and low means
p99/p50 and max/p50 close to 1 and as few spikes as possible; the 600 fps budget
is 1.67 ms and the 60 fps budget is 16.67 ms. Runs marked "route" exclude the
loading screen and are the traversal numbers.</p>
{charts}
<h2>Screenshots</h2>
{_gallery(relative, groups)}
<h2>How to read this</h2>
<p>Compare runs by the 1% low and p99 columns, then look at the screenshots at
the same pose. A faster run with a visible LOD difference is not a win. The
perceptual threshold and the shared LOD table come from the calibration set,
not from this report.</p>
</html>
"""
    output.parent.mkdir(parents=True, exist_ok=True)
    output.write_text(document, encoding="utf-8")


# --- PNG comparison -------------------------------------------------------

def _paeth(a: int, b: int, c: int) -> int:
    p = a + b - c
    pa, pb, pc = abs(p - a), abs(p - b), abs(p - c)
    if pa <= pb and pa <= pc:
        return a
    if pb <= pc:
        return b
    return c


def read_png(path: Path) -> tuple[int, int, list[tuple[int, int, int]]]:
    """Decodes an 8-bit RGB or RGBA non-interlaced PNG."""

    data = path.read_bytes()
    if data[:8] != b"\x89PNG\r\n\x1a\n":
        raise SystemExit(f"{path}: not a PNG")

    offset = 8
    width = height = bit_depth = color_type = interlace = 0
    payload = bytearray()

    while offset + 8 <= len(data):
        length = struct.unpack(">I", data[offset:offset + 4])[0]
        kind = data[offset + 4:offset + 8]
        body = data[offset + 8:offset + 8 + length]
        offset += 12 + length

        if kind == b"IHDR":
            width, height, bit_depth, color_type, _, _, interlace = struct.unpack(
                ">IIBBBBB", body
            )
        elif kind == b"IDAT":
            payload.extend(body)
        elif kind == b"IEND":
            break

    if bit_depth != 8 or color_type not in (2, 6) or interlace != 0:
        raise SystemExit(f"{path}: only 8-bit RGB/RGBA non-interlaced PNG is supported")

    channels = 3 if color_type == 2 else 4
    stride = width * channels
    raw = zlib.decompress(payload)
    rows: list[bytearray] = []
    previous = bytearray(stride)
    cursor = 0

    for _ in range(height):
        filter_type = raw[cursor]
        cursor += 1
        line = bytearray(raw[cursor:cursor + stride])
        cursor += stride

        for index in range(stride):
            left = line[index - channels] if index >= channels else 0
            up = previous[index]
            upper_left = previous[index - channels] if index >= channels else 0

            if filter_type == 1:
                line[index] = (line[index] + left) & 0xFF
            elif filter_type == 2:
                line[index] = (line[index] + up) & 0xFF
            elif filter_type == 3:
                line[index] = (line[index] + (left + up) // 2) & 0xFF
            elif filter_type == 4:
                line[index] = (line[index] + _paeth(left, up, upper_left)) & 0xFF
            elif filter_type != 0:
                raise SystemExit(f"{path}: bad PNG filter {filter_type}")

        rows.append(line)
        previous = line

    pixels: list[tuple[int, int, int]] = []
    for line in rows:
        for index in range(0, stride, channels):
            pixels.append((line[index], line[index + 1], line[index + 2]))

    return width, height, pixels


def compare_png(before: Path, after: Path) -> dict[str, float]:
    width_a, height_a, pixels_a = read_png(before)
    width_b, height_b, pixels_b = read_png(after)

    if (width_a, height_a) != (width_b, height_b):
        raise SystemExit("images must have the same size")

    total = 0
    per_channel = [0, 0, 0]

    for a, b in zip(pixels_a, pixels_b):
        for channel in range(3):
            per_channel[channel] += abs(a[channel] - b[channel])
        total += 1

    count = max(total * 3, 1)
    mean = sum(per_channel) / count
    changed = sum(
        1
        for a, b in zip(pixels_a, pixels_b)
        if a != b
    ) / max(total, 1)

    return {
        "width": float(width_a),
        "height": float(height_a),
        "mean_absolute_difference": mean,
        "changed_pixel_fraction": changed,
    }


def diff_report(before: Path, after: Path) -> str:
    scores = compare_png(before, after)

    return (
        f"mean absolute difference: {scores['mean_absolute_difference']:.3f}/255\n"
        f"changed pixels: {scores['changed_pixel_fraction'] * 100:.3f}%\n"
        f"size: {int(scores['width'])}x{int(scores['height'])}\n"
    )


def _parse_meta(values: list[str]) -> dict[str, str]:
    metadata: dict[str, str] = {}

    for value in values:
        key, separator, text = value.partition("=")
        if not separator or not key:
            raise SystemExit(f"metadata must be KEY=VALUE, got {value!r}")
        metadata[key] = text

    return metadata


def _git_build() -> str:
    try:
        completed = subprocess.run(
            ["git", "rev-parse", "--short", "HEAD"],
            capture_output=True,
            text=True,
            check=False,
        )
    except OSError:
        return "unknown"

    return completed.stdout.strip() if completed.returncode == 0 else "unknown"


def command_report(args: argparse.Namespace) -> None:
    runs = [load_run(*parse_trace(value)) for value in args.trace]
    output = Path(args.output)
    relative, groups = _copy_assets(Path(args.screenshots), output) if args.screenshots else ("", {})
    render_report(runs, args.scene, groups, relative, output, _parse_meta(args.meta))

    for run in runs:
        print(
            f"{run.label}: {run.average_fps:.1f} avg fps, "
            f"{run.one_percent_low_fps:.1f} 1% low, "
            f"{run.percentile(0.99):.2f} ms p99, {run.worst_ms:.2f} ms worst, "
            f"p99/p50 {run.p99_over_median:.2f}, "
            f"max/p50 {run.max_over_median:.2f}, spikes {run.spike_count}"
        )

    print(f"wrote {output}")


def command_diff(args: argparse.Namespace) -> None:
    print(diff_report(Path(args.before), Path(args.after)), end="")


# --- run orchestration ----------------------------------------------------

def _say(message: str) -> None:
    print(message, flush=True)


def _wait_until(predicate, timeout: float, description: str) -> None:
    deadline = time.monotonic() + timeout
    while time.monotonic() < deadline:
        if predicate():
            return
        time.sleep(0.1)
    raise SystemExit(f"timed out waiting for {description}")


def _run_logged(command: list[str], env: dict[str, str], log: Path) -> int:
    log.parent.mkdir(parents=True, exist_ok=True)
    with log.open("ab") as handle:
        completed = subprocess.run(
            command, env=env, stdout=handle, stderr=subprocess.STDOUT, check=False
        )

    return completed.returncode


def _nix_sway(command: str, env: dict[str, str], log: Path) -> int:
    return _run_logged(
        ["nix-shell", "-p", "sway", "--run", command], env, log
    )


def _sway_environ(runtime: Path) -> dict[str, str]:
    env = os.environ.copy()
    env.update(
        {
            "XDG_RUNTIME_DIR": str(runtime),
            "WLR_BACKENDS": "headless",
            "WLR_RENDERER": "gles2",
            "WLR_LIBINPUT_NO_DEVICES": "1",
        }
    )

    return env


def _wayland_socket(runtime: Path) -> str | None:
    sockets = sorted(Path(p).name for p in glob.glob(str(runtime / "wayland-*")))
    sockets = [name for name in sockets if name != "wayland-0.lock"]

    return sockets[0] if sockets else None


def _sway_socket(runtime: Path) -> str | None:
    sockets = sorted(glob.glob(str(runtime / "sway-ipc.*.sock")))

    return sockets[0] if sockets else None


def _bench_route(
    duration: float,
    shot_every: float,
    warmup: float,
    width: int,
    height: int,
    vsync: bool,
    altitude: float,
    speed: float,
    ground_follow: bool,
) -> dict:
    third = duration / 3.0
    segments = [
        {
            "seconds": third,
            "yaw_rate_degrees": 0.0,
            "pitch_degrees": -5.0,
            "speed": speed,
        },
        {
            "seconds": third,
            "yaw_rate_degrees": 18.0,
            "pitch_degrees": -5.0,
            "speed": speed,
        },
        {
            "seconds": duration - 2.0 * third,
            "yaw_rate_degrees": -12.0,
            "pitch_degrees": -8.0,
            "speed": speed * 1.2,
        },
    ]

    shots = []
    index = 1
    at = 1.0
    while at < duration:
        shots.append({"at": round(at, 2), "name": f"pose-{index:02d}"})
        index += 1
        at += shot_every

    return {
        "segments": segments,
        "shots": shots,
        "warmup": warmup,
        "tail": 3.0,
        "width": width,
        "height": height,
        "vsync": vsync,
        "altitude": altitude,
        "speed": speed,
        "ground_follow": ground_follow,
    }


def command_run(args: argparse.Namespace) -> None:
    output = Path(args.output).resolve()
    output.mkdir(parents=True, exist_ok=True)
    runtime = output / "runtime"
    runtime.mkdir(mode=0o700, exist_ok=True)
    data = Path(args.data_dir).resolve() if args.data_dir else output / "data"
    data.mkdir(parents=True, exist_ok=True)
    game_data = args.game_data_dir or os.environ.get("OPENFNV_GAME_DATA_DIR")
    if not game_data:
        raise SystemExit("set OPENFNV_GAME_DATA_DIR or pass --game-data-dir")

    binary = Path(args.binary).resolve()
    if not binary.is_file():
        raise SystemExit(f"missing binary: {binary}")

    config = output / "openfnv.toml"
    if args.worldspace or args.cell:
        if not (args.worldspace and args.cell):
            raise SystemExit("--worldspace and --cell must be given together")
        config.write_text(
            "[debug]\nenable = true\n\n[debug.target]\n"
            f'worldspace = "{args.worldspace}"\ncell = "{args.cell}"\n',
            encoding="utf-8",
        )
    else:
        config = None

    route_path = output / "route.json"
    if args.route:
        route = json.loads(Path(args.route).read_text(encoding="utf-8"))
    else:
        route = _bench_route(
            args.duration,
            args.shot_every,
            args.warmup,
            args.width,
            args.height,
            args.vsync,
            args.altitude,
            args.speed,
            args.ground_follow,
        )
    route_path.write_text(json.dumps(route, indent=2) + "\n", encoding="utf-8")

    sway_log = output / "sway.log"
    game_log = output / "game.log"
    env = _sway_environ(runtime)
    _say("starting headless sway")
    sway = subprocess.Popen(
        ["nix-shell", "-p", "sway", "--run", "sway --config /dev/null"],
        env=env,
        stdout=sway_log.open("wb"),
        stderr=subprocess.STDOUT,
    )
    _wait_until(lambda: _sway_socket(runtime) is not None, 60, "the sway socket")
    display = _wayland_socket(runtime)
    if display is None:
        raise SystemExit("sway did not create a wayland socket")

    sway_socket = _sway_socket(runtime)
    if sway_socket:
        _nix_sway(
            f'swaymsg -s "{sway_socket}" output HEADLESS-1 resolution '
            f"{args.width}x{args.height}",
            env,
            output / "swaymsg.log",
        )
    game_env = env.copy()
    game_env["WAYLAND_DISPLAY"] = display
    game_env["DISPLAY"] = ""
    game_env["OPENFNV_GAME_DATA_DIR"] = str(game_data)

    command = [
        "nix",
        "develop",
        "--command",
        str(binary),
        "--data-dir",
        str(data),
        "--trace",
        "--bench-route",
        str(route_path),
        "run",
    ]
    if config is not None:
        command.extend(["--config", str(config)])

    _say(f"launching {binary.name}; route is {args.duration:g}s")
    game = subprocess.Popen(
        command,
        env=game_env,
        stdout=game_log.open("wb"),
        stderr=subprocess.STDOUT,
    )

    try:
        game.wait(timeout=args.duration + 120)
    except subprocess.TimeoutExpired:
        _say("route timed out; closing the game")
        game.terminate()
        try:
            game.wait(timeout=15)
        except subprocess.TimeoutExpired:
            game.kill()
    finally:
        if sway_socket:
            _nix_sway(
                f'swaymsg -s "{sway_socket}" exit',
                env,
                output / "swaymsg.log",
            )
        try:
            sway.wait(timeout=10)
        except subprocess.TimeoutExpired:
            sway.terminate()

    traces = sorted((data / "traces").glob("*.json"))
    if not traces:
        raise SystemExit(f"no trace written; see {data / 'traces'} and {game_log}")

    report = output / "report.html"
    metadata = _parse_meta(args.meta)
    metadata.setdefault("build", _git_build())
    metadata.setdefault("resolution", f"{args.width}x{args.height}")
    metadata.setdefault("vsync", "on" if args.vsync else "off")
    metadata.setdefault("shadows", "off")
    runs = [load_run("run", traces[-1])]
    relative, groups = _copy_assets(data / "screenshots", report)
    render_report(runs, args.scene, groups, relative, report, metadata)

    for run in runs:
        _say(
            f"{run.label}: {run.average_fps:.1f} avg fps, "
            f"{run.one_percent_low_fps:.1f} 1% low, "
            f"{run.percentile(0.99):.2f} ms p99, {run.worst_ms:.2f} ms worst, "
            f"p99/p50 {run.p99_over_median:.2f}, "
            f"max/p50 {run.max_over_median:.2f}, spikes {run.spike_count}"
        )

    _say(f"wrote {report}")


def parse_args() -> argparse.Namespace:
    parser = argparse.ArgumentParser(description=__doc__)
    subparsers = parser.add_subparsers(dest="command", required=True)

    report = subparsers.add_parser("report", help="write an HTML benchmark report")
    report.add_argument(
        "--trace",
        action="append",
        required=True,
        metavar="LABEL=PATH",
        help="trace file, optionally labelled; repeat for comparisons",
    )
    report.add_argument("--screenshots", help="directory of PNG screenshots")
    report.add_argument("--scene", default="unspecified", help="scene name")
    report.add_argument("--output", required=True, help="HTML output path")
    report.add_argument(
        "--meta", action="append", default=[], metavar="KEY=VALUE", help="report metadata"
    )
    report.set_defaults(func=command_report)

    diff = subparsers.add_parser("diff", help="compare two PNGs")
    diff.add_argument("before")
    diff.add_argument("after")
    diff.set_defaults(func=command_diff)

    run = subparsers.add_parser("run", help="run one traversal and write a report")
    run.add_argument("--scene", default="unspecified", help="scene name")
    run.add_argument("--output", required=True, help="output directory")
    run.add_argument("--binary", default="target/release/openfnv")
    run.add_argument("--data-dir", help="OpenFNV data directory")
    run.add_argument("--game-data-dir", help="retail game data directory")
    run.add_argument("--worldspace", help="override the target worldspace")
    run.add_argument("--cell", help="override the target cell")
    run.add_argument("--duration", type=float, default=20.0, help="route length in seconds")
    run.add_argument(
        "--warmup", type=float, default=3.0, help="seconds after the world is ready"
    )
    run.add_argument("--shot-every", type=float, default=5.0, help="screenshot interval")
    run.add_argument("--width", type=int, default=2560, help="window width")
    run.add_argument("--height", type=int, default=1440, help="window height")
    run.add_argument("--vsync", action="store_true", help="present with vsync")
    run.add_argument(
        "--altitude", type=float, default=2500.0, help="height above the ground or spawn"
    )
    run.add_argument(
        "--speed", type=float, default=500.0, help="flight speed in game units per second"
    )
    run.add_argument(
        "--ground-follow",
        action="store_true",
        help="follow the ground with a raycast instead of a fixed altitude",
    )
    run.add_argument("--route", help="JSON route file")
    run.add_argument(
        "--meta", action="append", default=[], metavar="KEY=VALUE", help="report metadata"
    )
    run.set_defaults(func=command_run)

    return parser.parse_args()


def main() -> None:
    args = parse_args()
    args.func(args)


if __name__ == "__main__":
    main()
