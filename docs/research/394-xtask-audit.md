# Research 394: Audit OpenFNV xtask checks for extraction

Status: research note for wayfinder ticket #394. The shared destination and constraints are in map #392. This note records the module classification and the shared crate boundary used while building `harzowl/agent-rules`.

## Question

Which parts of OpenFNV's `xtask` are generic repository checks that should live in `harzowl/agent-rules`, and what interface should the shared Rust helper expose?

## Finding in one paragraph

Generic checks moved to `harzowl/agent-rules` as the Rust library and binary package `agent-rules-checks` under `helpers/rust/xtask-checks`. It scans configured source roots for file and function size, nesting, duplicate token runs, clippy suppressions, `unsafe` justification, rustdoc presence and restatement-only docs, comment/attribute and block spacing, variant-like constant groups, generic public API naming/field-shape rules, scalability patterns and shadow mapping tables/literal generated-spelling branches. OpenFNV keeps only `config_doc.rs` and its game-specific API rule module for geometry roles, shared color layouts and unit wrapper parameters. OpenFNV's `xtask` depends on the shared crate by path through the pinned `docs/agent-rules` submodule, so the submodule pointer pins the helper.

## Module classification

| Original module                                                                                                          | Classification             | Destination                                                                 |
| ------------------------------------------------------------------------------------------------------------------------ | -------------------------- | --------------------------------------------------------------------------- |
| `main.rs` walk, file/function limits, nesting, unsafe/clippy checks, duplicate token runs                                | generic                    | `agent-rules-checks` (`check.rs`, `tokens.rs`, `config.rs`)                 |
| `spacing.rs`                                                                                                             | generic                    | `agent-rules-checks/src/spacing.rs`                                         |
| `consts.rs` variant-like constant groups                                                                                 | generic                    | `agent-rules-checks/src/consts.rs`                                          |
| `docs.rs` and `docs/quality.rs` documentation presence/restatement checks                                                | generic                    | `agent-rules-checks/src/docs.rs`, `docs/quality.rs`                         |
| `scalability.rs` bounded channels, named worker threads, no production `fs::write`                                       | generic                    | `agent-rules-checks/src/scalability.rs`                                     |
| `shadows.rs` duplicate mapping tables and literal branches over generated spellings                                      | generic with configuration | `agent-rules-checks/src/shadows.rs`; generated spellings come from `Config` |
| `api.rs` generic names `Vector*`/`Matrix*`/`Vec*`, numbered fields, exposed fixed-size array fields, unnamed enum fields | generic                    | `agent-rules-checks/src/api.rs`                                             |
| `api.rs` geometry role copies, Position role mismatches, duplicate color layouts, unit wrapper parameters                | OpenFNV-specific           | `xtask/src/api.rs`                                                          |
| `api.rs` OpenFNV unit names (`Seconds`, `GameTime`, `GameUnits`, `GameUnitsPerSecond`, `Radians`, `Degrees`)             | OpenFNV-specific           | `xtask/src/api.rs`                                                          |
| `config_doc.rs` generated configuration reference                                                                        | OpenFNV-specific           | `xtask/src/config_doc.rs`                                                   |
| `tests/`, `docs/tests/`, `shadows/tests/`                                                                                | generic test suite         | `agent-rules-checks` (22 tests) plus 1 OpenFNV role/color/unit test         |

## Shared boundary

- Package: `agent-rules-checks` in `helpers/rust/xtask-checks`, library crate plus `agent-rules-check` binary.
- Configuration: `Config` carries `roots`, `max_file_lines`, `max_function_lines`, `max_nesting`, `duplicate_run`, `min_identifiers`, `generated_spellings`, `scalability_exempt_prefixes` and `check_api`, with defaults `src`, 400/60/4/40/8 and API checks enabled.
- Entry points: library `agent_rules_checks::check(&Config) -> Vec<String>`; CLI `agent-rules-check check [--root PATH]... [--max-file-lines N] [--max-function-lines N] [--max-nesting N] [--no-api]`.
- Error reporting: formatted `path:line: message` entries; non-empty failure list exits non-zero in the CLI.
- Test-support rules: paths with a `tests/` component skip docs, scalability, API array/role checks and shadows; Scalability additionally respects configured exempt prefixes.
- OpenFNV configuration: roots `apps`, `crates`, `xtask`; generated spellings collected from `openfnv_settings::Settings::SECTIONS`; scalability-exempt prefixes `crates/openfnv-test-support` and `xtask`; shared check runs first, then OpenFNV `api::failures` per file, then `config_doc::check`.

## Consumption and updates

OpenFNV's `xtask/Cargo.toml` declares `agent-rules-checks = { version = "0.1.0", path = "../docs/agent-rules/helpers/rust/xtask-checks" }`. The version field satisfies `cargo-deny`'s wildcard ban. Updating the submodule pointer updates the crate source in one step; no separate cargo revision or release is needed. Other Rust repositories can depend on the same path or run the binary through the submodule manifest with a local target directory.

## Test strategy

- 22 unit tests in the shared crate cover spacing, generic API rules, constant groups, scalability rules, documentation presence/restatement, shadow tables and literal generated-spelling branches.
- 1 OpenFNV test covers the local geometry/color/unit rules.
- Self-hosting runs the shared checker against the shared crate's own source, and the crate's CI runs `cargo test`, `cargo clippy --all-targets -- -D warnings`, rustfmt and the self-check.
