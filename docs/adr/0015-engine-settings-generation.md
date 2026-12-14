# 0015 Generate engine settings from one schema

- **Status:** Accepted
- **Date:** 2026-12-14

## Context

OpenFNV's own engine settings were read ad hoc from environment variables.
There was no single schema, no generated help, no config file and no generic
override. Adding one setting meant editing several places, and a missing value
failed with a panic that did not say which setting was missing.

Engine and gameplay options share one generated schema; original retail INI
keys are provenance metadata under [ADR 0016](0016-own-settings-and-ini-provenance.md).

## Decision

- One Rust type per settings section, with the root annotated once:
  `#[config(prefix = "OPENFNV", file = "openfnv.toml", title = "OpenFNV")]`.
- A field name is the only name. The default surface is the TOML key and the
  `--set` path. `#[config(cli)]` adds a kebab-case long option;
  `#[config(env)]` adds the `OPENFNV_` upper-snake environment alias.
  `#[config(no_config)]` removes the file and `--set`, and then requires `cli` or
  `env`.
- Short options require `cli`. A bare `#[config(short)]` derives the first letter;
  a collision fails the build.
- Every field and value-enum variant needs a real doc description. Missing,
  name-only or duplicate descriptions fail the build.
- Precedence is dedicated command-line option, then `--set`, then environment,
  then TOML, then the compiled default.
- A dedicated option and `--set` for the same field are rejected together instead
  of silently picking one.
- `--config` and `--set` are generated, not schema fields.
- The config file defaults to the platform config directory, resolved with
  `etcetera` (`<config-dir>/openfnv/openfnv.toml`). The data directory is
  independent and only holds logs, saves and traces. The file cannot move itself.
  A missing default file is ignored; a missing explicitly named file is an error.
- Unknown TOML keys and unknown `--set` paths are errors.
- Help is generated from the same descriptions and possible values. It uses
  colour on a terminal and plain text when piped or in snapshots.
- The end-user reference `docs/configuration.md` is generated from the same
  schema and checked by `xtask check`. Hand-written pages link to it instead of
  copying the current sections, fields, flags, defaults or values. A stale
  generated reference fails the build gate.

This keeps the config-directory rule from ADR 0002: the config file lives under
the platform config directory, while logs, saves and traces stay in the platform
data directory. ADR 0016 keeps the retail INI files out of runtime loading.

## Alternatives

- **`figment`/`confique`/`conf` with hand-written clap arguments.** It repeats
  every field in a second struct, and `conf` cannot forward clap `ValueEnum`
  possible values into help.
- **Environment variables only.** It keeps startup simple, but there is no
  discoverable reference, no file for repeatable runs and no typed validation.
- **A separate game-settings layer.** One schema already covers engine and
  gameplay options; a second layer creates another precedence and reference.

## Consequences

A new setting is one documented field. The derive, the config crate, the help
snapshot and the generated reference move together. The loader must parse
arguments before it can locate the file, so generated options are optional at
parse time and required values are validated after merging. A bad schema is a
compile error, not a startup panic.
