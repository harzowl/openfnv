"""Prepare, launch and collect a retail-oracle capture.

The runner writes the scenario in the capture plugin's job format, starts an
external launch command, waits for the trace and copies it to a private store.
It never writes into the repository and never stores a game asset.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import shutil
import subprocess
import sys
import time
from pathlib import Path

import scenario


def sha256(path: Path) -> str:
    digest = hashlib.sha256()

    with path.open("rb") as handle:
        for chunk in iter(lambda: handle.read(1024 * 1024), b""):
            digest.update(chunk)

    return digest.hexdigest()


def prepare_capture(
    capture_dir: Path,
    loaded: scenario.Scenario,
    menu_console: list[str] | None = None,
    timeout: int = 900,
) -> Path:
    capture_dir.mkdir(parents=True, exist_ok=True)
    (capture_dir / "jobs/done").mkdir(parents=True, exist_ok=True)
    (capture_dir / "out").mkdir(parents=True, exist_ok=True)
    (capture_dir / "traces").mkdir(parents=True, exist_ok=True)

    job_path = capture_dir / "jobs" / f"{loaded.name}.steps.json"
    job_path.write_text(json.dumps(loaded.job(), indent=2) + "\n")

    if menu_console is not None:
        auto = {
            "expires": int(time.time()) + timeout,
            "menu_console": menu_console,
            "menu_frames": 300,
            "start_frames": 120,
            "quit_console": ["quit"],
            "quit_frames": 60,
        }
        (capture_dir / "auto.json").write_text(json.dumps(auto, indent=2) + "\n")

    return job_path


def find_trace(capture_dir: Path, name: str, since: float) -> Path | None:
    candidates = [
        path
        for path in (capture_dir / "out").glob(f"{name}.*.jsonl")
        if path.stat().st_mtime >= since
    ]

    if not candidates:
        return None

    return max(candidates, key=lambda path: path.stat().st_mtime)


def wait_for_trace(
    capture_dir: Path, name: str, since: float, timeout: int
) -> Path:
    deadline = time.monotonic() + timeout

    while time.monotonic() < deadline:
        trace = find_trace(capture_dir, name, since)

        if trace is not None:
            return trace

        time.sleep(1)

    raise TimeoutError(f"no trace for {name} in {capture_dir} after {timeout}s")


def store_trace(trace: Path, output: Path, loaded: scenario.Scenario) -> Path:
    output.parent.mkdir(parents=True, exist_ok=True)
    shutil.copy2(trace, output)
    manifest = {
        "scenario": loaded.name,
        "source": trace.name,
        "sha256": sha256(output),
        "captured_at": int(time.time()),
    }
    output.with_suffix(".manifest.json").write_text(
        json.dumps(manifest, indent=2) + "\n"
    )
    return output


def run(args: argparse.Namespace) -> Path:
    loaded = scenario.load(args.scenario)
    capture_dir = Path(args.capture_dir).resolve()
    since = time.time()
    job_path = prepare_capture(
        capture_dir,
        loaded,
        menu_console=args.menu_console,
        timeout=args.timeout,
    )
    print(f"job: {job_path}")

    if args.launch:
        print(f"launch: {args.launch}")
        subprocess.Popen(args.launch, shell=True)

    trace = wait_for_trace(capture_dir, loaded.name, since, args.timeout)
    output = Path(args.output) if args.output else capture_dir / "traces" / trace.name
    stored = store_trace(trace, output, loaded)
    print(f"trace: {stored}")
    return stored


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    sub = parser.add_subparsers(dest="command", required=True)

    prepare = sub.add_parser("prepare", help="write the job and auto files")
    prepare.add_argument("--scenario", required=True)
    prepare.add_argument("--capture-dir", required=True)
    prepare.add_argument("--menu-console", action="append", default=None)
    prepare.add_argument("--timeout", type=int, default=900)

    wait = sub.add_parser("wait", help="wait for and store a trace")
    wait.add_argument("--scenario", required=True)
    wait.add_argument("--capture-dir", required=True)
    wait.add_argument("--since", type=float, default=0.0)
    wait.add_argument("--timeout", type=int, default=900)
    wait.add_argument("--output")

    run_parser = sub.add_parser("run", help="prepare, launch, wait and store")
    run_parser.add_argument("--scenario", required=True)
    run_parser.add_argument("--capture-dir", required=True)
    run_parser.add_argument("--launch", help="external launch command")
    run_parser.add_argument("--menu-console", action="append", default=None)
    run_parser.add_argument("--timeout", type=int, default=900)
    run_parser.add_argument("--output")

    args = parser.parse_args()

    try:
        if args.command == "prepare":
            loaded = scenario.load(args.scenario)
            job = prepare_capture(
                Path(args.capture_dir).resolve(),
                loaded,
                menu_console=args.menu_console,
                timeout=args.timeout,
            )
            print(job)
        elif args.command == "wait":
            loaded = scenario.load(args.scenario)
            capture_dir = Path(args.capture_dir).resolve()
            trace = wait_for_trace(capture_dir, loaded.name, args.since, args.timeout)
            output = (
                Path(args.output)
                if args.output
                else capture_dir / "traces" / trace.name
            )
            stored = store_trace(trace, output, loaded)
            print(stored)
        else:
            run(args)
    except (OSError, TimeoutError, ValueError) as error:
        print(f"oracle: {error}", file=sys.stderr)
        raise SystemExit(1)


if __name__ == "__main__":
    main()
