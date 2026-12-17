# Style

Rules for code, tests and documentation in OpenFNV. Run `tools/check.sh` and
`cargo run -p xtask -- check` before sending a change. Contribution workflow and
parity evidence live in [CONTRIBUTING.md](CONTRIBUTING.md).

## General

- No duplicated logic. Shared helpers live in a crate, not copied into callers.
- Do not make local copies of a subsystem. Build the crate API and share it.
- Temporary and debug code is tracked in an issue with a removal condition and
  marked with `TODO(#issue):` at the site.
- Comment non-obvious logic: format quirks, bit tricks, parity rules, and
  anything a senior developer would have to reverse-engineer. Do not restate the
  code. Put reasoning, tradeoffs, history and bug context in the issue, ADR or
  docs, not in a comment.
- Blank lines separate ideas and nested blocks.
- Put a blank line before a doc comment or outer attribute that starts a new
  item, field or section. `xtask check` enforces this.
- Reference and asset rules live in
  [CONTRIBUTING.md](CONTRIBUTING.md#reference-policy).
- Every numeric gameplay constant has a source: a public documented default, a
  reference initializer or formula confirmed against the retail game, or a
  recorded retail measurement. Mark a provisional value and track it. No
  round-number guesses.
- A behaviour with no source stays visible as a gap and an issue. It is never
  filled with a plausible guess.

## Reviewing changes

Review the complete diff and every affected file before calling a change done.
Passing checks is necessary but not sufficient.

### Code

Apply the code rules in this file and check the result as a whole, not only the
edited lines.

- Check that every change has a clear place in the existing ownership, modules
  and APIs. If it makes a function, file or interface messier, simplify or move
  it instead of adding another layer.
- Remove accidental duplicates, dead or placeholder code, commented-out code,
  stray debug output, unused items and leftover test scaffolding introduced or
  exposed by the change.
- Reject redundant wrappers, one-caller abstractions, impossible-state guards
  and validation already enforced by types or derives.
- Avoid unnecessary allocations, temporary collections, formatting and repeated
  lookups in hot paths.
- Check that errors are propagated or handled intentionally and that fallbacks
  are not presented as verified facts.
- Verify APIs, commands, settings, fields and format details against the code
  and reference instead of trusting plausible names.
- Keep tests meaningful: cover the failure case the change claims to handle,
  avoid tautologies and leave no temporary files behind.
- Remove unrelated edits, drive-by renames, formatting churn and generated
  changes outside the change's purpose.
- Fix every finding, or state the concrete reason beside the code when a
  pattern is intentional.

### Documentation

Review under the [Documentation](#documentation) and
[One home per fact](#one-home-per-fact) rules, reading each affected page as a
whole as a new user would.

- Make sure the page reads clearly in order and that every heading, paragraph
  and example earns its place for the end user.
- Check that the change does not add another copy of a rule, list or example;
  link to its canonical home instead.
- Fit new text into its existing section, replace superseded text and remove
  contradictions or change narration.
- Verify names, links, examples and claims against the resulting code and
  checks; do not document enforcement or behaviour that does not exist.

## Scalability and robustness

Behavioural parity constrains every optimisation. Scalability changes may alter
memory, concurrency and timing, but not observable retail-file behaviour: load
order, FormID resolution, override precedence, archive search order, cell and
window contents, reference lifetime, script timing, collision geometry, error
handling or saved state. An optimisation that changes observable behaviour is a
parity bug, not a performance fix.

- Hot queries use an owned index. Arena scans belong to load or build paths and
  state why they are bounded.
- Plugin discovery, load order, FormID resolution and startup script screening
  stay eager and indexed. Payload, cell and asset loading may be lazy only when
  the observable result matches an eager load.
- Asset caches have one owner and a bound, preserve archive priority and
  normalized path matching, and pin assets still referenced by the active cell
  or window.
- Streaming work is keyed by cell and invalidation state, reuses unchanged
  cells, and cancels or supersedes stale builds instead of completing work no
  one can use.
- Background services and queues have one owner, named worker threads, bounded
  channels, generation or cancellation checks and typed failure reporting. Do
  not add raw thread spawns, unbounded channels or direct production `fs::write`
  calls; `xtask check` rejects them.
- Untrusted counts and allocations are checked against remaining input or a
  documented format limit before allocation. Parser hardening must not reject
  valid retail files or turn malformed input into silent content loss.
- User-data writes flush and fsync the temporary file, rename atomically, fsync
  the parent directory and rotate a backup where the format defines one.
- Per-frame UI and render updates compare revisions and reuse assets and
  entities. Do not rebuild a whole list or asset set when its source data did
  not change.
- Indexes used by gameplay or load logic preserve the original enumeration
  order.
- New indexes, caches, workers, streaming paths, parsers and persistence paths
  need stress, cancellation, malformed-input or durability tests proportionate
  to the risk, plus a trace span or budget when they affect frame or startup
  time. Numeric limits live in the owning design doc or named code constant, not
  here.

## One home per fact

Every rule, list and constant has one canonical home. Everything else links to
it or derives from it.

- Do not copy a rule into several docs. Link the canonical section.
- Do not copy a list into code and config. Generate one from the other.
- Do not duplicate an enum or constant across crates. Define it once and
  re-export.
- If a check can enforce a rule, enforce it once in `xtask check` or CI instead
  of restating it in prose.

Two copies drift. One source cannot.

### No shadow tables

A shadow table is a second copy of a fact that already has an owner: a parallel
enum or constant, a lookup or `match` over keys another table defines, or a
local list of names, labels, bounds, defaults or conversions. The owner can be
a type, parser, schema, generated metadata or canonical table anywhere in the
workspace. Derive, link or call the owner instead; never restate its entries in
a consumer.

This applies across the workspace, not only settings and UI. Settings value
labels live on the enum variant with `#[value(label = "...")]`, and conversions
live on the type or generated traits (`Display`, `FromStr`); other domains keep
their facts on their owning type, parser or table in the same way.

`xtask check` rejects duplicated string-keyed mapping tables and literal
branches over generated enum spellings.

### No manual setting wiring

A setting is declared once. Its schema derive owns the config surfaces, help,
generated reference, default value, in-game control metadata and generic runtime
getters and setters. Never hand-copy a setting field into app startup, a runtime
resource constructor, an in-game control enum, a path table or a metadata map.
Removing a field must remove those references automatically.

Hand-written consumer code may implement the field's semantic effect by reading
the field from the settings type. If a setting needs new shared behavior, extend
the derive or schema metadata instead of adding another per-field match or
constructor argument.

## Rust

- Model closed sets as enums and handle them with `match`. Do not pass strings
  or raw integers through the codebase.
- Newtypes for IDs, units and indices that could be swapped silently.
- Name every structure. Every field has a name, including single-field newtypes
  (`pub struct FormId { raw: u32 }`). No tuple structs, tuple enum variants or
  anonymous tuples in public APIs or stored data. A local tuple is fine when a
  name adds nothing.
- Public library fields never use fixed-size arrays for components. Use a
  named-field type such as `Position { x, y, z }` or `Rgba { red, green, blue,
alpha }`; callers resolve components by name, never by an index such as
  `[0]`. `xtask check` rejects array-typed public struct and enum fields.
- Do not introduce generic component types named `Vector2`, `Vector3`,
  `Vector4`, `Matrix3` or `Matrix4` in the library API. Name the value for its
  role, such as `Position`, `TextureCoordinate`, `RotationMatrix` or
  `TransformMatrix`. `xtask check` rejects those generic type names.
- Use role-named value types instead of reusing `Position` for other
  `[f32; 3]` meanings. A velocity uses `Velocity`, a displacement uses
  `Offset`, a direction uses `Direction`, and box sizes use `Extents`.
  `xtask check` rejects `Position` fields and parameters named for other
  roles.
- Do not add contextual copies of a shared role type such as `NodePosition`
  or `ModelVelocity`. Reuse `Position` or the appropriate shared role type.
  `xtask check` rejects context-prefixed or suffixed copies of core geometry
  role names.
- Reuse the shared color types `Rgb`, `Rgba` and `ByteRgba` instead of
  redeclaring red, green, blue and alpha layouts under another name such as
  `WeatherColor`. `xtask check` rejects duplicate color layouts.
- Do not use numbered generic names for fields or enum data, such as `row0`,
  `layer_1` or `parameter_2`. Use an ordinal word such as `first_row` or a
  role name. `xtask check` rejects digits in field names.
- Public functions take unit wrapper types instead of bare scalars for values
  with units. Durations use `Seconds`, game clock values use `GameTime` (fractional hours with clock conversions and display), lengths and
  radii use `GameUnits`, speeds use `GameUnitsPerSecond`, and angles use
  `Radians` or `Degrees`. `xtask check` rejects bare scalar parameters whose
  names identify a unit.
- Do not write separate constants for values that form a closed set, such as
  extension indices or opcodes. Use an enum with `index` and `from_index`
  conversions. Keep plain constants for independent limits, masks and bit
  flags. `xtask check` rejects variant-like constant groups.
- No magic numbers inline. Name masks, limits and bit flags in a `const` with a
  doc comment, or wrap them in a newtype with named accessors. Constants inline,
  so there is no runtime cost.
- No `#[allow(clippy::...)]` or `#[expect(clippy::...)]`. If clippy complains,
  fix the code. `xtask check` rejects both.
- `Result` with typed errors at boundaries. No panics for bad input.
- Borrow instead of cloning. Take `&str` rather than `String` in APIs.
- `unsafe` only when it buys a measured speed or memory win that safe code
  cannot. Put `#[allow(unsafe_code)]` and a `// SAFETY:` comment on the item.
  Crate roots use `#![deny(unsafe_code)]`. The full policy is decided in the
  unsafe-policy ticket.

### Function ownership

Choose the owner before writing a function. Do not add a namespace struct just to group helpers.

- Put a method on a type when it constructs that type, reads or mutates its state, enforces an invariant, or needs private access.
- Put a private free function in the owning module when it is a pure transform, one-purpose helper, parser or codec step, or operates on foreign types without needing private access.
- Put shared behavior in the owning crate's public API instead of copying it into a caller.
- Keep Bevy systems and subsystem entry points as module-level functions that take resources, queries and commands; do not wrap them in a resource struct just to look object-oriented.
- Trait implementations own shared contracts. Inherent implementations own constructors and behavior specific to the type.
- If a new free function takes one owning value first and mainly reads or mutates that value, make it a method unless it is a system, trait adapter, codec helper or pure utility.
- Helpers that touch a type's internals stay beside that type's module or in the owning subsystem.
- Consolidate duplicate lookup paths for the same type behind one owner or shared helper.

## Naming

Name things by the game concept they represent. A struct should read the same
in our code and in a design discussion.

- No decompiler-style identifiers: numeric suffixes, offset-derived names, or
  `Unk`/`FUN`/`sub_` patterns.
- No names copied from another reconstruction. If a name only makes sense next
  to a disassembly, rename it.
- Format vocabulary stays at the parser boundary. Inside and above it, use
  domain types.
- Prefer the term a player or designer would use, then the term the format uses.

## Documentation

Docs are written for someone who wants to do a thing.

- No filler sentences. If a sentence can go without losing information, delete
  it.
- Say it once. Do not restate the previous sentence.
- Prefer concrete nouns and verbs. "The flake pins Rust 1.100" beats "The flake
  is a nice way to get Rust".
- One idea per sentence.
- No slogans or headline fragments. Write the rule as a sentence with a subject
  and a verb, not a list of nouns.
- No filler openers: "It's worth noting", "In other words", "Note that".
- Write like a person. No AI tells, padded intros or summaries that repeat the
  section.
- Do not quote the user's words or reproduce their private examples in public
  writing.
- The README is for a new user. The docs index is for navigation. Do not turn
  either into a changelog.
- Lead with general instructions that work on every supported system. Treat Nix
  and NixOS as one supported environment among the others: show ordinary
  commands first and add `nix` commands as an alternative. Do not make
  `nix run` or `nix develop` the only instruction, prerequisite or answer.

### Rustdoc

Rustdoc starts with a short summary sentence. When the item needs more
context, put a blank `///` line after the summary, then write the longer
description. The description must add what the name and signature do not: why
the item exists, when it is called, invariants, or an example. Do not restate
the field name or return type. If a field or function only needs a restatement,
rename it or remove it.

Bad:

```rust
/// Static chance weight.
pub chance: u32,
```

Good:

```rust
/// Fallback selection weight.
///
/// Used when `global` is absent. A zero weight skips this entry; a referenced
/// global replaces this value before the roll.
pub chance: u32,
```

For each new or changed doc comment, record at least one of:

- the source or format encoding, such as the subrecord or block it comes from;
- units, range, default, or mask;
- the behaviour for zero, absent, or invalid values;
- who consumes the value and how it changes behaviour;
- an invariant callers must preserve.

Reject label-only docs such as `Static chance weight`, `Parsed flags`,
`Raw bytes`, `Current state`, and `Stored path`.

- Every module and every item rustdoc can show has a description, including
  private items. The description must add context; a restatement is not a
  description. `xtask check` enforces presence and rejects restatement-only
  docs; `missing_docs` is denied for the public API. Rustdoc generation with
  warnings denied belongs to future release CI/CD, not the default hooks,
  pull request checks or `tools/check.sh`.
- Use `no_run` for Rust examples that must compile but must not execute, `text`
  for shell or generated output, and `compile_fail` for rejected usage. Do not
  use `ignore` for Rust examples that can compile.
- Keep examples focused on one point. A long setup belongs in tests, not in a
  doc example.

### Generated references

Documentation must stay true without being remembered. Prefer a reference to a
single source over a copy of its current state.

Bad: "The current schema has two sections: paths and diagnostics."

Good: "The schema lives in `crates/openfnv-settings`; the generated
configuration reference lists the current sections."

- Do not restate generated schema facts in prose. A section list, field list,
  flag list, default or accepted value belongs in the schema and the generated
  [configuration reference](docs/configuration.md). Link to it instead.
- After changing a setting, run `cargo run -p xtask -- config-doc`. The normal
  gate checks that `docs/configuration.md` matches the schema; a stale file
  fails `xtask check`.
- Do not add a second hand-written inventory of settings, flags or defaults. If
  a page needs one, generate it or link to the generated reference.

## Settings and platform

Settings and writable files follow [ADR 0016](docs/adr/0016-own-settings-and-ini-provenance.md),
[ADR 0015](docs/adr/0015-engine-settings-generation.md) and the
[settings guide](docs/settings.md).

- OpenFNV owns every setting in its generated schema, including options whose
  originals live in retail INI files. It never reads or writes retail INI files
  at runtime.
- Record an original game setting name with `#[config(ini_field = "...")]` for
  documentation. The attribute does not affect parsing or precedence.
- OpenFNV's settings live in `crates/openfnv-settings` and use
  `openfnv-config`. The default surface is TOML plus `--set`; `cli` and `env` are
  explicit opt-ins. Do not read settings with `std::env::var` or add a second
  loader.
- Resolve OpenFNV's own config, data and cache directories with `etcetera`.
  The settings file lives under the platform config directory; logs, saves and
  traces live under the data directory.
- User-data writes are atomic. Do not write retail INI files.

## Diagnostics

- Use structured `tracing` spans with subsystem targets.
- Log state transitions at `info`, load and cell batch detail at `debug`, and
  per-frame or hot subsystem detail at `trace`. See
  [diagnostics](docs/design/diagnostics.md).
- Write the console log and a non-blocking daily file log under the data
  directory.
- Install a panic hook that logs before the default handler runs.
- The game exposes an in-game console and a debug overlay.
- A log or trace intended for sharing contains no retail path, user name or
  asset contents.
- Crash reports and minidumps stay local. There is no telemetry.

## Tests

Test design follows the observable output. Contribution evidence and ledger
rules are in [CONTRIBUTING.md](CONTRIBUTING.md#tests).

- Unit tests cover pure logic and each parser rule.
- Property and fuzz tests cover formats and hostile input.
- Synthetic golden tests cover deterministic transformations.
- Retail-oracle tests compare our behaviour with captured original behaviour.
  Raw captures stay outside the repository.
- Visual comparison is diagnostic. Use it when the maintainer reports a visual
  mismatch; it is not a required acceptance gate.
- Headless Bevy tests cover the app shell. Windows smoke tests cover the
  platform edge.
- Mutation tests cover parser invariants where practical.
- The debug viewer is a development tool, not a shipping feature.

## Tools

Data-related tools live in `tools/` and are written in Python with the standard
library. They are development tools, not part of the game binary.

- Parity harnesses, dataset scans, evidence writers, fingerprints and
  comparisons go under `tools/`, not into a Rust crate.
- The game binary keeps only runtime behaviour.
- Tools must be read-only with respect to the game installation, must not print
  or commit host paths, and must have runnable tests.
- Add a Python dependency only when the standard library cannot do the job, and
  make the licence GPLv3-compatible.
