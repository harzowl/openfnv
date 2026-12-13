# CI

Three workflows cover pull requests, each in its own file:

- **Format** (`format.yml`): Rust, TOML, Nix, shell, Python, Markdown, YAML and JSON with pinned tools. No Nix in CI; Taplo, shfmt, nixfmt, Ruff and Prettier are installed directly. The pre-commit hook still uses the dev shell, so local and CI versions must be moved together.
- **Lint** (`lint.yml`): `xtask check`, the parity ledger, the Python tests, clippy, the workspace docs with private items and rustdoc warnings denied, and `cargo deny`. The cheap checks run before clippy so a trivial failure reports in seconds.
- **Tests** (`tests.yml`): the workspace tests through nextest, excluding the app binary, which has no tests.

Each workflow also runs on manual dispatch, so a single check can be rerun without starting the others. None runs on a `main` push: a rebase merge lands the same tree the pull request checks already validated. Parallel workflows trade extra runner minutes for a shorter wall time; the single sequential job took about five minutes, the split takes about two and a half.

## Maintainer pull requests

A pull request authored by an owner, member or collaborator does not start the workflows by default. The pre-commit hook already formats the tree, builds the docs and runs `xtask check`; run the rest of the local check when the change needs it, then merge without waiting for a runner.

Add the `ci:run` label when you want the hosted check as well. Adding the label starts the workflows, and later pushes keep running them while it stays on. Remove it to return to the local-only default.

Agents do not add `ci:run` unless the maintainer asks. A pull request from anyone else always runs the check and cannot opt out.

## Docs-only changes

Lint and Tests start a small `changes` job that classifies the diff against a docs allowlist — `*.md`, `docs/**`, `LICENSE` and `.github/ISSUE_TEMPLATE/**`. When every changed file matches, the lint and test jobs are skipped, but their check runs still exist, so a branch ruleset can require them. Format always runs for an outside pull request. The allowlist fails closed: any path outside it, including an unrecognized new root file, runs the full job. Changes under `crates/`, `apps/`, `xtask/`, `tools/`, `parity/`, the manifests, the lockfile, the flake or CI configuration are code.

## Local check

The pre-commit hook covers the fast gate. Run the rest before merging a change that touches code:

```sh
tools/format.sh --check
cargo clippy --workspace --all-targets -- -D warnings
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --document-private-items
cargo run --quiet --package xtask -- check
python3 tools/parity/ledger.py check
python3 -m unittest discover -s tools/parity/tests
python3 -m unittest discover -s tools/oracle/tests
cargo deny check
cargo nextest run --workspace
```

The pre-commit hook runs the format, docs and `xtask` checks on every commit. It does not run clippy, the workspace tests, `cargo deny` or the parity ledger; run those for the crates a change touches and note the result in the pull request when the change merges without CI.

Release builds are not automated yet.

## Non-blocking loop

Open a PR and continue with the next independent ticket. Use a rebase merge, never a squash or a merge commit, so the branch commits stay in `main`. Do not wait for the check. Revisit the PR only when a requested check fails or when the next work depends on it. Batch related tickets into one PR so one check covers them. Auto-merge is disabled on the repository, so merge the PR yourself once the local check, or the requested hosted check, is green.

## Faster PR checks

The default GitHub-hosted runner starts cold. Two options make the check faster:

- **sccache.** Add `mozilla-actions/sccache-action`, set `RUSTC_WRAPPER=sccache` and `SCCACHE_GHA_ENABLED=true`. The GitHub Actions cache holds compiled objects between runs.
- **Self-hosted runner.** Register a persistent Linux x86_64 runner with a warm `target/` directory. A self-hosted runner executes code from the repository, so only use it on a private repository or for trusted branches; never expose it to untrusted pull requests.
