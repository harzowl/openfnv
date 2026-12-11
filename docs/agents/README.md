# Agent notes

This folder is the agent-only layer. Agent-only documentation for AI agents belongs here, not in `CONTRIBUTING.md` or `docs/`, which are written for humans. This folder links to the shared docs; it does not duplicate them.

The root `AGENTS.md` is only the entry point and points here.

Read, in this order:

1. [CONTRIBUTING.md](../../CONTRIBUTING.md) — branches, commits, code, and writing rules.
2. [docs/README.md](../README.md) — the shared docs index.
3. [docs/formats/](../formats/) — format facts.
4. [docs/adr/](../adr/) — settled decisions.
5. This file — agent-only navigation and rules.

Local working memory lives in `.scratch/` at the repository root, which is gitignored. Do not copy shared facts into `.scratch/` or this folder.

## How to work

- At the start and end of every task, check the repository issues. Read the issue that covers the work, update it with what changed, and close it only when its exit test passes. If the work reveals a new gap, open or update an issue for it.
- Create issues the same way humans do: the same form, title rules, and labels. There is no AI-only label or format.
- Issues and pull requests are public. Never include local paths, temporary directories, local configuration files, machine-specific values, or local test invocations. Describe tests in game terms and keep local commands in `.scratch/`. The canonical rule is [Public issues and pull requests](../../CONTRIBUTING.md#public-issues-and-pull-requests).
- When asking a design question, include a concrete code example for each option when one clarifies the choice.
- Do not commit anything until the end-user confirms it works. Present the change and wait for approval before committing, including for documentation and rule edits. Once approved, split the work into atomic commits that are easy to review.
- Open a PR with auto-merge enabled and continue with the next independent ticket. Merge with a rebase merge (`gh pr merge --rebase`), never a squash or a merge commit, so every branch commit lands in `main`. Do not wait for the check unless the next work depends on it. Batch related tickets into one PR. See [CI](../ci.md).
- Do not wait on background jobs or CI with `sleep`, `for`, or `until` polling loops. The harness reports background completion automatically; otherwise check once when you are ready to act. Use the time for independent work.
- Use `tools/trace_report.py` for Trace Event Format reports. Do not paste one-off Python into the shell for trace analysis.
- A mismatch with the original game is a parity issue. Use `type:parity`, establish the original behaviour from primary sources first, and reproduce it. Do not invent fallbacks, neutral colours, or changed placement to hide the mismatch.
- Assumed or hallucinated implementations and values are prohibited. A behaviour or constant needs a source; if none exists, leave the gap visible and open an issue instead of filling it with a plausible guess. Temporary test code or a placeholder value must be named and commented as temporary and must link the issue that removes it.
- End every phase with a concrete user test list and a note on how the phase moves toward the end product: a working open-source clean-room Fallout: New Vegas engine. Wait for approval. If the user finds a failure, fix it, re-run the checks, and present it again. Repeat until approved; do not start the next phase.
- OpenFNV is clean-room. The local decompilation is a hint that can shorten the search, never the solution. You may look up game-data facts such as form types, FormIDs and record relationships, but never use it as implementation guidance. Its codebase cleanliness and structure can be inaccurate or assumed. Never copy its code, decompiler-generated code identifiers, comments, structure or assets; confirm against the original game/public docs and write independent code.
- Data-related tools live in `tools/` and are Python with the standard library. Parity harnesses, dataset scans, evidence and fingerprints never go into the Rust workspace or the game binary.

Add a note here only when it is agent-only. If humans need it, move it into `docs/`.
