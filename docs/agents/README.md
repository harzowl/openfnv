# Agent notes

This folder is the agent-only layer. Rules that humans also need belong in `CONTRIBUTING.md` or `docs/`, not here. This folder links to shared docs; it does not duplicate them.

Read, in this order:

1. [STYLE.md](../../STYLE.md) — code, rustdoc, documentation, settings and test style.
2. [CONTRIBUTING.md](../../CONTRIBUTING.md) — branches, commits, reference, dependencies, hooks and parity rules.
3. [docs/README.md](../README.md) — the shared docs index.
4. [docs/parity/](../parity/) — the oracle, the ledger and the evidence rules.
5. [docs/formats/](../formats/) — format facts.
6. [docs/adr/](../adr/) — settled decisions.
7. This file — agent-only navigation and working rules.

Local working memory lives in `.scratch/` at the repository root, which is gitignored. Do not copy shared facts into `.scratch/` or this folder.

## Environment

- On Nix or NixOS, run a missing command through Nix (`nix develop --command ...` or `nix shell <package> --command ...`) instead of installing it or skipping the check.
- Never use slower search commands when a fast replacement is available: use `rg` instead of `grep` and `fd` instead of `find`.
- Write instructions for the general case first, with Nix and NixOS as one supported setup. See [Documentation](../../STYLE.md#documentation).
- Never write wall-of-text Markdown lines. Keep a prose line under 500 characters, split separate ideas into paragraphs and use lists for enumerations.

## Working the map

- The map is [issue #1](https://github.com/harzowl/openfnv/issues/1). It holds decisions, not implementation work.
- An open, unblocked, unassigned child is takeable. Claim it by assigning it to yourself **before** any work.
- Resolve a ticket as the type its `wayfinder:` label names. Record the answer as a resolution comment, close the issue, and append a one-line decision to the map's **Decisions so far**.
- Do not resolve more than one ticket per session, except research tickets.
- Add newly surfaced tickets as children, then wire blocking edges. Keep the fog in **Not yet specified** until it is sharp enough to ticket.
- When a ticket sits beyond the destination, close it and record it under **Out of scope**.

## Assumptions

**IMPORTANT:** Never add behavior, values, placements or tuning that are assumed or have not been compared against retail without an inline comment marking the assumption and what needs to be checked against retail later. Tie every assumption and temporary stand-in to a tracking issue with `TODO(#issue):`, and remove the marker when retail evidence replaces it.

## Reference

- The decompilation checkout is external and machine-local. Never commit it, its output or its file layout.
- The pinned revision lives in [docs/parity/reference.md](../parity/reference.md).
- Read it to establish behaviour. Do not copy code, comments, structure or decompiler identifiers.
- A reference reading is a hypothesis until the retail oracle or public documentation confirms it.
- Never put line references, local paths or decompiler addresses in public issues, commits or docs. Keep them in `.scratch`.

## Oracle

- The retail game is the oracle. Never automate its graphical launch, send input or change the user's Steam configuration.
- Raw captures, saves and screenshots stay outside the repository. Never publish them.
- The oracle decides parity. An AI-written test is not evidence until it is anchored to a capture, a public format or a reproducible observation.
- A failing oracle run is a finding, not a reason to relax the test.

## Issues and PRs

- Issues and pull requests are public. Never include local paths, machine-specific values, capture directories or private logs.
- Create issues the way a human does: same forms, titles and labels. There is no AI-only label or format.
- At the start and end of a task, read the issue that covers the work, update it, and close it only when its exit test passes.
- Open a PR and continue with independent work. Merge with a rebase merge, never a squash or merge commit.
- Do not wait on CI with sleep loops. Continue with independent work; the harness reports completion.
- When asking a design question, include a concrete code example for each option when one clarifies the choice.

## Commits

- Do not commit until the user confirms the change works. Present the change and wait.
- Once approved, split the work into atomic commits.
- Plan the commit list before writing code. Each commit has one purpose, one `type(scope)` and a file set you can describe without the word "and".
- Every commit builds and passes its own tests on its own. Never make a later commit repair an earlier one in the same series.
- Keep the file set narrow. A commit that touches several crates is a signal to split. The only exceptions are a coordinated interface change (the signature plus every caller in one step), a workspace-wide rename, or a dependency that the same change requires.
- Never bundle:
  - two subsystems, such as data, world, loader and render;
  - a feature with an unrelated refactor or cleanup;
  - formatting with behaviour;
  - a dependency bump with feature work that does not need it;
  - a feature with the retail test that exercises it, when the feature can land first;
  - docs or ledger rows with code, when they can follow.
- Put tests with the behaviour they prove. Put documentation in its own `docs:` commit and parity rows in a `chore(parity):` commit.
- A commit touching dozens of files is presumed non-atomic. Split it, or justify each file group in the body.
- Before committing, run `git diff --cached --stat`. If the staged paths span unrelated crates or concerns, unstage everything and split until each staged group answers one question.
- When a change needs several layers, stack the commits in dependency order: formats and data, world, loader, host crate, tests, docs, ledger. Each layer lands buildable.
- A data-to-frame change therefore looks like: `feat(data): decode X`, `feat(world): store X`, `feat(loader): load X`, `feat(render): draw X`, `test(render): exercise X on retail data`, `docs: describe X`, `chore(parity): mark X`. Seven small commits, not one large one.
- A warning or error is fixed or tracked in a GitHub issue. "Pre-existing" is not a reason to ignore it.
- If a check fails and you believe the cause predates the change, open an issue with the command, the full output and the commit you saw it on, then link it from the change. Do not suppress it or bypass the hook.

## CI and hooks

- A maintainer-authored pull request skips CI by default. The pre-commit hook runs the fast gate and the pre-push hook runs `tools/check.sh`, which matches the workflows. Do not merge until that check passes.
- A commit or push is valid only if the hooks actually ran. Never make a hook not run, or return success without running its checks. That includes `git commit -n`/`--no-verify`, `git push --no-verify`, skip variables such as `SKIP` or `SKIP_CHECK`, `[skip ci]`/`[ci skip]`, a changed `core.hooksPath`, deleting a hook, or editing one into a no-op.
- If a hook fails, fix the cause. If the hook itself is wrong, change the hook in its own commit and explain why.
- Do not add `ci:run` unless the maintainer asks for the hosted check.
- Do not try to skip CI on an outside pull request; it always runs.

## Parity claims

- Never set `verified` or `partial-verified`. Only the maintainer adds an entry to `parity/confirmations.toml`, after the end-user reports that the function matches the game.
- A confirmation is per function. Confirming part of A makes A `partial-verified`; B and every other row stay as they were.
- Never create or edit a confirmation without an explicit end-user report naming the function and what was tested.
- When a commit changes a Rust file named by a covered ledger row, update the row or add a `Parity: reviewed` trailer. The commit-msg hook enforces the decision.
- The pre-commit hook runs the ledger checker, including confirmation scope. Do not bypass it.

## Temporary and debug code

- Track every temporary, diagnostic or debug-only path in an issue before it lands. The issue names the removal condition and the replacement.
- Mark the site with `TODO(#issue):` when it is easy to miss. Keep the marker short; the issue carries the reasoning.
- This covers debug keys, debug save formats, fixed cameras, fallbacks, diagnostic overlays, test-only shims in production paths and copied retail numbers that still need oracle measurement.
- When the replacement lands, delete the path and close the item in the same or a directly linked change.
- A shortcut that survives is promoted explicitly in a design or ADR, not left silent.

## Code and dependencies

- Use the latest stable crate versions and their current features. Read the changelog range before moving a crate, and adopt upstream features that replace custom code.
- The parity clock, determinism, substitutes and numeric provenance follow [ADR 0004](../adr/0004-parity-clock-determinism-and-value-provenance.md).
- Before implementing a utility, check whether a maintained crate already does it, then scan the workspace for an existing implementation.
- Before adding a worker, cache, index or parser, reuse the owning service or index instead of creating a parallel copy. Keep the parity guardrails in [Scalability and robustness](../../STYLE.md#scalability-and-robustness).
- New background work uses named threads, bounded queues, generation or cancellation checks and typed failure reporting; `xtask check` rejects raw spawns, unbounded channels and direct production `fs::write` calls.
- Add malformed-input and stress tests for new binary formats, streaming paths and caches, and keep valid retail-file regressions passing.
- Name the crate and its licence compatibility in the PR when a dependency is new.
- Make transitions hard to break. When a mode adds components or state, removing the mode must remove all of it, in both directions. Exercise the on to off and off to on path.
- `xtask check` enforces file size, function size, nesting, duplicate runs, comment spacing, named fields, documentation on every rustdoc-visible item, the `unsafe` rule and no shadow tables.
- A setting is one field. Never hand-wire it into app startup, a runtime resource constructor, an in-game binding table or metadata; the schema derive generates defaults, runtime accessors and in-game controls. See [No manual setting wiring](../../STYLE.md#no-manual-setting-wiring).
- Group related source files into a subdirectory/module when they form a family or subsystem. For example, put all `precipitation*.rs` files and their shader under a `precipitation/` module instead of beside unrelated modules. Audit the whole crate when organizing so related families are grouped consistently, not just one prefix.
- Modules that exist only for tests must live under a `tests/` subdirectory: use `src/tests/mod.rs`, never `src/tests.rs` or a sibling `tests.rs`, and extract inline `#[cfg(test)] mod tests` blocks into a `tests/` module file. Test support helpers follow the same rule.

## Ledger

- `parity/ledger.tsv` is generated. Edit only `status`, `rust_path`, `test` and `note` in a row.
- Regenerate with `python3 tools/parity/ledger.py generate --reference "$OPENFNV_REFERENCE_DIR"`.
- Update `parity/baseline.toml` with `python3 tools/parity/ledger.py baseline`, then run the checker.
- Never commit the unit map, a reference source path or a symbol name.

## AI-authorship checks

Before finishing a change, review the complete diff for typical model-authored mistakes. Mechanical checks catch some of them; you still own the rest.

- Duplicate helpers, branches, imports, constants or parallel data models. Reuse the owning type or shared helper; duplicated token windows are rejected by `xtask check`.
- Dead code, unused parameters, imports or fields, commented-out code, stray debug prints, placeholder comments, TODOs without an issue and leftover test scaffolding.
- Redundant wrappers that only rename an existing call, over-general abstractions with one caller, and new local copies of an existing subsystem.
- Unnecessary clones, allocations, temporary collections, string formatting or repeated lookups in hot per-frame and per-record paths.
- Duplicated validation, impossible-state guards and checks that restate invariants the type system or derive already enforces.
- Swallowed errors (`let _ =`, ignored `Result`, broad catches), production `expect`/`panic!` where a typed error belongs, and fallback values presented as verified facts.
- Hallucinated APIs, commands, settings, fields or format details. Verify names and behaviour against the code and reference instead of inventing plausible ones.
- Tests that mirror the implementation, assert tautologies, cover only the happy path or leave temporary files behind. Add the failure case the change claims to handle.
- Unrelated edits, drive-by renames, formatting churn or generated files outside the change's purpose.
- Comments or documentation that restate the code, claim unverified behaviour or contain a placeholder instead of the real fact.

Fix anything the review finds, or state the concrete reason beside the code when a pattern is intentional.

## Tests

- Every covered function names a test in its ledger row; test tiers live in [STYLE.md](../../STYLE.md#tests).
- Every claim about behaviour, 3D or visuals needs a reproducible check.
- End every phase with a concrete user test list and a note on how it moves toward a working engine. Wait for approval before starting the next phase.

## Tools

- Development tools live in `tools/` and are Python with the standard library.
- Parity harnesses, dataset scans, evidence writers and comparisons never go into the Rust workspace or the game binary.
- Tools must be read-only with respect to the game installation, must not print host paths, and must have tests.
- Use `tools/trace_report.py` for Trace Event Format reports. Do not paste one-off Python into the shell for trace analysis.
