# 0015 Generate engine settings from one schema

- **Status:** Accepted
- **Date:** 2026-12-14

## Context

OpenFNV's own engine settings were read ad hoc from environment variables.
There was no single schema, no generated help, no config file and no generic
override. Adding one setting meant editing several places, and a missing value
failed with a panic that did not say which setting was missing.

Game settings are separate: [ADR 0008](0008-parity-ini-configuration.md) keeps the
retail INI files authoritative during parity. This decision covers paths and
diagnostics for the engine, not Fallout gameplay options.

## Decision

- One Rust type per settings section, with the root annotated once:
  `#[config(prefix = "OPENFNV", file = "openfnv.toml")]`.
- A field name is the only name. It generates the kebab-case long option, the
  `OPENFNV_` upper-snake environment variable, the TOML key, the `--set` path and
  the help text.
- Short options are opt-in. A bare `#[config(short)]` derives the first letter;
  a collision fails the build.
- Every field and value-enum variant needs a real doc description. Missing,
  name-only or duplicate descriptions fail the build.
- Precedence is dedicated command-line option, then `--set`, then environment,
  then TOML, then the compiled default.
- `--config` and `--set` are generated, not schema fields.
- The config file defaults to `<data-dir>/openfnv.toml`. The data directory comes
  from `--data-dir`, `OPENFNV_DATA_DIR`, `--set` or the platform data directory;
  the file cannot move itself. A missing default file is ignored; a missing
  explicitly named file is an error.
- Unknown TOML keys and unknown `--set` paths are errors.
- Help is generated from the same descriptions and possible values. It uses
  colour on a terminal and plain text when piped or in snapshots.

This supersedes the config-directory detail of ADR 0002 for the game executable:
engine settings live in the data directory beside logs and traces. The INI rules
in ADR 0008 are unchanged.

## Alternatives

- **`figment`/`confique`/`conf` with hand-written clap arguments.** It repeats
  every field in a second struct, and `conf` cannot forward clap `ValueEnum`
  possible values into help.
- **Environment variables only.** It keeps startup simple, but there is no
  discoverable reference, no file for repeatable runs and no typed validation.
- **A second TOML game-settings schema.** It would change the inputs the retail
  oracle sees; ADR 0008 rejects it during parity.

## Consequences

A new setting is one documented field. The derive, the config crate and the help
snapshot move together. The loader must parse arguments before it can locate the
file, so generated options are optional at parse time and required values are
validated after merging. A bad schema is a compile error, not a startup panic.
