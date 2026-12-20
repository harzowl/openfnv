#!/usr/bin/env sh
set -eu

root=$(git rev-parse --show-toplevel)
exec "$root/.repo-kit/hooks/lint-commands.sh" "$@"
