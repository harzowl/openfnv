#!/usr/bin/env sh
set -eu

root=$(git rev-parse --show-toplevel)
cd "$root"

cargo run --quiet --package xtask -- check
python3 tools/parity/ledger.py check
python3 docs/agent-rules/helpers/python/directory_layout.py --root . --config directory_layout.toml
python3 -m unittest discover -s tools/parity/tests
python3 -m unittest discover -s tools/tests
cargo clippy --workspace --all-targets -- -D warnings
cargo deny check
