# OpenFNV

OpenFNV is an independent engine for **Fallout: New Vegas**, written in Rust. It runs on the data files of a copy of the game you own. No Bethesda or Obsidian content is included.

The first goal is exact vanilla behaviour: the base game and every official DLC, version 1.4.0.525. After that is proven, the project can grow what the original engine never had: a launcher, mod profiles, co-op, VR, a better editor, and a modding API with Lua.

## Status

Pre-alpha. There is no playable build yet.

The repository currently holds the project rules, the parity method, and the architecture map. The first milestone is one exterior cell: load its archives and plugins, draw its static geometry, walk with collision, and save and load that state.

Parity work is tracked on the [project map](https://github.com/harzowl/openfnv/issues/1). Subsystems are not declared done because they compile; they are done when the retail game and our implementation agree.

## Requirements

- A legally owned copy of Fallout: New Vegas, Steam app **22380**, version **1.4.0.525**.
- Linux or Windows. macOS support is planned but not tested yet.
- A Vulkan-capable GPU on Linux. Windows can use DX12 or Vulkan.
- Rust 1.100 or newer; the Nix dev shell provides the pinned version.
- A C toolchain, `pkg-config`, and the native development libraries the engine links: ALSA, X11 and XKB, Wayland, udev, and a Vulkan loader on Linux.

No game files are in this repository and none will be.

## Build

Install Rust 1.100 or newer and the native libraries your platform needs, then build:

```sh
cargo build
```

The default development profile keeps incremental workspace builds while optimizing workspace code and dependencies for near-release runtime speed. It keeps line tables and disables debug assertions and overflow checks; use `--release` for final measurements.

The [Nix flake](docs/nix.md) provides the pinned Rust toolchain and the Linux libraries as one supported development environment:

```sh
nix develop
cargo build
```

Run the repository checks with `tools/check.sh`, or run the individual commands:

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo xtask check
cargo deny check
```

## How it works

- **Behaviour, not source.** The project reads the public Fallout: New Vegas decompilation to establish what the original does. The Rust code is an independent, organised implementation of that behaviour. No decompiled source is committed.
- **The retail game is the oracle.** Scripted scenarios run the original game under a headless compositor, muted, and record state, transforms, saves and screenshots. Our engine replays the same scenario and a differential harness compares the results. A model does not decide parity; the capture does.
- **The ledger proves coverage.** Every in-scope function has a ledger entry: its address, its Rust location or replacement, and its test.
- **Middleware is replaced, not translated.** Havok, Gamebryo, SpeedTree and zlib are third-party engines. OpenFNV provides its own implementations behind clean interfaces and validates their observable behaviour against the original.
- **Modern internals.** The runtime is 64-bit and data-oriented, with Bevy hosting the app and rendering the world. Where a 32-bit detail changes behaviour, the detail is preserved.

More detail: [parity](docs/parity/), [formats](docs/formats/), [settings](docs/settings.md), [architecture decisions](docs/adr/).

## Configuration

OpenFNV owns its settings through one generated schema for engine and gameplay options. It does not read or write the original Fallout INI files; setting names from the retail files are recorded in the schema as provenance metadata. See [docs/settings.md](docs/settings.md) and [ADR 0016](docs/adr/0016-own-settings-and-ini-provenance.md).

The generated [configuration reference](docs/configuration.md) lists the current flags, environment aliases, TOML keys and defaults.

Saves, logs, screenshots and traces live in the platform data directory. The paths are resolved with `etcetera`.

## Repository layout

| Path           | Purpose                                                                                        |
| -------------- | ---------------------------------------------------------------------------------------------- |
| `apps/`        | Executable entry points: game, launcher, editor. Thin; no game rules.                          |
| `crates/`      | Small libraries per subsystem, including the game itself, re-exported by the `openfnv` facade. |
| `docs/`        | Human documentation: formats, parity, decisions, guides.                                       |
| `docs/agents/` | Working rules for AI agents.                                                                   |
| `tools/`       | Python development tools: oracle runner, trace reports.                                        |
| `xtask/`       | Repository checks for source size, nesting, duplication, spacing and safety rules.             |

## Roadmap

1. Vanilla parity: base game and all DLC.
2. A maintainability pass over the parity implementation, with the tests kept green. This is where a fixed-step clock and a native save format can be considered.
3. Launcher and mod manager with profiles.
4. Co-op.
5. VR.
6. An editor that goes beyond the GECK.
7. A modding API that can change any part of the game, with a Lua API so mods can be written in Lua.

Steps 3 to 7 are out of scope until step 1 is complete.

## Contributing

Read [CONTRIBUTING.md](CONTRIBUTING.md) for workflow and [STYLE.md](STYLE.md) for code, documentation and test rules. The project uses rebase merges, conventional commits, and a review process that expects evidence rather than confidence.

## Legal

OpenFNV is not affiliated with or endorsed by ZeniMax Media, Bethesda Softworks or Obsidian Entertainment. You need your own copy of the game. Read [LEGAL.md](LEGAL.md) before distributing anything built from this repository.
