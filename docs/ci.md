# CI

Three workflows cover pull requests, each in its own file:

- **Format** (`format.yml`): Rust, TOML, Nix, shell, Python, Markdown, YAML and JSON with pinned tools. No Nix in CI; Taplo, shfmt, nixfmt, Ruff and Prettier are installed directly. The pre-commit hook re-enters the dev shell when Nix is available, so local and CI versions must be moved together.
- **Lint** (`lint.yml`): `xtask check`, the parity ledger, the Python tests, clippy, the workspace docs with private items and rustdoc warnings denied, and `cargo deny`. The cheap checks run before clippy so a trivial failure reports in seconds.
- **Tests** (`tests.yml`): the workspace tests through nextest, excluding the app binary, then the workspace doc tests so `no_run` examples still compile.

Each workflow also runs on manual dispatch, so a single check can be rerun without starting the others. None runs on a `main` push: a rebase merge lands the same tree the pull request checks already validated. Parallel workflows trade extra runner minutes for a shorter wall time; the single sequential job took about five minutes, the split takes about two and a half.

## Maintainer pull requests

A pull request authored by an owner, member or collaborator does not run the check jobs by default. The pre-commit and pre-push hooks run the local check before the branch is pushed, so the full list below has already passed; merge without waiting for a runner.

Add the `ci:run` label when you want the hosted check as well. Adding the label starts the workflows, and later pushes keep running them while it stays on. Remove it to return to the local-only default.

Agents do not add `ci:run` unless the maintainer asks. A pull request from anyone else always runs the check and cannot opt out.

## Docs-only changes

Lint and Tests start a small `changes` job that classifies the diff against a docs allowlist — `*.md`, `docs/**`, `LICENSE` and `.github/ISSUE_TEMPLATE/**`. When every changed file matches, the lint and test jobs are skipped, but their check runs still exist, so a branch ruleset can require them. Format always runs for an outside pull request.

The allowlist fails closed: any path outside it, including an unrecognized new root file, runs the full job. Changes under `crates/`, `apps/`, `xtask/`, `tools/`, `parity/`, the manifests, the lockfile, the flake or CI configuration are code.

## Local check

`tools/check.sh` runs the same commands as the three workflows. It re-enters the dev shell when Nix is available, so the toolchain and formatter versions match CI.

The pre-commit hook runs the fast gate: formatting, the workspace docs and `xtask check`. The pre-push hook runs `tools/check.sh` before a branch leaves the machine, so a maintainer pull request that skips CI has already run the full list. There is no skip variable and no bypass; a failing hook is fixed, not avoided.

```sh
tools/check.sh
```

The script runs:

```sh
tools/format.sh --check
cargo clippy --workspace --all-targets -- -D warnings
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --document-private-items
cargo run --quiet --package xtask -- check
python3 tools/parity/ledger.py check
python3 -m unittest discover -s tools/parity/tests
python3 -m unittest discover -s tools/oracle/tests
cargo deny check
cargo nextest run --workspace --exclude openfnv-app
cargo test --workspace --doc
```

Release builds are not automated yet.

## Non-blocking loop

Open a PR and continue with the next independent ticket. Use a rebase merge, never a squash or a merge commit, so the branch commits stay in `main`. Do not wait for the check. Revisit the PR only when a requested check fails or when the next work depends on it. Batch related tickets into one PR so one check covers them. Auto-merge is disabled on the repository, so merge the PR yourself once the local check, or the requested hosted check, is green.

## Faster PR checks

The default GitHub-hosted runner starts cold. Two options make the check faster:

- **sccache.** Add `mozilla-actions/sccache-action`, set `RUSTC_WRAPPER=sccache` and `SCCACHE_GHA_ENABLED=true`. The GitHub Actions cache holds compiled objects between runs.
- **Self-hosted runner.** Register a persistent Linux x86_64 runner with a warm `target/` directory. A self-hosted runner executes code from the repository, so only use it on a private repository or for trusted branches; never expose it to untrusted pull requests.
