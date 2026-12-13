# CI

Pull requests run three workflows, each in its own file:

- **Format** (`format.yml`): Rust, TOML, Nix, shell, Python, Markdown, YAML and JSON with pinned tools. No Nix in CI; Taplo, shfmt, nixfmt, Ruff and Prettier are installed directly. The pre-commit hook still uses the dev shell, so local and CI versions must be moved together.
- **Lint** (`lint.yml`): `xtask check`, the parity ledger, the Python tests, clippy, the workspace docs with private items and rustdoc warnings denied, and `cargo deny`. The cheap checks run before clippy so a trivial failure reports in seconds.
- **Tests** (`tests.yml`): the workspace tests through nextest, excluding the app binary, which has no tests.

Each workflow also runs on manual dispatch, so a single check can be rerun without starting the others. None runs on a `main` push: a rebase merge lands the same tree the pull request checks already validated. Parallel workflows trade extra runner minutes for a shorter wall time; the single sequential job took about five minutes, the split takes about two and a half.

## Docs-only changes

Lint and Tests ignore a pull request whose changed files are all documentation — `*.md`, `docs/**`, `LICENSE` or an issue template — through `paths-ignore`, so those workflows do not start. Format still runs. The ignore list fails closed: any path outside it, including an unrecognized new root file, starts both workflows. Changes under `crates/`, `apps/`, `xtask/`, `tools/`, `parity/`, the manifests, the lockfile, the flake or CI configuration are code.

The docs-only shortcut applies to every author because it depends only on the diff, and Format still runs. A non-maintainer's code pull request always runs Lint and Tests.

## Maintainer verification

A maintainer who has run the complete local check may add the `ci:skip` label. With the label, all three workflows skip.

The label is honoured only when the pull request author is an owner, member or collaborator. A pull request from a non-maintainer runs the full check even if the label is present, so the shortcut cannot bypass CI for outside contributions.

The complete local check is:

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

Paste the commands and their result in a pull request comment before adding the label. The label is read when a workflow starts, so add it before the final push or cancel the running workflow. Never add it for code you have not run. Agents do not add it unless the maintainer says the local check passed.

Release builds are not automated yet.

## Non-blocking loop

Open a PR and continue with the next independent ticket. Use a rebase merge, never a squash or a merge commit, so the branch commits stay in `main`. Do not wait for the check. Revisit the PR only when the check fails or when the next work depends on it. Batch related tickets into one PR so one check covers them. Auto-merge is disabled on the repository, so merge the PR yourself once the checks are green.

## Faster PR checks

The default GitHub-hosted runner starts cold. Two options make the check faster:

- **sccache.** Add `mozilla-actions/sccache-action`, set `RUSTC_WRAPPER=sccache` and `SCCACHE_GHA_ENABLED=true`. The GitHub Actions cache holds compiled objects between runs.
- **Self-hosted runner.** Register a persistent Linux x86_64 runner with a warm `target/` directory. A self-hosted runner executes code from the repository, so only use it on a private repository or for trusted branches; never expose it to untrusted pull requests.
