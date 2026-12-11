# OpenFNV

An original reimplementation of Fallout: New Vegas in Rust and Bevy.

It runs from a game-data directory you already own. No game assets are in this repository.

## Status

Early. The data formats are documented and the workspace, checks, and docs are in place.

## Requirements

- Rust 1.95 or newer.
- A C toolchain (`cc`) for linking.
- `cargo-nextest`, `cargo-deny`, and `cargo-mutants` for the full checks.

Nix users can get all of this from the flake: [docs/nix.md](docs/nix.md).

## Use

Enable the tracked hooks once per clone:

```sh
git config core.hooksPath .githooks
```

Run the checks:

```sh
cargo xtask check
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
```

Check a game-data directory:

```sh
cargo run -p openfnv -- doctor --game-data-dir /path/to/Data
```

Audit the retail plugins and archives:

```sh
cargo run -p openfnv -- data-audit --game-data-dir /path/to/Data
```

The audit prints plugin, record, signature, GMST and archive counts, plus
gameplay coverage for combat, items, quests, scripts, audio, menu XML, voice and
lip assets. Names are file names only; no directory paths are reported. It exits
non-zero if a plugin or archive cannot be read.

OpenFNV settings live in `openfnv.toml` under the platform config directory:
`$XDG_CONFIG_HOME/openfnv` (or `$HOME/.config/openfnv`) on Linux, and
`%APPDATA%\openfnv` on Windows. Override the file with `--config` or
`OPENFNV_CONFIG`. Check the resolved values with:

```sh
cargo run -p openfnv -- settings check
```

A minimal settings file:

```toml
[gameplay]
difficulty = 4

[world]
ring_radius = 3
```

OpenFNV keeps its own writable data in the platform data directory
(`$XDG_DATA_HOME/openfnv`, `$HOME/.local/share/openfnv`, or
`%LOCALAPPDATA%\openfnv`). Override it with `--data-dir` or
`OPENFNV_DATA_DIR`. Logs, screenshots, and trace reports go there.

Write a Trace Event Format report:

```sh
cargo run -p openfnv -- run --game-data-dir /path/to/Data --trace
```

The report is written to `traces/OpenFNV-<timestamp>.json` using the standard
Trace Event Format, so any compatible viewer can load it.

For a terminal summary, use the developer script:

```sh
python3 tools/trace_report.py traces/OpenFNV-<timestamp>.json
python3 tools/trace_report.py traces/OpenFNV-<timestamp>.json --after 20
python3 tools/trace_report.py traces/OpenFNV-<timestamp>.json --frames
python3 tools/trace_report.py traces/OpenFNV-<timestamp>.json --span spawn_model
```

## Docs

- [Contributing](CONTRIBUTING.md)
- [Docs index](docs/README.md)
- [Glossary](GLOSSARY.md)
