# Contributing

## Issues, branches and PRs

Each PR comes from one branch and names the issue it advances.

1. Pick an issue.
2. Branch from `main`: `<type>/<issue>-<slug>`, for example `feat/42-bsa-reader`.
3. Do the work.
4. Open a PR whose body starts with `Closes #<issue>` when the issue is done, or `Part of #<issue>` while work remains.
5. Merge with a rebase merge when the issue's done condition is met.

Do not push to `main`. A PR that closes an issue is merged only when the issue's done condition is met. A partial PR says `Part of #<issue>` and leaves the issue open.

Only rebase merges are allowed. Do not use a merge commit or a squash merge: the individual branch commits are the project history, and a squash replaces them with one PR title.

## Public issues and pull requests

Issues and pull requests are public project records. Write them so any user can reproduce and understand them.

- Do not include local paths, temporary directories, local configuration files, machine-specific values or personal environment details.
- Do not paste local test commands, shell transcripts or private logs. Describe reproduction and verification in game terms.
- A documented project command is allowed only when it is not tied to a local file or directory.
- Never attach game assets, decompiled output, captures, saves or screenshots of the retail game.

## Labels

Wayfinder labels are used for the map and its decision tickets:

- `wayfinder:map`, `wayfinder:research`, `wayfinder:prototype`, `wayfinder:grilling`, `wayfinder:task`

Every implementation issue has exactly one type label and at least one scope label:

- `type:bug`, `type:enhancement`, `type:parity`
- `scope:documentation`, `scope:build`, `scope:formats`, `scope:engine`, `scope:render`, `scope:physics`, `scope:game`, `scope:input`, `scope:assets`, `scope:cli`

Do not invent labels. A map or decision ticket uses its `wayfinder:` label instead of a type and scope.

## Branches

Types: `build`, `chore`, `ci`, `docs`, `feat`, `fix`, `perf`, `refactor`, `research`, `style`, `test`.

The slug is lowercase words separated by hyphens.

## Commits

`type(scope): description`, 72 characters max. Body required; say why, not what.

Scopes: `formats`, `engine`, `render`, `physics`, `game`, `input`, `assets`, `cli`, `docs`, `ci`, `deps`, `xtask`, `repo`.

Split a PR into small commits that are easy to review. One commit carries one coherent change; unrelated edits go in separate commits.

## Reference policy

The public Fallout: New Vegas decompilation is reference material. It tells us what the original does; it is not a source tree.

- Never copy decompiled code, comments, structure or decompiler-generated identifiers into this repository.
- A reading from the reference is a hypothesis until the retail oracle or public documentation confirms the behaviour.
- Do not commit the reference checkout, its output, game assets or capture files.
- Record behaviour findings in our own words, in the issue or a format page.

A mismatch with the original game is a parity issue. Establish the original behaviour first, then reproduce it. Do not invent fallbacks, neutral values or changed placement to hide a mismatch.

## Dependencies

Use the latest stable release and the features it provides.

- Before writing plumbing, check whether a maintained crate already does it. Platform directories, path handling and diagnostics come from crates such as `etcetera` and `tracing`.
- Read the release notes for every version between the locked and target versions, not only the newest one.
- Search our code for custom implementations that the new version now provides, and adopt the upstream feature when it does the same job.
- Do not wrap a crate in a thin abstraction unless the wrapper buys testability or isolates a boundary we may replace.
- Move coupled crates together.
- Record a hold with the reason and the condition that unblocks it when a crate cannot move.
- A blind `cargo update` is not an upgrade.
- Dependencies must be GPLv3-compatible. `cargo-deny` enforces the allowlist.

The decision is recorded in [ADR 0005](docs/adr/0005-reuse-maintained-crates.md).

## Code style

Code, rustdoc, documentation, settings, diagnostics, tool and test style rules
live in [STYLE.md](STYLE.md).

## Hooks

Enable the tracked hooks once per clone:

```sh
git config core.hooksPath .githooks
```

The pre-commit hook runs `tools/format.sh`, which formats Rust, TOML, Nix, shell, Python, Markdown, YAML and JSON files, re-stages the commit, then checks the whole tree. It also checks the workspace documentation with rustdoc warnings denied and the `xtask` repository rules.

The pre-push hook then runs `tools/check.sh`, which matches the three workflows: format, `xtask`, the parity ledger, the Python tests, clippy, docs, `cargo deny` and nextest. The `Format` workflow installs the same tools directly; it does not use Nix.

Never bypass a hook — `--no-verify`, a skip variable, `[skip ci]`, a changed `core.hooksPath`, deleting a hook or editing it into a no-op. A commit or push is valid only if the hooks actually ran; fix the failure. See [CI](docs/ci.md) for the workflows and their filters.

A pull request authored by an owner, member or collaborator does not run CI by default, because the pre-push hook already ran the full local check. Add the `ci:run` label to request the hosted check; adding the label starts it, and later pushes keep running it while the label stays on. Outside pull requests always run the check.

The hooks re-enter the flake when Nix is available and the dev shell is not already active, so the pinned toolchain is used. The pre-push hook also rejects pushes to `main` and branch names that do not match the pattern.

## Parity ledger

Every in-scope function has a row in [`parity/ledger.tsv`](parity/ledger.tsv). The ledger is generated from the pinned reference; `status`, `rust_path`, `test` and `note` survive a regeneration.

- Mark an implementation by setting `status`, `rust_path` and `test` in its row.
- Run `python3 tools/parity/ledger.py baseline` and `python3 tools/parity/ledger.py check` in the same change.
- The baseline is a ratchet. A change that lowers coverage fails CI.
- Never commit the local unit map, a reference source path or a symbol name.

The guide is [docs/parity/ledger.md](docs/parity/ledger.md).

## Tests

Logic, 3D, behaviour and visuals need reproducible checks, not subjective
impressions. Test tiers and test code style live in [STYLE.md](STYLE.md#tests).

- Every partial, implemented or verified function has a test named in its ledger
  row; a partial row also names the missing behaviour. A subsystem smoke test or
  a screenshot is not per-function coverage.
- Only the maintainer adds an entry to `parity/confirmations.toml`, after the
  end-user reports a result. `partial-verified` covers that function's confirmed
  subset; the other rows stay unchanged.
- A commit that changes a Rust file named by a covered row updates the row or
  carries a `Parity:` trailer explaining that the claim is unchanged.
- The retail oracle decides parity. A test written by a model is not evidence
  until it is anchored to a capture, a public format, or a reproducible
  observation.

Every phase ends with a user-testable checklist. Do not start the next phase
until the user confirms the previous one.

## Warnings

A warning or error is either fixed or tracked. "Pre-existing" is not a reason to leave it.

- If a warning is real but out of scope for the current change, open an issue with the command, the full output, the commit and the suspected cause, then link it.
- Do not suppress a warning to make a check pass.
