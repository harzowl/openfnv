# Agent notes

This folder is the agent-only layer. It points at the shared docs; it does not duplicate them.

- Rules: [CONTRIBUTING.md](../../CONTRIBUTING.md)
- Docs index: [../README.md](../README.md)
- Format facts: [../formats/](../formats/)
- Decisions: [../adr/](../adr/)
- Local working memory: `.scratch/` at the repo root, gitignored.

## How to work

- When asking a design question, include a concrete code example for each option when one clarifies the choice.
- Do not wait on background jobs or CI with `sleep`, `for`, or `until` polling loops. The harness reports background completion automatically; otherwise check once when you are ready to act. Use the time for independent work.
- Use `tools/trace_report.py` for Trace Event Format reports. Do not paste one-off Python into the shell for trace analysis.

Add a note here only when it helps agents and would be noise for humans. If humans need it, move it into `docs/`.
