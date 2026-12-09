# openfnv

An original reimplementation of Fallout: New Vegas in Rust and Bevy.

It runs from a game-data directory you already own. No game assets are in this repository.

## Status

Early. The data formats are documented and the workspace, checks, and docs are in place.

## Requirements

- Rust 1.95 or newer.
- A C toolchain (`cc`) for linking.
- `cargo-nextest`, `cargo-deny`, and `cargo-mutants` for the full checks.

Nix users can get all of this from the flake in [docs/nix.md](docs/nix.md). Nix is optional.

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

Check a data directory:

```sh
cargo run -p openfnv -- doctor --data-dir /path/to/Data
```

## Docs

- [Contributing](CONTRIBUTING.md)
- [Docs index](docs/README.md)
- [Glossary](GLOSSARY.md)
