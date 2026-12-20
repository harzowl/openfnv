#!/usr/bin/env sh
set -eu

# Run under the pinned toolchain when Nix is available and the dev shell is not
# already active, so local results match the workflows.
if [ -z "${IN_NIX_SHELL:-}" ] && command -v nix >/dev/null 2>&1; then
    exec nix --extra-experimental-features 'nix-command flakes' develop --command "$0" "$@"
fi

tools/format.sh --check
cargo run --quiet --package xtask -- check
python3 tools/parity/ledger.py check
python3 docs/repo-kit/helpers/python/directory_layout.py --root . --config directory_layout.toml
python3 -m unittest discover -s tools/parity/tests
python3 -m unittest discover -s tools/tests
cargo clippy --workspace --all-targets -- -D warnings
cargo deny check
cargo nextest run --workspace
cargo test --workspace --doc

docs/repo-kit/helpers/shell/agent-reminder.sh
