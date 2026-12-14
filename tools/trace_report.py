#!/usr/bin/env python3
"""Summarize an OpenFNV Trace Event Format report.

Usage:
    python3 tools/trace_report.py trace.json
    python3 tools/trace_report.py trace.json --frames
    python3 tools/trace_report.py trace.json --after 20
    python3 tools/trace_report.py trace.json --span build_world_scene

The script uses only the Python standard library. It complements an interactive
viewer by printing frame spikes and aggregate hot spots in a terminal.
"""

from __future__ import annotations

import argparse
import collections
import json
from dataclasses import dataclass

DEFAULT_FRAME_THRESHOLD_MS = 50.0
FRAME_NAMES = ("frame",)


@dataclass(frozen=True)
class Span:
    """One completed begin/end pair or complete event."""

    name: str
    start_us: float
    duration_us: float
    thread: int

    @property
    def start_seconds(self) -> float:
        return self.start_us / 1_000_000.0

    @property
    def duration_ms(self) -> float:
        return self.duration_us / 1_000.0

    @property
    def end_seconds(self) -> float:
        return (self.start_us + self.duration_us) / 1_000_000.0


def parse_args() -> argparse.Namespace:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("trace", help="Trace Event Format JSON file")
    parser.add_argument(
        "--after",
        type=float,
        default=0.0,
        help="only include spans that start after this many seconds",
    )
    parser.add_argument(
        "--span",
        help="only show individual spans whose name starts with this prefix",
    )
    parser.add_argument(
        "--frames",
        action="store_true",
        help="only show frame statistics and stalls",
    )
    parser.add_argument(
        "--frame-threshold-ms",
        type=float,
        default=DEFAULT_FRAME_THRESHOLD_MS,
        help=f"frame stall threshold in ms (default {DEFAULT_FRAME_THRESHOLD_MS:g})",
    )
    parser.add_argument(
        "--limit",
        type=int,
        default=20,
        help="number of rows per table (default 20)",
    )

    return parser.parse_args()


def load_events(path: str) -> list[dict]:
    with open(path, encoding="utf-8") as file:
        events = json.load(file)

    if not isinstance(events, list):
        raise SystemExit("expected a JSON array of trace events")

    return events


def completed_spans(events: list[dict]) -> list[Span]:
    """Pairs B/E events on each thread and reads X complete events."""

    stacks: dict[int, list[tuple[str, float]]] = collections.defaultdict(list)
    spans: list[Span] = []

    for event in events:
        phase = event.get("ph")
        thread = int(event.get("tid", 0))
        timestamp = float(event.get("ts", 0.0))
        name = str(event.get("name", ""))

        if phase == "B":
            stacks[thread].append((name, timestamp))
        elif phase == "E" and stacks[thread]:
            start_name, start = stacks[thread].pop()
            spans.append(
                Span(
                    name=start_name,
                    start_us=start,
                    duration_us=timestamp - start,
                    thread=thread,
                )
            )
        elif phase == "X":
            duration = float(event.get("dur", 0.0))
            spans.append(
                Span(
                    name=name,
                    start_us=timestamp,
                    duration_us=duration,
                    thread=thread,
                )
            )

    return spans


def span_key(name: str) -> str:
    """Groups field-bearing span names into one row."""

    if name.startswith("system: "):
        marker = 'name="'
        start = name.find(marker)
        if start >= 0:
            end = name.find('"', start + len(marker))
            if end > start:
                return "system " + name[start + len(marker) : end]

    return name.split(":", 1)[0]


def top_spans(spans: list[Span], limit: int) -> list[Span]:
    return sorted(spans, key=lambda span: span.duration_us, reverse=True)[:limit]


def aggregate(spans: list[Span]) -> list[tuple[str, int, float, float]]:
    totals: dict[str, list[float]] = collections.defaultdict(lambda: [0, 0.0, 0.0])

    for span in spans:
        key = span_key(span.name)
        row = totals[key]
        row[0] += 1
        row[1] += span.duration_us
        row[2] = max(row[2], span.duration_us)

    rows = [
        (key, int(row[0]), row[1] / 1000.0, row[2] / 1000.0)
        for key, row in totals.items()
    ]
    return sorted(rows, key=lambda row: row[2], reverse=True)


def percentile(values: list[float], fraction: float) -> float:
    """Returns one nearest-rank percentile."""

    if not values:
        return 0.0

    ordered = sorted(values)
    index = min(len(ordered) - 1, round((len(ordered) - 1) * fraction))

    return ordered[index]


def print_individual(spans: list[Span], limit: int) -> None:
    print("Longest spans:")
    for span in top_spans(spans, limit):
        print(
            f"{span.duration_ms:9.2f} ms  "
            f"{span.start_seconds:8.2f}s  "
            f"tid={span.thread:<4}  {span.name}"
        )


def print_aggregate(spans: list[Span], limit: int) -> None:
    print("Hot spots by span:")
    print(f"{'count':>7}  {'total ms':>10}  {'max ms':>9}  name")
    for key, count, total_ms, max_ms in aggregate(spans)[:limit]:
        print(f"{count:7d}  {total_ms:10.1f}  {max_ms:9.1f}  {key}")


def print_frames(spans: list[Span], threshold_ms: float, limit: int) -> None:
    frames = [span for span in spans if span.name in FRAME_NAMES]
    stalls = [span for span in frames if span.duration_ms >= threshold_ms]
    values = [span.duration_ms for span in frames]

    print(
        f"Frames: {len(frames)}  "
        f"p50 {percentile(values, 0.50):.2f} ms  "
        f"p95 {percentile(values, 0.95):.2f} ms  "
        f"p99 {percentile(values, 0.99):.2f} ms  "
        f"max {max(values, default=0.0):.2f} ms"
    )
    print(f"Stalls: {len(stalls)} at or above {threshold_ms:g} ms")

    for span in top_spans(stalls, limit):
        print(
            f"{span.duration_ms:9.2f} ms  "
            f"{span.start_seconds:8.2f}s-{span.end_seconds:8.2f}s"
        )


def main() -> None:
    args = parse_args()
    events = load_events(args.trace)
    spans = [
        span for span in completed_spans(events) if span.start_seconds >= args.after
    ]

    print(f"Events: {len(events)}  Spans: {len(spans)}  After: {args.after:g}s")

    if args.frames:
        print_frames(spans, args.frame_threshold_ms, args.limit)
        return

    if args.span:
        selected = [span for span in spans if span.name.startswith(args.span)]
        print(f"Matching spans: {len(selected)}")
        print_individual(selected, args.limit)
        return

    print_frames(spans, args.frame_threshold_ms, args.limit)
    print()
    print_individual(spans, args.limit)
    print()
    print_aggregate(spans, args.limit)


if __name__ == "__main__":
    main()
