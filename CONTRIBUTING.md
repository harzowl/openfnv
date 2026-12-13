# Contributing

## Issues, branches and PRs

Each PR comes from one branch and names the issue it advances.

1. Pick an issue.
2. Branch from `main`: `<type>/<issue>-<slug>`, for example `feat/42-bsa-reader`.
3. Do the work.
4. Open a PR whose body starts with `Closes #<issue>` when the issue is done, or `Part of #<issue>` while work remains.
5. Merge with a rebase merge when the issue's done condition is met.

Do not push to `main`. Only rebase merges are allowed. Do not use a merge commit or a squash merge: the individual branch commits are the project history.

## Public issues and pull requests

Issues and pull requests are public project records. Write them so any user can reproduce and understand them.

- Do not include local paths, temporary directories, local configuration files, machine-specific values or personal environment details.
- Do not paste local test commands, shell transcripts or private logs. Describe reproduction and verification in game terms.
- A documented project command is allowed only when it is not tied to a local file or directory.
- Never attach game assets, decompiled output, captures, saves or screenshots of the retail game.

## Labels

Wayfinder labels are used for the map and its decision tickets:

- `wayfinder:map`, `wayfinder:research`, `wayfinder:prototype`, `wayfinder:grilling`, `wayfinder:task`

Implementation issues use exactly one type and at least one scope:

- `type:bug`, `type:enhancement`, `type:parity`
- `scope:documentation`, `scope:build`, `scope:formats`, `scope:engine`, `scope:render`, `scope:physics`, `scope:game`, `scope:audio`, `scope:script`, `scope:ui`, `scope:input`, `scope:assets`, `scope:cli`, `scope:tools`, `scope:legal`

Do not invent labels.

## Branches

Types: `build`, `chore`, `ci`, `docs`, `feat`, `fix`, `perf`, `refactor`, `research`, `style`, `test`.

The slug is lowercase words separated by hyphens.

## Commits

`type(scope): description`, 72 characters max. Body required; say why, not what.

Scopes: `formats`, `engine`, `render`, `physics`, `game`, `audio`, `script`, `ui`, `input`, `assets`, `cli`, `tools`, `docs`, `ci`, `deps`, `xtask`, `repo`, `legal`.

Split a PR into small commits that are easy to review. One commit carries one coherent change; unrelated edits go in separate commits.

## Reference policy

The public Fallout: New Vegas decompilation is reference material. It tells us what the original does; it is not a source tree.

- Never copy decompiled code, comments, structure or decompiler-generated identifiers into this repository.
- A reading from the reference is a hypothesis until the retail oracle or public documentation confirms the behaviour.
- Name things by the game concept they represent, not by an address, offset or decompiler label.
- Do not commit the reference checkout, its output, game assets or capture files.
- Record behaviour findings in our own words, in the issue or a format page.

A mismatch with the original game is a parity issue. Establish the original behaviour first, then reproduce it. Do not invent fallbacks, neutral values or changed placement to hide a mismatch.

## Dependencies

Use the latest stable release and the features it provides.

- Read the release notes for every version between the locked and target versions, not only the newest one.
- Search our code for custom implementations that the new version now provides, and adopt the upstream feature when it does the same job.
- Move coupled crates together.
- Record a hold with the reason and the condition that unblocks it when a crate cannot move.
- A blind `cargo update` is not an upgrade.
- Dependencies must be GPLv3-compatible. `cargo-deny` enforces the allowlist.

## Code

- Rust, with Bevy at the host edge and a Bevy-free game core.
- No duplicated logic. Shared helpers live in a crate, not copied into callers.
- Comment non-obvious logic: format quirks, bit tricks, parity rules, and anything a senior developer would have to reverse-engineer. Do not restate the code. Put reasoning, tradeoffs, history and bug context in the issue, ADR or docs, not in a comment.
- Blank lines separate ideas and nested blocks.
- Put a blank line before a doc comment or outer attribute that starts a new item, field or section. `xtask check` enforces this.
- No original game assets. No copied code or identifiers.
- No assumed or invented values. A behaviour or constant needs a source; if none exists, leave the gap visible and open an issue.

## Naming

Name things by the game concept they represent. A struct should read the same in our code and in a design discussion.

- No decompiler-style identifiers: numeric suffixes, offset-derived names, or `Unk`/`FUN`/`sub_` patterns.
- No names copied from another reconstruction. If a name only makes sense next to a disassembly, rename it.
- Format vocabulary stays at the parser boundary. Inside and above it, use domain types.
- Prefer the term a player or designer would use, then the term the format uses.

## Rust

- Model closed sets as enums and handle them with `match`. Do not pass strings or raw integers through the codebase.
- Newtypes for IDs, units and indices that could be swapped silently.
- Name every structure. Every field has a name, including single-field newtypes. No tuple structs, tuple enum variants or anonymous tuples in public APIs or stored data. A local tuple is fine when a name adds nothing.
- No magic numbers inline. Name masks, limits and bit flags in a `const` with a doc comment, or wrap them in a newtype with named accessors.
- No `#[allow(clippy::...)]` or `#[expect(clippy::...)]`. If clippy complains, fix the code. `xtask check` rejects both.
- `Result` with typed errors at boundaries. No panics for bad input.
- Borrow instead of cloning. Take `&str` rather than `String` in APIs.
- `unsafe` is denied by default. An exception needs a measured reason, `#[allow(unsafe_code)]`, and a `// SAFETY:` comment that a reviewer can check. The full policy is decided in the unsafe-policy ticket.
- Public items get complete rustdoc. Crate roots explain the crate's job.

## One home per fact

Every rule, list and constant has one canonical home. Everything else links to it or derives from it.

- Do not copy a rule into several docs. Link the canonical section.
- Do not copy a list into code and config. Generate one from the other.
- Do not duplicate an enum or constant across crates. Define it once and re-export.
- If a check can enforce a rule, enforce it once in `xtask check` or CI instead of restating it in prose.

Two copies drift. One source cannot.

## Writing

Docs are written for someone who wants to do a thing.

- No filler sentences. If a sentence can go without losing information, delete it.
- Say it once. Do not restate the previous sentence.
- Prefer concrete nouns and verbs.
- One idea per sentence.
- No slogans or headline fragments.
- No filler openers: "It's worth noting", "In other words", "Note that".
- The README is for a new user. The docs index is for navigation. Do not turn either into a changelog.

## Hooks

Enable the tracked hooks once per clone:

```sh
git config core.hooksPath .githooks
```

The pre-push hook rejects pushes to `main` and branch names that do not match the pattern.

## Tests

Logic, 3D, behaviour and visuals need reproducible checks, not vibes.

- Unit tests cover pure logic and each parser rule.
- Property and fuzz tests cover formats and hostile input.
- Synthetic golden tests cover deterministic transformations.
- Retail-oracle tests compare our behaviour with captured original behaviour. Raw captures stay outside the repository.
- Visual-frame tests compare renders with explicit tolerances.

The retail oracle decides parity. A test written by a model is not evidence until it is anchored to a capture, a public format, or a reproducible observation.

Every phase ends with a user-testable checklist. Do not start the next phase until the user confirms the previous one.

## Warnings

A warning or error is either fixed or tracked. "Pre-existing" is not a reason to leave it.

- If a warning is real but out of scope for the current change, open an issue with the command, the output and the suspected cause, then link it.
- Do not suppress a warning to make a check pass.
