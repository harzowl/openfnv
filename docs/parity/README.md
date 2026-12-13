# Parity

OpenFNV reproduces behaviour, not source. A subsystem is in parity when the retail game and our implementation agree on the same scenario.

## The rule

- The original game is the oracle.
- A reading from the decompilation reference is a hypothesis until the oracle or public documentation confirms it.
- No guessed constants, fallbacks or placements. If a behaviour has no source, the gap stays visible as an issue.
- Middleware behaviour counts. Havok, Gamebryo, SpeedTree and zlib may be replaced, but their observable effect must match.
- Retail shader packages and menu XML are reference material. They are never loaded or shipped at runtime.
- Timing, determinism, substitutes and numeric constants follow [ADR 0004](../adr/0004-parity-clock-determinism-and-value-provenance.md).

## The oracle

A scripted scenario runs the retail game and records what happened. Our engine runs the same scenario and emits the same kind of trace. A differential harness compares the two.

The oracle captures:

- values: actor values, globals, inventory counts, quest state, lock state, enabled state;
- transforms and movement over a fixed number of game loops;
- saves, for compatibility tests;
- frames, for visual comparison;
- logs and errors, because a crash is behaviour too.

The retail runs happen under a headless compositor and are muted. Raw captures stay in a private directory outside the repository. Committed tests use synthetic fixtures or expectations expressed as the project's own data. The run rules are in [running the oracle](oracle-runs.md).

## The ledger

Every in-scope original function has one ledger row:

| Field | Meaning |
| --- | --- |
| Address | The original function's address in the pinned revision. |
| Unit | The source unit the function belongs to. |
| Scope | `game`, `replacement`, or `excluded` with a reason. |
| Rust path | The implementation, or the replacement that covers it. |
| Test | The unit, golden or oracle test that proves it. |
| Status | `not-started`, `implemented`, `verified`. |

The ledger is generated from a manifest and checked in CI. A function with no row fails the check. The schema and the classification rules are decided in the ledger ticket.

## Test tiers

1. **Unit** — pure logic, parser rules, arithmetic, state transitions.
2. **Property and fuzz** — hostile and truncated input, invariants, round trips.
3. **Synthetic golden** — deterministic transformations with fixtures the project owns.
4. **Retail oracle** — the original game and our engine on the same scenario.
5. **Visual frame** — rendered output compared with explicit tolerances.

The first three run in CI. The last two run where a legal game installation and a capture store are available.

## Current state

The map is [issue #1](https://github.com/harzowl/openfnv/issues/1). The oracle harness is [issue #3](https://github.com/harzowl/openfnv/issues/3); the ledger is [issue #2](https://github.com/harzowl/openfnv/issues/2).
