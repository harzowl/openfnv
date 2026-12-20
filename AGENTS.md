# Agent entry point

Read OpenFNV-specific rules in [`docs/agents/README.md`](docs/agents/README.md).

Shared agent rules live in the pinned `docs/repo-kit` submodule. Read [`docs/repo-kit/rules/README.md`](docs/repo-kit/rules/README.md) in order, starting with [`rule-placement.md`](docs/repo-kit/rules/general/rule-placement.md). Follow [`agent-protocol.md`](docs/repo-kit/rules/general/agent-protocol.md) on every reply, tool call or edit.

Rules that depend on an OpenFNV fact stay in this repository. A general rule belongs in `repo-kit`: add it there in the same task, then update this repository's pin. Run `docs/repo-kit/helpers/shell/repo-kit status` before starting work; if the pin is behind, tell the user and offer `docs/repo-kit/helpers/shell/repo-kit update`. The pre-push hook blocks a stale pin.

<!-- repo-kit:start -->

## Shared agent rules

Shared rules live in `docs/repo-kit` as a pinned submodule. Read [`rules/README.md`](docs/repo-kit/rules/README.md) in order, starting with [`rule-placement.md`](docs/repo-kit/rules/general/rule-placement.md). Follow [`agent-protocol.md`](docs/repo-kit/rules/general/agent-protocol.md) on every reply, tool call or edit; it defines the grounding, verification and stop conditions.

Rules that depend on a fact unique to this repository stay in this repository. A general rule belongs in `repo-kit`: add it there in the same task, then update the pin.

Before starting work, run `docs/repo-kit/helpers/shell/repo-kit status`. If the pin is behind upstream `main`, tell the user and offer `docs/repo-kit/helpers/shell/repo-kit update`. The pre-push hook blocks a stale pin.

Run `tools/check.sh` before committing. Maintainer pull requests skip hosted check jobs unless the maintainer adds the `ci:run` label; see [`ci.md`](docs/repo-kit/rules/general/ci.md) for the hosted-check and label rules. Never bypass a hook.

## Project-specific rules

<!-- Add repository-specific rules here. Name the repository-specific fact that keeps each rule local. -->

<!-- repo-kit:end -->
