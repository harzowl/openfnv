# Agent entry point

Read OpenFNV-specific rules in [`docs/agents/README.md`](docs/agents/README.md).

Shared agent rules live in the pinned `docs/repo-kit` submodule. Read [`docs/repo-kit/rules/README.md`](docs/repo-kit/rules/README.md) in order, starting with [`rule-placement.md`](docs/repo-kit/rules/general/rule-placement.md). Follow [`agent-protocol.md`](docs/repo-kit/rules/general/agent-protocol.md) on every reply, tool call or edit.

Rules that depend on an OpenFNV fact stay in this repository. A general rule belongs in `repo-kit`: add it there in the same task, then update this repository's pin. Run `docs/repo-kit/helpers/shell/repo-kit status` before starting work; if the pin is behind, tell the user and offer `docs/repo-kit/helpers/shell/repo-kit update`. The pre-push hook blocks a stale pin.
