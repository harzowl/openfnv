# CI

Pull requests run three parallel jobs:

- **format:** Rust, TOML, Nix, shell, Python, Markdown, YAML and JSON with pinned tools. No Nix in CI; Taplo, shfmt, nixfmt, Ruff and Prettier are installed directly. The pre-commit hook still uses the dev shell, so local and CI versions must be moved together.
- **lint:** `xtask check`, the parity ledger, the Python tests, clippy, the workspace docs with private items and rustdoc warnings denied, and `cargo deny`. The cheap checks run before clippy so a trivial failure reports in seconds.
- **test:** the workspace tests through nextest, excluding the app binary, which has no tests.

The jobs also run on manual dispatch. They do not run on a `main` push: a rebase merge lands the same tree the pull request checks already validated. Parallel jobs trade extra runner minutes for a shorter wall time; the single sequential job took about five minutes, the split takes about two and a half.

Release builds are not automated yet.

## Non-blocking loop

Open a PR with auto-merge enabled and continue with the next independent ticket. Use a rebase merge, never a squash or a merge commit, so the branch commits stay in `main`. Do not wait for the check. Revisit the PR only when the check fails or when the next work depends on it. Batch related tickets into one PR so one check covers them.

## Faster PR checks

The default GitHub-hosted runner starts cold. Two options make the check faster:

- **sccache.** Add `mozilla-actions/sccache-action`, set `RUSTC_WRAPPER=sccache` and `SCCACHE_GHA_ENABLED=true`. The GitHub Actions cache holds compiled objects between runs.
- **Self-hosted runner.** Register a persistent Linux x86_64 runner with a warm `target/` directory. A self-hosted runner executes code from the repository, so only use it on a private repository or for trusted branches; never expose it to untrusted pull requests.
