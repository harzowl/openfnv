# Research 395: Verify reusable CI and outdated-rule notification mechanics

Status: research note for wayfinder ticket #395. The shared destination and constraints are in map #392. Findings were checked against GitHub's reusable-workflow and Actions documentation and against OpenFNV's existing `.github/workflows/` and `.githooks/`.

## Question

What GitHub mechanics should `harzowl/agent-rules` use for reusable CI/CD, the blocking outdated-rules check and mandatory git hooks?

## Key constraint: reusable workflows live under `.github/workflows/`

GitHub only resolves cross-repository reusable workflows from the called repository's `.github/workflows/` directory (`uses: owner/repo/.github/workflows/file.yml@ref`). Workflow files under `ci/github/` cannot be called that way. Therefore the callable workflows are checked in at `.github/workflows/` in `agent-rules`:

- `format.yml`
- `lint.yml`
- `tests.yml`
- `hygiene.yml`
- `outdated.yml`

`ci/github/` holds the rest of the GitHub material: generic issue templates, pull request template, a composite action for installing formatters and documentation. This is a narrower layout than the map's original `ci/github/` bullet and was recorded while resolving this ticket.

## Reusable workflow design

All callable workflows use `on: workflow_call`, `permissions: contents: read`, pinned tool versions and `actions/checkout@v7` with `submodules: recursive`.

- `format.yml` inputs: `rust_toolchain` (default `1.100.1`) and `format_command` (default `tools/format.sh --check`). It installs Rust with rustfmt, `taplo@0.10.0`, `shfmt@3.15.0`, `ruff==0.17.4`, `prettier@3.10.1` and `nixfmt v1.5.0`, then runs the command.
- `lint.yml` inputs: `rust_toolchain`, `lint_command` (default `tools/check.sh`), `system_packages`, `install_cargo_deny` (default false) and `install_format_tools` (default true). It installs Rust with clippy, cache, optional cargo-deny, optional format tools and apt packages, then runs the lint command. OpenFNV sets `install_format_tools: false` because `tools/lint.sh` does not check formatting; the preset leaves it true because `tools/check.sh` checks formatting.
- `tests.yml` inputs: `rust_toolchain`, `test_command` (default `cargo test --workspace`), `doc_test_command` (default `cargo test --workspace --doc`), `system_packages` and `install_nextest`. It installs Rust, cache, optional nextest and apt packages, then runs each non-empty command.
- `hygiene.yml` inputs: `script_path` (default `docs/agent-rules/helpers/python/hygiene.py`) and `config_path` (`hygiene.toml`). It runs the Python hygiene scanner under `python3`.
- Docs-only skipping stays in each consumer caller: a `changes` job using `dorny/paths-filter@v3` with the docs allowlist, and the reusable-workflow job has `needs: changes` and `if: always() && (event != pull_request || docs_only != 'true')`. Format always runs; the allowlist fails closed.

`agent-rules` self-hosting runs `tools/check.sh` directly, calls its own `format.yml` and `hygiene.yml` with `uses: ./.github/workflows/...`, and its hooks run the same shared scripts.

## Weekly outdated-pin workflow

`outdated.yml` accepts `submodule_path` (default `docs/agent-rules`) and `agent_rules_repo` (default `harzowl/agent-rules`); callers must grant `contents: read` and `issues: write`.

The job checks out without submodules, reads the superproject gitlink SHA with `git ls-tree HEAD -- "$SUBMODULE_PATH"`, reads upstream `refs/heads/main` with `git ls-remote`, and exits when equal. When different it uses `gh api repos/<repo>/compare/<pinned>...<upstream>` to get commit count and messages, builds an issue body recommending `helpers/shell/agent-rules update`, searches open issues for the title `Update agent-rules pin`, and edits the first match or creates one. The caller template runs weekly (`0 6 * * 1`) and on `workflow_dispatch`.

## status, update and blocking pre-push helpers

`helpers/shell/agent-rules` (POSIX sh) has three subcommands with optional `--path`:

- `status`: compares the superproject `HEAD` gitlink SHA with upstream `main`; exits 0 when equal, 1 when behind and 2 when the gitlink or upstream cannot be read.
- `update`: runs `git submodule update --init --remote <path>`, reads the new submodule HEAD, stages the submodule pointer, rewrites the old pinned SHA in `.github/workflows/*.yml` and stages those files; prints review-and-commit guidance.
- `check-push`: exits 0 only when pinned equals upstream; otherwise prints the blocking reason and exits 1. It is intended for pre-push hooks.

OpenFNV's `.githooks/pre-push` keeps its protected-branch and branch-pattern validation, then runs `docs/agent-rules/helpers/shell/agent-rules check-push || status=1` and exits non-zero if either fails. If the submodule helper is not executable it blocks the push with an initialization instruction, so an uninitialized submodule cannot bypass the check. The hook never uses a skip variable or bypass.

The consumer `AGENTS.md` managed block instructs a session to run `status` before work and offer `update` when behind. `update` checks the remote through `git ls-remote`; a missing remote or unreachable upstream fails closed in both `status` and `check-push`.

## GitHub limitations and setup caveats

- Reusable workflows cannot be called from `ci/github/`; file location under `.github/workflows/` is mandatory.
- A schedule trigger must live in the caller workflow; reusable workflows only expose `workflow_call`.
- Issue creation by the outdated workflow needs `issues: write`; repositories can restrict the default token, so the caller must grant it explicitly.
- Reusable workflow refs are pinned to a commit SHA by the helper update flow; changing the submodule path or repo name requires updating `--path` and the workflow callers.
- The docs-only `changes` job lives in the caller because the reusable workflow jobs only know inputs and cannot inspect the caller's diff allowlist.
- Job-level `permissions`, `needs` and `if` work on reusable-workflow caller jobs in GitHub Actions.
