# Agent notes

This folder is the agent-only layer for OpenFNV. Rules that humans also need belong in `CONTRIBUTING.md` or `docs/`, not here. This folder links to shared docs; it does not duplicate them.

Shared rules for every repository live in the pinned `docs/repo-kit` submodule. Read [`docs/repo-kit/rules/README.md`](../../docs/repo-kit/rules/README.md) first, then the OpenFNV-specific files in this order:

1. [STYLE.md](../../STYLE.md) — OpenFNV code, settings and diagnostic style.
2. [CONTRIBUTING.md](../../CONTRIBUTING.md) — OpenFNV labels, reference, parity, hooks and ledger rules.
3. [docs/README.md](../README.md) — the shared docs index.
4. [docs/parity/](../parity/) — the oracle, the ledger and the evidence rules.
5. [docs/formats/](../formats/) — format facts.
6. [docs/adr/](../adr/) — settled decisions.
7. This file — OpenFNV agent-only navigation and working rules.

Local working memory lives in `.scratch/` at the repository root, which is gitignored. Do not copy shared facts into `.scratch/` or this folder.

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

## Commits

Follow the shared commit rules in [`docs/repo-kit/rules/general/git.md`](../../docs/repo-kit/rules/general/git.md). OpenFNV scopes are listed in [CONTRIBUTING.md](../../CONTRIBUTING.md#commits).

A data-to-frame change stacks commits in dependency order: `feat(data): decode X`, `feat(world): store X`, `feat(loader): load X`, `feat(render): draw X`, `test(render): exercise X on retail data`, `docs: describe X`, `chore(parity): mark X`. Keep parity ledger rows in their own `chore(parity):` commit.

## Parity claims

- Never set `verified` or `partial-verified`. Only the maintainer adds an entry to `parity/confirmations.toml`, after the end-user reports that the function matches the game.
- A confirmation is per function. Confirming part of A makes A `partial-verified`; B and every other row stay as they were.
- Never create or edit a confirmation without an explicit end-user report naming the function and what was tested.
- When a commit changes a Rust file named by a covered ledger row, update the row or add a `Parity: reviewed` trailer. The commit-msg hook enforces the decision.
- The pre-commit hook runs the ledger checker, including confirmation scope. Do not bypass it.

## Code and dependencies

Follow shared dependency and Rust rules in [`docs/repo-kit/rules/README.md`](../../docs/repo-kit/rules/README.md), including the [workspace policy](../../docs/repo-kit/rules/rust/workspace.md) configured in [`xtask.toml`](../../xtask.toml).

- The parity clock, determinism, substitutes and numeric provenance follow [ADR 0004](../adr/0004-parity-clock-determinism-and-value-provenance.md).
- Apply shared scalability and robustness rules while keeping valid retail-file regressions passing. Behavioural parity constrains every optimisation: scalability changes may alter memory, concurrency and timing, but not observable retail-file behaviour.
- `cargo run --package xtask -- check` enforces the shared Rust and configured workspace checks plus OpenFNV type, role and unit rules, and checks the generated configuration reference. Keep OpenFNV package layout, dependency direction, restricted Bevy/wgpu ownership, crate content and manifest baseline values in [`xtask.toml`](../../xtask.toml), not in local scanners.
- A setting is one field. Never hand-wire it into app startup, a runtime resource constructor, an in-game binding table or metadata; the schema derive generates defaults, runtime accessors and in-game controls. See [No manual setting wiring](../../STYLE.md#no-manual-setting-wiring).

## Ledger

- `parity/ledger.tsv` is generated. Edit only `status`, `rust_path`, `test` and `note` in a row.
- Regenerate with `python3 tools/parity/ledger.py generate --reference "$OPENFNV_REFERENCE_DIR"`.
- Update `parity/baseline.toml` with `python3 tools/parity/ledger.py baseline`, then run the checker.
- Never commit the unit map, a reference source path or a symbol name.

## Tests

- Every covered function names a test in its ledger row; test tiers live in [STYLE.md](../../STYLE.md#tests).
- Every claim about behaviour, 3D or visuals needs a reproducible check.
- The retail oracle decides parity. An AI-written test is not evidence until it is anchored to a capture, a public format or a reproducible observation.

## Tools

Follow the shared Python tool rules in [`docs/repo-kit/rules/python/tools.md`](../../docs/repo-kit/rules/python/tools.md). OpenFNV parity harnesses, dataset scans, evidence writers and comparisons go under `tools/`, not into the Rust workspace or the game binary. Tools are read-only with respect to the game installation and must not print host paths. Use `tools/trace_report.py` for Trace Event Format reports; do not paste one-off Python into the shell for trace analysis.
