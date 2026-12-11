# CI

Pull requests run the fast check: format, clippy, `xtask check`, `cargo deny` and the workspace tests. The check also runs on manual dispatch. It does not run on a `main` push: a rebase merge lands the same tree the pull request check already validated. Release builds are not automated yet; [#430](https://github.com/harzowl/openfnv/issues/430) tracks restoring them.

## Non-blocking loop

Open a PR with auto-merge enabled and continue with the next independent ticket. Use a rebase merge, never a squash or a merge commit, so the branch commits stay in `main`. Do not wait for the check. Revisit the PR only when the check fails or when the next work depends on it. Batch related tickets into one PR so one check covers them.

## Faster PR checks

The default GitHub-hosted runner starts cold. Two options make the check faster:

- **sccache.** Add `mozilla-actions/sccache-action`, set `RUSTC_WRAPPER=sccache` and `SCCACHE_GHA_ENABLED=true`. The GitHub Actions cache holds compiled objects between runs.
- **Self-hosted runner.** Register a persistent Linux x86_64 runner with a warm `target/` directory and run the check job on it. This turns the build into seconds. A self-hosted runner executes code from the repository, so only use it on a private repository or for trusted branches; never expose it to untrusted pull requests.
