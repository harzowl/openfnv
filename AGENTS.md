# Agent entry point

Read, in this order:

1. `CONTRIBUTING.md` — branches, commits, code, and writing rules.
2. `docs/README.md` — the shared docs index.
3. `docs/formats/` — format facts.
4. `docs/adr/` — settled decisions.
5. `docs/agents/README.md` — agent-only navigation.

Before starting and after finishing work, check the repository issues. Read and update the issue that covers the task, close it when its exit test passes, and file a new issue for any gap you find. Details are in `docs/agents/README.md`.

Working state, blockers, and local paths live in `.scratch/`, which is gitignored. Do not copy shared facts into `.scratch/` or `docs/agents/`.
