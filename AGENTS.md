# Agent entry point

Read OpenFNV-specific rules in [`docs/agents/README.md`](docs/agents/README.md).

Shared agent rules live in the pinned `docs/agent-rules` submodule. Read [`docs/agent-rules/rules/README.md`](docs/agent-rules/rules/README.md) in order, starting with [`rule-placement.md`](docs/agent-rules/rules/general/rule-placement.md). Follow [`agent-protocol.md`](docs/agent-rules/rules/general/agent-protocol.md) on every reply, tool call or edit.

Rules that depend on an OpenFNV fact stay in this repository. A general rule belongs in `agent-rules`: add it there in the same task, then update this repository's pin. Run `docs/agent-rules/helpers/shell/agent-rules status` before starting work; if the pin is behind, tell the user and offer `docs/agent-rules/helpers/shell/agent-rules update`. The pre-push hook blocks a stale pin.
