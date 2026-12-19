# CI

Follow shared [CI and hook rules](agent-rules/rules/general/ci.md). OpenFNV has four pull request workflows that call reusable workflows from the pinned `agent-rules` submodule, plus the weekly pin and label workflows:

- **Format** (`format.yml`): calls `harzowl/agent-rules/.github/workflows/format.yml` pinned at the submodule commit and runs `tools/format.sh --check`. It formats Rust, TOML, Nix, shell, Python, Markdown, YAML and JSON with pinned tools. No Nix in CI; Taplo, shfmt, nixfmt, Ruff and Prettier are installed directly. The pre-commit hook re-enters the dev shell when Nix is available, so local and CI versions must be moved together.
- **Lint** (`lint.yml`): calls the reusable lint workflow pinned at the same commit with `tools/lint.sh`, `cargo-deny` and the Wayland/XKB packages. `tools/lint.sh` runs `xtask check`, the parity ledger, the shared directory layout check, the Python tests, clippy and `cargo deny`. The cheap checks run before clippy so a trivial failure reports in seconds.
- **Tests** (`tests.yml`): calls the reusable tests workflow pinned at the same commit, running the workspace tests through nextest, then the workspace doc tests so `no_run` examples still compile.
- **PR title** (`pr-title.yml`): calls `harzowl/agent-rules/.github/workflows/pr-title.yml` pinned at the same commit and validates the pull request title against the shared [pull request title rule](agent-rules/rules/general/git.md#pull-requests). It runs on opened, edited, reopened and synchronize events for every author and is not gated by `ci:run`.
- **Outdated agent-rules pin** (`agent-rules-outdated.yml`): runs weekly and manually, calling the shared outdated-pin workflow. It opens or updates one issue when the pinned `docs/agent-rules` submodule is behind upstream `main`.
- **Labels** (`labels.yml`): calls the shared label reconciliation workflow weekly and manually.

Format, Lint and Tests also run on manual dispatch, so a single check can be rerun without starting the others. PR title validation reruns on title edits. None runs on a `main` push: a rebase merge lands the same tree the pull request checks already validated. Parallel workflows trade extra runner minutes for a shorter wall time.

## Maintainer pull requests

A pull request authored by an owner, member or collaborator does not run Format, Lint or Tests by default. PR title validation still runs for every author and on every title edit. The pre-commit hook is the fast local gate; run `tools/check.sh` before merging a change that touches code and note the result in the pull request. Merge without waiting for a runner.

Add the `ci:run` label when you want the hosted check as well. Adding the label starts the workflows, later pushes keep running them while the label stays on, and removing it returns to the local-only default.

Agents do not add `ci:run` unless the maintainer asks. A pull request from anyone else always runs the checks and cannot opt out.

## Docs-only changes

When Lint and Tests run, they start a small `changes` job that classifies the diff against a docs allowlist — `*.md`, `docs/**`, `LICENSE` and `.github/ISSUE_TEMPLATE/**`. When every changed file matches, the reusable lint and test jobs are skipped. Format always runs when the workflows run, and PR title validation is not path-filtered.

The allowlist fails closed: any path outside it, including an unrecognized new root file, runs the full job. Changes under `crates/`, `apps/`, `xtask/`, `tools/`, `parity/`, the manifests, the lockfile, the flake or CI configuration are code.

## Local check

`tools/check.sh` runs the same commands as the Format, Lint and Tests workflows. It re-enters the dev shell when Nix is available, so the toolchain and formatter versions match CI.

The pre-commit hook runs formatting, the parity ledger and `xtask check`. The pre-push hook rejects protected branches and invalid branch names and blocks a stale `agent-rules` pin; neither hook builds docs, runs the full check or validates pull request metadata. Hosted CI validates a pull request title on every open and edit, validates the other checks when the `ci:run` label is requested, and `tools/check.sh` remains the local full check for maintainer pull requests. There is no skip variable and no bypass; a failing hook is fixed, not avoided.

```sh
tools/check.sh
```

The script runs:

```sh
tools/format.sh --check
cargo run --quiet --package xtask -- check
python3 tools/parity/ledger.py check
python3 docs/agent-rules/helpers/python/directory_layout.py --root . --config directory_layout.toml
python3 -m unittest discover -s tools/parity/tests
python3 -m unittest discover -s tools/tests
cargo clippy --workspace --all-targets -- -D warnings
cargo deny check
cargo nextest run --workspace
cargo test --workspace --doc
```

`cargo test --workspace --doc` compiles documentation examples through rustdoc. Workspace Rustdoc generation remains separate release work tracked in [#391](https://github.com/harzowl/openfnv/issues/391); release builds are not automated yet.

## Non-blocking loop

Open a PR and continue with the next independent ticket. Revisit the PR only when a check fails or when the next work depends on it. Batch related tickets into one PR so one check covers them. Auto-merge is disabled on the repository, so merge the PR yourself once the local check, or the requested hosted check, is green.

## Faster PR checks

The default GitHub-hosted runner starts cold. Two options make the check faster:

- **sccache.** Add `mozilla-actions/sccache-action`, set `RUSTC_WRAPPER=sccache` and `SCCACHE_GHA_ENABLED=true`. The GitHub Actions cache holds compiled objects between runs.
- **Self-hosted runner.** Register a persistent Linux x86_64 runner with a warm `target/` directory. A self-hosted runner executes code from the repository, so only use it on a private repository or for trusted branches; never expose it to untrusted pull requests.
