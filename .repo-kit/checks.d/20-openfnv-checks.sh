#!/usr/bin/env sh
set -eu

root=$(git rev-parse --show-toplevel)
cd "$root"

"$root/.repo-kit/hooks/lint-commands.sh"
cargo nextest run --workspace
