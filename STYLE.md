# Style

OpenFNV-specific style rules. Shared code, documentation and review style live in the pinned `docs/repo-kit` submodule: read [`docs/repo-kit/rules/README.md`](docs/repo-kit/rules/README.md) first. Run `tools/check.sh` and `cargo run -p xtask -- check` before sending a change. Contribution workflow and parity evidence live in [CONTRIBUTING.md](CONTRIBUTING.md).

## General

Follow shared general rules, including [working style](docs/repo-kit/rules/general/working-style.md), [review](docs/repo-kit/rules/general/review.md), [documentation](docs/repo-kit/rules/general/docs.md), [security](docs/repo-kit/rules/general/security.md), [dependencies](docs/repo-kit/rules/general/dependencies.md), [scalability](docs/repo-kit/rules/general/scalability.md) and [directory layout](docs/repo-kit/rules/general/layout.md).

- Reference and asset rules live in [CONTRIBUTING.md](CONTRIBUTING.md#reference-policy).
- Every numeric gameplay constant has a source: a public documented default, a reference initializer or formula confirmed against the retail game, or a recorded retail measurement. Mark a provisional value and track it. No round-number guesses.
- A behaviour with no source stays visible as a gap and an issue. It is never filled with a plausible guess.

## Scalability and robustness

Follow shared [scalability and robustness](docs/repo-kit/rules/general/scalability.md) rules. Behavioural parity constrains every optimisation.

Scalability changes may alter memory, concurrency and timing, but not observable retail-file behaviour: load order, FormID resolution, override precedence, archive search order, cell and window contents, reference lifetime, script timing, collision geometry, error handling or saved state. An optimisation that changes observable behaviour is a parity bug, not a performance fix.

OpenFNV-specific requirements:

- Plugin discovery, load order, FormID resolution and startup script screening stay eager and indexed. Payload, cell and asset loading may be lazy only when the observable result matches an eager load.
- Asset caches have one owner and a bound, preserve archive priority and normalized path matching, and pin assets still referenced by the active cell or window.
- Streaming work is keyed by cell and invalidation state, reuses unchanged cells, and cancels or supersedes stale builds instead of completing work no one can use.
- Parser hardening must not reject valid retail files or turn malformed input into silent content loss.
- Indexes used by gameplay or load logic preserve the original enumeration order.
- Keep valid retail-file regressions passing when changing workers, caches, indexes, parsers or streaming paths.

## No manual setting wiring

A setting is declared once. Its schema derive owns the config surfaces, help, generated reference, default value, in-game control metadata and generic runtime getters and setters. Never hand-copy a setting field into app startup, a runtime resource constructor, an in-game control enum, a path table or a metadata map. Removing a field must remove those references automatically.

Hand-written consumer code may implement the field's semantic effect by reading the field from the settings type. If a setting needs new shared behavior, extend the derive or schema metadata instead of adding another per-field match or constructor argument.

## Command definitions

Follow the shared [one edit point](docs/repo-kit/rules/general/working-style.md#one-edit-point) rule. In OpenFNV, the canonical declaration is `#[derive(ObscriptCommand)]` in `openfnv-obscript` for script commands, console commands and parser keywords. The host console supplies `ConsoleHost` operations for console definitions; it never declares a command separately. A command is defined once through that declaration; its metadata, name, alias, description, documentation link, status, blocker, owner requirement, argument schema or fallback parameters, parsing, dispatch and registration come from that declaration. Do not add a second definition path or metadata source for a command - no standalone handler registration, bespoke parser, hand-written argument list, external metadata fallback or one-off name or dispatch special case, including for commands such as `coc`. If the shared definition cannot express a command's needs, extend the shared definition mechanism and migrate commands to it instead of adding an alternative path. Non-runnable declarations use `unimplemented` with `blocked = <subsystem>`, `unused` or `parser` scope; fallback `parameters = [(type_id, optional, "Label"), ...]` carries parameter descriptors for declarations without typed fields, and implemented declarations derive their schema from `#[arg(...)]` fields.

Review: every command has one canonical definition, and no command supplies a parallel metadata, argument, parser, dispatch, registration or fallback table path.

## Rust project rules

Follow shared [Rust style](docs/repo-kit/rules/rust/style.md), [Rustdoc](docs/repo-kit/rules/rust/rustdoc.md), [module layout](docs/repo-kit/rules/rust/layout.md), [function ownership](docs/repo-kit/rules/rust/function-ownership.md) and [workspace policy](docs/repo-kit/rules/rust/workspace.md).

- `cargo run --package xtask -- check` runs the shared workspace checks configured in [`xtask.toml`](xtask.toml), including package naming/layout, dependency direction, restricted Bevy/wgpu ownership, non-empty crates, the manifest baseline and the re-export-only facade. Keep those policy values in `xtask.toml` rather than adding local scanners.
- `cargo run --package xtask -- check` runs the shared directory layout check with repo-kit defaults over the workspace roots. Split over-budget directories or numbered sibling chunks by semantic subsystem or test domain; over-budget directories warn, while numbered sibling chunks fail.

For the shared type and unit checks, OpenFNV adds:

- Geometry and color roles: use `Position` only for positions. A velocity uses `Velocity`, a displacement uses `Offset`, a direction uses `Direction`, and box sizes use `Extents`. Reuse the shared color types `Rgb`, `Rgba` and `ByteRgba` instead of redeclaring red, green, blue and alpha layouts under another name such as `WeatherColor`. Do not add contextual copies such as `NodePosition` or `ModelVelocity`.
- Unit wrappers: public functions take unit wrapper types instead of bare scalars for values with units. Durations use `Seconds`, game clock values use `GameTime` (fractional hours with clock conversions and display), lengths and radii use `GameUnits`, speeds use `GameUnitsPerSecond`, and angles use `Radians` or `Degrees`.
- `cargo run --package xtask -- check` enforces these role, color and unit rules together with the shared checks and the generated configuration reference.

### Naming

Name things by the game concept they represent. A struct should read the same in our code and in a design discussion.

- No decompiler-style identifiers: numeric suffixes, offset-derived names, or `Unk`/`FUN`/`sub_` patterns.
- No names copied from another reconstruction. If a name only makes sense next to a disassembly, rename it.
- Format vocabulary stays at the parser boundary. Inside and above it, use domain types.
- Prefer the term a player or designer would use, then the term the format uses.

## Service construction and constants

Follow shared [encapsulation](docs/repo-kit/rules/general/encapsulation.md) rules.

- OpenFNV uses `bon` for bounded services, workers and queues. Builders require their injected handles or worker closure at compile time and accept an optional owned policy; `JobService`, `KeyedService`, `SceneService`, `CollisionService`, `TerrainLodService` and `SaveCatalog` follow this pattern.
- Defaults live in owning policy types such as `JobPolicy::default()` and `SaveCatalogPolicy::default()`. Callers override only deliberate fields through the policy builder and never pass default queue sizes or retry counts to a raw constructor.
- Do not expose free public constants. Implementation defaults, cache bounds, layout facts, internal paths and format values stay private or behind owner methods, policies and metrics. Type-owned associated constants are limited to immutable identities such as `ZERO`, `IDENTITY`, `ALL`, generated config metadata and ESM wire signatures.
- `cargo run --package xtask -- check` rejects public raw constructors on bounded services, every free public constant, and associated constants that are not immutable type-owned identities.

## Host and UI

Data-driven UI state lives in `openfnv-ui`; the Bevy host only adapts input, layout and rendering. Menu page and pagination models, save and load lists, settings page and control models, console input, history, scrollback and completion models, and debug panel models live in `openfnv-ui`. Per-frame UI systems compare revisions and cache formatted labels and readouts, including debug overlays. See the [host design](docs/design/host.md#ui-state-and-rendering).

## Generated references

Follow shared [generated reference](docs/repo-kit/rules/general/docs.md#generated-references) rules.

- The settings schema lives in `crates/openfnv-settings`; the generated [configuration reference](docs/configuration.md) lists the current sections.
- After changing a setting, run `cargo run -p xtask -- config-doc`. The normal gate checks that `docs/configuration.md` matches the schema; a stale file fails `xtask check`.

## Settings and platform

Settings and writable files follow [ADR 0016](docs/adr/0016-own-settings-and-ini-provenance.md), [ADR 0015](docs/adr/0015-engine-settings-generation.md) and the [settings guide](docs/settings.md).

- OpenFNV owns every setting in its generated schema, including options whose originals live in retail INI files. It never reads or writes retail INI files at runtime.
- Record an original game setting name with `#[config(legacy_field = "...")]` for documentation. The attribute does not affect parsing or precedence.
- OpenFNV's settings live in `crates/openfnv-settings` and use `repo-tools`. The default surface is TOML plus `--set`; `cli` and `env` are explicit opt-ins. Do not read settings with `std::env::var` or add a second loader.
- Resolve OpenFNV's own config, data and cache directories with `etcetera`. The settings file lives under the platform config directory; logs, saves and traces live under the data directory.
- User-data writes are atomic. Do not write retail INI files.

## Diagnostics

- Use structured `tracing` spans with subsystem targets.
- Log state transitions at `info`, load and cell batch detail at `debug`, and per-frame or hot subsystem detail at `trace`. See [diagnostics](docs/design/diagnostics.md).
- Write the console log and a non-blocking daily file log under the data directory.
- Install a panic hook that logs before the default handler runs.
- The game exposes an in-game console and a debug overlay.
- A log or trace intended for sharing contains no retail path, user name or asset contents.
- Crash reports and minidumps stay local. There is no telemetry.

## Tests

Follow shared [testing](docs/repo-kit/rules/general/testing.md) rules. OpenFNV test tiers and evidence:

- Unit tests cover pure logic and each parser rule.
- Property and fuzz tests cover formats and hostile input.
- Synthetic golden tests cover deterministic transformations.
- Retail-oracle tests compare our behaviour with captured original behaviour. Raw captures stay outside the repository.
- Visual comparison is diagnostic. Use it when the maintainer reports a visual mismatch; it is not a required acceptance gate.
- Headless Bevy tests cover the app shell. Windows smoke tests cover the platform edge.
- Mutation tests cover parser invariants where practical.
- The debug viewer is a development tool, not a shipping feature.
- Every covered function names a test in its ledger row; ledgers and confirmation rules live in [CONTRIBUTING.md](CONTRIBUTING.md#tests).
- The default local and CI check runs the workspace tests including `openfnv-app`; excluding a target requires a documented reason in `tools/check.sh`, the tests workflow and [CI](docs/ci.md).
- Workspace Rustdoc generation is separate release work tracked in [#391](https://github.com/harzowl/openfnv/issues/391) and is not part of the default hooks, pull request checks or `tools/check.sh`. `cargo test --workspace --doc` compiles doc examples through rustdoc; keep that expectation explicit in the check documentation.
- Design docs and code comments that state counts, required files, defaults or limits change with the fact they describe; link the owning source instead of restating a changing value.

## Tools

Follow shared [Python tool](docs/repo-kit/rules/python/tools.md) rules. OpenFNV development tools live in `tools/`; parity harnesses, dataset scans, evidence writers, fingerprints and comparisons go under `tools/`, not into a Rust crate or the game binary. Use `tools/trace_report.py` for Trace Event Format reports. See [tools/README.md](tools/README.md).
