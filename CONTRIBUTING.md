# Contributing

Follow the shared rules in the pinned `docs/agent-rules` submodule: read [`docs/agent-rules/rules/README.md`](docs/agent-rules/rules/README.md) first. The sections below are OpenFNV-specific rules and concrete OpenFNV commands.

## Issues, branches and PRs

Follow shared [git, issues and pull requests](docs/agent-rules/rules/general/git.md) rules. OpenFNV's pre-push hook requires a branch named `<type>/<issue>-<slug>` with an issue number; branch types are listed in the shared git rules.

Pull request titles follow the shared [pull request title rule](docs/agent-rules/rules/general/git.md#pull-requests). The `pr-title` workflow checks every pull request title for every author, including title edits.

## Labels

Wayfinder labels are used for the map and its decision tickets:

- `wayfinder:map`, `wayfinder:research`, `wayfinder:prototype`, `wayfinder:grilling`, `wayfinder:task`

Every implementation issue has exactly one type label and at least one scope label:

- `type:bug`, `type:enhancement`, `type:parity`
- `scope:documentation`, `scope:build`, `scope:formats`, `scope:engine`, `scope:render`, `scope:physics`, `scope:game`, `scope:input`, `scope:assets`, `scope:cli`

Do not invent labels. A map or decision ticket uses its `wayfinder:` label instead of a type and scope.

## Public issues and pull requests

Follow shared [security and public records](docs/agent-rules/rules/general/security.md) rules. Never attach game assets, decompiled output, captures, saves or screenshots of the retail game. Do not include reference line references, local paths, capture directories or private logs in public issues, pull requests, commits or docs.

## Commits

Follow shared [commit rules](docs/agent-rules/rules/general/git.md#commits). Split a PR into small commits that are easy to review; one commit carries one coherent change and unrelated edits go in separate commits.

OpenFNV commit scopes: `formats`, `engine`, `render`, `physics`, `game`, `input`, `assets`, `cli`, `docs`, `ci`, `deps`, `xtask`, `repo`. Parity ledger rows go in their own `chore(parity):` commit. The commit-msg hook enforces the parity decision trailer for covered implementation files; see [Parity claims](docs/agents/README.md#parity-claims).

## Reference policy

The public Fallout: New Vegas decompilation is reference material. It tells us what the original does; it is not a source tree.

- Never copy decompiled code, comments, structure or decompiler-generated identifiers into this repository.
- A reading from the reference is a hypothesis until the retail oracle or public documentation confirms the behaviour.
- Do not commit the reference checkout, its output, game assets or capture files.
- Record behaviour findings in our own words, in the issue or a format page.

A mismatch with the original game is a parity issue. Establish the original behaviour first, then reproduce it. Do not invent fallbacks, neutral values or changed placement to hide a mismatch.

## Dependencies

Follow shared [dependency rules](docs/agent-rules/rules/general/dependencies.md). Dependencies must be GPLv3-compatible; `cargo-deny` enforces the allowlist. The decision is recorded in [ADR 0005](docs/adr/0005-reuse-maintained-crates.md).

## Code style

Code, rustdoc, documentation, settings, diagnostics, tool and test style rules live in [STYLE.md](STYLE.md).

## Hooks

Follow shared [CI and hook rules](docs/agent-rules/rules/general/ci.md). Enable the tracked hooks once per clone and initialize the rules submodule:

```sh
git submodule update --init
git config core.hooksPath .githooks
```

The pre-commit hook runs `tools/format.sh`, which formats Rust, TOML, Nix, shell, Python, Markdown, YAML and JSON files, re-stages the commit, then checks the whole tree. It also checks the parity ledger and the `xtask` repository rules. Workspace Rustdoc generation is reserved for future release CI/CD and is not part of the default hooks or pull request checks.

The pre-push hook rejects pushes to `main` and `master`, rejects branch names that do not match the pattern, and blocks a push when the pinned `docs/agent-rules` submodule is behind upstream `main`. It fails closed when the pin cannot be checked. It does not run the checks itself; maintainer pull requests run the reusable checks only when the `ci:run` label is added, while pull requests from anyone else run them by default. The hosted `pr-title` workflow is not gated by `ci:run`; local hooks cannot inspect pull request metadata. Run `tools/check.sh` for the full local list: format, `xtask`, the parity ledger, the Python tests, clippy, `cargo deny`, workspace nextest and workspace doc tests. The Format workflow installs the same tools directly; it does not use Nix.

A pull request authored by an owner, member or collaborator does not run the check workflows unless it carries the `ci:run` label; agents do not add the label unless the maintainer asks. PR title validation runs regardless of author or label. A docs-only change skips lint and tests as described in [CI](docs/ci.md).

## Parity ledger

Every in-scope function has a row in [`parity/ledger.tsv`](parity/ledger.tsv). The ledger is generated from the pinned reference; `status`, `rust_path`, `test` and `note` survive a regeneration.

- Mark an implementation by setting `status`, `rust_path` and `test` in its row.
- Run `python3 tools/parity/ledger.py baseline` and `python3 tools/parity/ledger.py check` in the same change.
- The baseline is a ratchet. A change that lowers coverage fails CI.
- Never commit the local unit map, a reference source path or a symbol name.

The guide is [docs/parity/ledger.md](docs/parity/ledger.md).

## Tests

Logic, 3D, behaviour and visuals need reproducible checks, not subjective impressions. Follow shared [testing rules](docs/agent-rules/rules/general/testing.md); test tiers and test code style live in [STYLE.md](STYLE.md#tests).

- Every partial, implemented or verified function has a test named in its ledger row; a partial row also names the missing behaviour. A subsystem smoke test or a screenshot is not per-function coverage.
- Only the maintainer adds an entry to `parity/confirmations.toml`, after the end-user reports a result. `partial-verified` covers that function's confirmed subset; the other rows stay unchanged.
- A commit that changes a Rust file named by a covered row updates the row or carries a `Parity:` trailer explaining that the claim is unchanged.
- The retail oracle decides parity. A test written by a model is not evidence until it is anchored to a capture, a public format, or a reproducible observation.
