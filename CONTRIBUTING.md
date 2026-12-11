# Contributing

## Issues, branches and PRs

Each PR comes from one branch and names the issue it advances.

1. Pick an issue.
2. Branch from `main`: `<type>/<issue>-<slug>`, for example `chore/19-repo-workflow`.
3. Do the work.
4. Open a PR whose body starts with `Closes #<issue>` when the issue is done, or `Part of #<issue>` while work remains.
5. Merge with a rebase merge when the issue's done condition is met.

Do not push to `main`. A PR that closes an issue is merged only when the issue's done condition is met. A partial PR says `Part of #<issue>` and leaves the issue open.

Only rebase merges are allowed. Do not use a merge commit or a squash merge: the individual branch commits are the project history, and a squash replaces them with one PR title.

## Public issues and pull requests

Issues and pull requests are public project records. Write them so any user can reproduce and understand them.

- Do not include local paths, temporary directories, local configuration files, machine-specific values, or personal environment details.
- Do not paste local test commands, shell transcripts, or private logs. Describe reproduction and verification in game terms.
- A documented project command is allowed only when it is not tied to a local file or directory.

## Labels

Only these labels exist:

- `type:bug`, `type:enhancement`, `type:parity`
- `scope:documentation`, `scope:build`, `scope:formats`, `scope:engine`, `scope:render`, `scope:physics`, `scope:game`, `scope:input`, `scope:assets`, `scope:cli`

Every issue has exactly one type label and at least one scope label. Do not invent labels.

## Branches

Types: `build`, `chore`, `ci`, `docs`, `feat`, `fix`, `perf`, `refactor`, `research`, `style`, `test`.

The slug is lowercase words separated by hyphens.

## Commits

`type(scope): description`, 72 characters max. Body required; say why, not what.

Scopes: `formats`, `engine`, `render`, `physics`, `game`, `input`, `assets`, `cli`, `docs`, `ci`, `deps`, `xtask`, `repo`.

Split a PR into small commits that are easy to review. One commit carries one coherent change; unrelated edits go in separate commits.

## Code

- Rust and Bevy.
- No duplicated logic. Shared helpers live in a crate, not copied into callers.
- Comment non-obvious logic: format quirks, bit tricks, parity rules, and anything a senior developer would have to reverse-engineer. Do not restate the code.
- Blank lines separate ideas and nested blocks.
- Put a blank line before a doc comment or outer attribute that starts a new item, field, or section. It otherwise reads as part of the previous item. `xtask check` enforces this for every doc comment and `#[...]` attribute; the first field or variant after `{` is exempt.
- No original game assets. No copied code or identifiers.
- Dependencies must be GPLv3-compatible.

## Tools

Data-related tools live in `tools/` and are written in Python with the standard library. They are development tools, not part of the game binary.

- Parity harnesses, dataset scans, evidence writers, fingerprints and comparisons go under `tools/`, not into a Rust crate.
- The game binary keeps only runtime behaviour, including `openfnv data-audit` for game-data access.
- Tools must be read-only, must not print or commit host paths, and must have runnable tests.
- Add a Python dependency only when the standard library cannot do the job, and make the licence GPLv3-compatible.

## Naming

Name things by the game concept they represent. A struct should read the same in our code and in a design discussion.

- No decompiler-style identifiers: numeric suffixes, offset-derived names, or `Unk`/`FUN`/`sub_` patterns.
- No names copied from an external reconstruction. If a name only makes sense next to a disassembly, rename it.
- Format vocabulary stays at the parser boundary. Inside and above it, use domain types.
- Prefer the term a player or designer would use, then the term the format uses.

## Rust

- Model closed sets as enums and handle them with `match`. Do not pass strings or raw integers through the codebase.
- Newtypes for IDs, units, and indices that could be swapped silently.
- Name every structure. Every field has a name, including single-field newtypes (`pub struct FormId { raw: u32 }`). No tuple structs, no tuple enum variants, and no anonymous tuples in public APIs or stored data. A local tuple is fine when a name adds nothing.
- No magic numbers inline. Name masks, limits, and bit flags in a `const` with a doc comment, or wrap them in a newtype with named accessors. Constants inline, so there is no runtime cost.
- No `#[allow(clippy::...)]` or `#[expect(clippy::...)]`. If clippy complains, fix the code. `xtask check` rejects both.
- `Result` with typed errors at boundaries. No panics for bad input.
- Borrow instead of cloning. Take `&str` rather than `String` in APIs.
- `unsafe` only when it buys a measured speed or memory win that safe code cannot. Put `#[allow(unsafe_code)]` and a `// SAFETY:` comment on the item. Crate roots use `#![deny(unsafe_code)]`.

## One home per fact

Every rule, list, and constant has one canonical home. Everything else links to it or derives from it.

- Do not copy a rule into several docs. Link the canonical section.
- Do not copy a list into code and config. Generate one from the other.
- Do not duplicate an enum or constant across crates. Define it once and re-export.
- If a check can enforce a rule, enforce it once in `xtask check` or CI instead of restating it in prose.

Two copies drift. One source cannot.

## Writing

Docs are written for someone who wants to do a thing.

- No filler sentences. If a sentence can go without losing information, delete it.
- Say it once. Do not restate the previous sentence.
- Prefer concrete nouns and verbs. "The flake pins Rust 1.95" beats "The flake is a nice way to get Rust".
- One idea per sentence.
- No slogans or headline fragments. Write the rule as a sentence with a subject and a verb, not a list of nouns.
- No filler openers: "It's worth noting", "In other words", "Note that".

## Hooks

Enable the tracked hooks once per clone:

```sh
git config core.hooksPath .githooks
```

The pre-push hook rejects pushes to `main` and branch names that do not match the pattern.

## Tests

Logic, 3D, and visuals need reproducible checks, not vibes.

## Warnings

A warning or error is either fixed or tracked. "Pre-existing" is not a reason to leave it.

- If a warning is real but out of scope for the current change, open an issue with the command, the output, and the suspected cause, then link it.
- Do not suppress a warning to make a check pass.
