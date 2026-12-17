# 0005 Reuse maintained crates before writing plumbing

- **Status:** Accepted
- **Date:** 2026-12-13

## Context

OpenFNV needs platform directories, configuration layering, path handling, logging, diagnostics, a command line, serialization and many other pieces of plumbing. These are solved problems with maintained crates. A hand-rolled version is more code to test, more platform behaviour to get wrong, and more work for every later change.

The project also needs to use the latest features of its dependencies, not a pinned older API that forces a local workaround.

## Decision

- Before writing a utility, check whether a maintained crate already does it, then scan the workspace for an existing implementation.
- Prefer the established crate for the job. Current examples:
  - `etcetera` for platform config, data and cache directories
  - `figment` for layered configuration
  - `tracing` and `tracing-subscriber` for diagnostics
  - `clap` for the command line
  - `serde` and `toml` for typed settings
  - `bon` for compile-time-checked service builders
- Use the latest stable release and the features it provides. Read the changelog range between the locked and target versions, not only the newest release.
- Adopt an upstream feature when it replaces custom code and preserves behaviour.
- Record a hold with the reason and the condition that unblocks it when a crate cannot move.
- Name a new dependency and its licence compatibility in the pull request. Dependencies must be GPLv3-compatible; `cargo-deny` enforces the allowlist.
- Do not wrap a crate in a thin abstraction unless the wrapper buys testability or isolates a boundary we may replace. A wrapper that only renames functions is duplication.
- A blind `cargo update` is not an upgrade.

## Alternatives

- Write plumbing ourselves. It gives full control, at the cost of portability, tests and maintenance.
- Pin older crate versions and patch around them locally. It turns an upstream fix into our maintenance burden.
- Adopt a crate without reading its release notes. It hides behaviour changes and missed features.

## Consequences

There is less bespoke code, a smaller surface to test, and a clear dependency review. The project takes upgrades seriously: every move has a reason, a changelog read and a test result.
