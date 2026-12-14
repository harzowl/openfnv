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
- Name things by the game concept they represent, not by an address, offset or decompiler label.
- Do not commit the reference checkout, its output, game assets or capture files.
- Record behaviour findings in our own words, in the issue or a format page.

A mismatch with the original game is a parity issue. Establish the original behaviour first, then reproduce it. Do not invent fallbacks, neutral values or changed placement to hide a mismatch.

## Dependencies

Use the latest stable release and the features it provides.

- Before writing plumbing, check whether a maintained crate already does it. Platform directories, path handling and diagnostics come from crates such as `etcetera` and `tracing`. Engine settings use `openfnv-config`; do not hand-roll a second loader.
- Read the release notes for every version between the locked and target versions, not only the newest one.
- Search our code for custom implementations that the new version now provides, and adopt the upstream feature when it does the same job.
- Do not wrap a crate in a thin abstraction unless the wrapper buys testability or isolates a boundary we may replace.
- Move coupled crates together.
- Record a hold with the reason and the condition that unblocks it when a crate cannot move.
- A blind `cargo update` is not an upgrade.
- Dependencies must be GPLv3-compatible. `cargo-deny` enforces the allowlist.

The decision is recorded in [ADR 0005](docs/adr/0005-reuse-maintained-crates.md).

## Writing

Documentation must stay true without being remembered. Prefer a reference to a single source over a copy of its current state.

Bad: "The current schema has two sections: paths and diagnostics."

Good: "The schema lives in `crates/openfnv-settings`; the generated configuration reference lists the current sections."

- Do not restate generated schema facts in prose. A section list, field list, flag list, default or accepted value belongs in the schema and the generated [configuration reference](docs/configuration.md). Link to it instead.
- Rustdoc must add what the name and signature do not: why the item exists, when it is called, invariants, or an example. Do not restate the field name or return type. If a field or function only needs a restatement, rename it or remove it.
- Use `no_run` for Rust examples that must compile but must not execute, `text` for shell or generated output, and `compile_fail` for rejected usage. Do not use `ignore` for code that can compile.
- After changing a setting, run `cargo run -p xtask -- config-doc`. The normal gate checks that `docs/configuration.md` matches the schema; a stale file fails `xtask check`.
- Do not add a second hand-written inventory of settings, flags or defaults. If a page needs one, generate it or link to the generated reference.

## Settings and platform

Settings and writable files follow [ADR 0008](docs/adr/0008-parity-ini-configuration.md) and the [settings guide](docs/settings.md).

- During parity, the game reads and writes the original Fallout INI files as its configuration. Reproduce the retail file set, precedence, defaults and write behaviour.
- Do not add a parallel TOML game-settings schema during parity. A TOML game-settings layer is post-parity and needs a new decision; engine settings are separate.
- Resolve OpenFNV's own config, data and cache directories with `etcetera`.
- User-data writes are atomic. INI writes preserve layout, ordering, comments and unknown keys.

## Tools

Data-related tools live in `tools/` and are written in Python with the standard library. They are development tools, not part of the game binary.

- Parity harnesses, dataset scans, evidence writers, fingerprints and comparisons go under `tools/`, not into a Rust crate.
- The game binary keeps only runtime behaviour.
- Tools must be read-only with respect to the game installation, must not print or commit host paths, and must have runnable tests.
- Add a Python dependency only when the standard library cannot do the job, and make the licence GPLv3-compatible.

## Code

- Rust, with Bevy at the host edge and a Bevy-free game core.
- No duplicated logic. Shared helpers live in a crate, not copied into callers.
- Do not make local copies of a subsystem. Build the crate API and share it.
- Temporary and debug code is tracked in an issue with a removal condition and marked with `TODO(#issue):` at the site.
- Comment non-obvious logic: format quirks, bit tricks, parity rules, and anything a senior developer would have to reverse-engineer. Do not restate the code. Put reasoning, tradeoffs, history and bug context in the issue, ADR or docs, not in a comment.
- Blank lines separate ideas and nested blocks.
- Put a blank line before a doc comment or outer attribute that starts a new item, field or section. `xtask check` enforces this.
- No original game assets. No copied code or identifiers.
- Every numeric gameplay constant has a source: a public documented default, a reference initializer or formula confirmed against the retail game, or a recorded retail measurement. Mark a provisional value and track it. No round-number guesses.
- A behaviour with no source stays visible as a gap and an issue. It is never filled with a plausible guess.

## Naming

Name things by the game concept they represent. A struct should read the same in our code and in a design discussion.

- No decompiler-style identifiers: numeric suffixes, offset-derived names, or `Unk`/`FUN`/`sub_` patterns.
- No names copied from another reconstruction. If a name only makes sense next to a disassembly, rename it.
- Format vocabulary stays at the parser boundary. Inside and above it, use domain types.
- Prefer the term a player or designer would use, then the term the format uses.

## Rust

- Model closed sets as enums and handle them with `match`. Do not pass strings or raw integers through the codebase.
- Newtypes for IDs, units and indices that could be swapped silently.
- Name every structure. Every field has a name, including single-field newtypes (`pub struct FormId { raw: u32 }`). No tuple structs, tuple enum variants or anonymous tuples in public APIs or stored data. A local tuple is fine when a name adds nothing.
- No magic numbers inline. Name masks, limits and bit flags in a `const` with a doc comment, or wrap them in a newtype with named accessors. Constants inline, so there is no runtime cost.
- No `#[allow(clippy::...)]` or `#[expect(clippy::...)]`. If clippy complains, fix the code. `xtask check` rejects both.
- `Result` with typed errors at boundaries. No panics for bad input.
- Borrow instead of cloning. Take `&str` rather than `String` in APIs.
- `unsafe` only when it buys a measured speed or memory win that safe code cannot. Put `#[allow(unsafe_code)]` and a `// SAFETY:` comment on the item. Crate roots use `#![deny(unsafe_code)]`. The full policy is decided in the unsafe-policy ticket.
- Every module and every item rustdoc can show has a description, including private items. Crate roots explain the crate's job. `xtask check` enforces the item and module comments; `missing_docs` is denied for the public API; CI builds the docs with rustdoc warnings denied, so broken intra-doc links fail the check.

## Diagnostics

- Use structured `tracing` spans with subsystem targets.
- Log state transitions at `info`, load and cell batch detail at `debug`, and
  per-frame or hot subsystem detail at `trace`. See [diagnostics](docs/design/diagnostics.md).
- Write the console log and a non-blocking daily file log under the data directory.
- Install a panic hook that logs before the default handler runs.
- The game exposes an in-game console and a debug overlay.
- A log or trace intended for sharing contains no retail path, user name or asset contents.
- Crash reports and minidumps stay local. There is no telemetry.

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
- Prefer concrete nouns and verbs. "The flake pins Rust 1.100" beats "The flake is a nice way to get Rust".
- One idea per sentence.
- No slogans or headline fragments. Write the rule as a sentence with a subject and a verb, not a list of nouns.
- No filler openers: "It's worth noting", "In other words", "Note that".
- Write like a person. No AI tells, padded intros or summaries that repeat the section.
- Do not quote the user's words or reproduce their private examples in public writing.
- The README is for a new user. The docs index is for navigation. Do not turn either into a changelog.

## Hooks

Enable the tracked hooks once per clone:

```sh
git config core.hooksPath .githooks
```

The pre-commit hook runs `tools/format.sh`, which formats Rust, TOML, Nix, shell, Python, Markdown, YAML and JSON files, re-stages the commit, then checks the whole tree. It also checks the workspace documentation with rustdoc warnings denied and the `xtask` repository rules. The pre-push hook then runs `tools/check.sh`, which matches the three workflows: format, `xtask`, the parity ledger, the Python tests, clippy, docs, `cargo deny` and nextest. The `Format` workflow installs the same tools directly; it does not use Nix. Never bypass a hook — `--no-verify`, a skip variable, `[skip ci]`, a changed `core.hooksPath`, deleting a hook or editing it into a no-op. A commit or push is valid only if the hooks actually ran; fix the failure. See [CI](docs/ci.md) for the workflows and their filters.

A pull request authored by an owner, member or collaborator does not run CI by default, because the pre-push hook already ran the full local check. Add the `ci:run` label to request the hosted check; adding the label starts it, and later pushes keep running it while the label stays on. Outside pull requests always run the check. The hooks re-enter the flake when Nix is available and the dev shell is not already active, so the pinned toolchain is used. The pre-push hook also rejects pushes to `main` and branch names that do not match the pattern.

## Parity ledger

Every in-scope function has a row in [`parity/ledger.tsv`](parity/ledger.tsv). The ledger is generated from the pinned reference; `status`, `rust_path`, `test` and `note` survive a regeneration.

- Mark an implementation by setting `status`, `rust_path` and `test` in its row.
- Run `python3 tools/parity/ledger.py baseline` and `python3 tools/parity/ledger.py check` in the same change.
- The baseline is a ratchet. A change that lowers coverage fails CI.
- Never commit the local unit map, a reference source path or a symbol name.

The guide is [docs/parity/ledger.md](docs/parity/ledger.md).

## Tests

Logic, 3D, behaviour and visuals need reproducible checks, not subjective impressions.

- Every partial, implemented or verified function has a test named in its ledger row; a partial row also names the missing behaviour. A subsystem smoke test or a screenshot is not per-function coverage.
- Only the maintainer adds an entry to `parity/confirmations.toml`, after the end-user reports a result. `partial-verified` covers that function's confirmed subset; the other rows stay unchanged.
- A commit that changes a Rust file named by a covered row updates the row or carries a `Parity:` trailer explaining that the claim is unchanged.
- Choose the test tier by the observable output: unit, property or synthetic golden for logic and formats; retail oracle for game state and timing; visual frame for visual output. Visual comparison is one tier, not the default.
- Unit tests cover pure logic and each parser rule.
- Property and fuzz tests cover formats and hostile input.
- Synthetic golden tests cover deterministic transformations.
- Retail-oracle tests compare our behaviour with captured original behaviour. Raw captures stay outside the repository.
- Visual comparison is diagnostic. Use it when the maintainer reports a visual mismatch; it is not a required acceptance gate.
- Headless Bevy tests cover the app shell. Windows smoke tests cover the platform edge.
- Mutation tests cover parser invariants where practical.
- The debug viewer is a development tool, not a shipping feature.

The retail oracle decides parity. A test written by a model is not evidence until it is anchored to a capture, a public format, or a reproducible observation.

Every phase ends with a user-testable checklist. Do not start the next phase until the user confirms the previous one.

## Warnings

A warning or error is either fixed or tracked. "Pre-existing" is not a reason to leave it.

- If a warning is real but out of scope for the current change, open an issue with the command, the full output, the commit and the suspected cause, then link it.
- Do not suppress a warning to make a check pass.
