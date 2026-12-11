# Agent notes

This folder is the agent-only layer. It points at the shared docs; it does not duplicate them.

- Rules: [CONTRIBUTING.md](../../CONTRIBUTING.md)
- Docs index: [../README.md](../README.md)
- Format facts: [../formats/](../formats/)
- Decisions: [../adr/](../adr/)
- Local working memory: `.scratch/` at the repo root, gitignored.

## How to work

- At the start and end of every task, check the repository issues. Read the issue that covers the work, update it with what changed, and close it only when its exit test passes. If the work reveals a new gap, open or update an issue for it.
- When asking a design question, include a concrete code example for each option when one clarifies the choice.
- Open a PR with auto-merge enabled and continue with the next independent ticket. Do not wait for the check unless the next work depends on it. Batch related tickets into one PR. See [CI](../ci.md).
- Do not wait on background jobs or CI with `sleep`, `for`, or `until` polling loops. The harness reports background completion automatically; otherwise check once when you are ready to act. Use the time for independent work.
- Use `tools/trace_report.py` for Trace Event Format reports. Do not paste one-off Python into the shell for trace analysis.
- A mismatch with the original game is a parity issue. Use `type:parity`, establish the original behaviour from primary sources first, and reproduce it. Do not invent fallbacks, neutral colours, or changed placement to hide the mismatch.
- End every phase with a concrete user test list and a note on how the phase moves toward the end product: a working open-source clean-room Fallout: New Vegas engine. Wait for approval. If the user finds a failure, fix it, re-run the checks, and present it again. Repeat until approved; do not start the next phase.
- OpenFNV is clean-room. The local decompilation is a hint that can shorten the search, never the solution. You may look up game-data facts such as form types, FormIDs and record relationships, but never use it as implementation guidance. Its codebase cleanliness and structure can be inaccurate or assumed. Never copy its code, decompiler-generated code identifiers, comments, structure or assets; confirm against the original game/public docs and write independent code.

- Data-related tools live in `tools/` and are Python with the standard library. Parity harnesses, dataset scans, evidence and fingerprints never go into the Rust workspace or the game binary.

Add a note here only when it helps agents and would be noise for humans. If humans need it, move it into `docs/`.
