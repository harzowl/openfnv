#!/usr/bin/env python3
"""Build the xNVSE capture plugin DLL with the Nix cross compiler."""

from __future__ import annotations

import argparse
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
SOURCE = ROOT / "tools" / "oracle" / "plugin" / "openfnv_oracle.cpp"
NIX = ["nix", "--extra-experimental-features", "nix-command flakes"]


def nix_path(attribute: str) -> str:
    result = subprocess.run(
        [*NIX, "eval", "--raw", attribute],
        check=True,
        capture_output=True,
        text=True,
    )
    return result.stdout.strip()


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output", required=True, help="path for the built DLL")
    args = parser.parse_args()

    output = Path(args.output).resolve()
    output.parent.mkdir(parents=True, exist_ok=True)
    include = (
        Path(nix_path("nixpkgs#pkgsCross.mingw32.windows.mcfgthreads.dev")) / "include"
    )
    library = Path(nix_path("nixpkgs#pkgsCross.mingw32.windows.mcfgthreads")) / "lib"
    command = [
        *NIX,
        "shell",
        "nixpkgs#pkgsCross.mingw32.stdenv.cc",
        "--command",
        "i686-w64-mingw32-g++",
        "-std=c++17",
        "-O2",
        "-shared",
        "-static",
        "-static-libgcc",
        "-static-libstdc++",
        "-Wall",
        "-Wextra",
        "-Wno-unused-parameter",
        f"-I{include}",
        f"-L{library}",
        "-Wl,--kill-at",
        "-o",
        str(output),
        str(SOURCE),
        "-luser32",
        "-lgdi32",
        "-lmcfgthread",
    ]
    subprocess.run(command, check=True)
    print(output)


if __name__ == "__main__":
    try:
        main()
    except subprocess.CalledProcessError as error:
        print(f"plugin build failed: {error}", file=sys.stderr)
        raise SystemExit(1)
