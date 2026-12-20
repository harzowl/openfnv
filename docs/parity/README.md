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

The maintainer runs the retail game; the project does not automate the graphical launch. Raw captures stay in a private directory outside the repository. Committed tests use synthetic fixtures or expectations expressed as the project's own data.

## The ledger

The ledger is [`parity/ledger.tsv`](../../parity/ledger.tsv): one row per unique function address in the pinned reference. It is generated from the manifest and checked in CI. See [the ledger guide](ledger.md) for the schema, classification rules and workflow.

## Test tiers

1. **Unit** — pure logic, parser rules, arithmetic, state transitions.
2. **Property and fuzz** — hostile and truncated input, invariants, round trips.
3. **Synthetic golden** — deterministic transformations with fixtures the project owns.
4. **Retail oracle** — the original game and our engine on the same scenario.
5. **Visual frame** — diagnostic only: used when the maintainer reports a visual mismatch, not a required gate.

The first three run in CI. The retail-oracle tier runs where a legal game installation and a capture store are available. Visual comparison is diagnostic and needs the maintainer's report.

Every covered function names its test in the ledger. The rules are [ADR 0006](../adr/0006-per-function-parity-evidence.md) and [ADR 0007](../adr/0007-visual-comparison-is-diagnostic.md).

## Opening state trace

The opening slice has a committed ordered state trace fixture and comparison
test covering character creation, every VCG01 stage and objective, dialogue and
topic presentation, checkpoints and the final Goodsprings cell state. See
[opening-state-trace.md](opening-state-trace.md).

## Current state

The map is [issue #1](https://github.com/harzowl/openfnv/issues/1). The ledger is [issue #2](https://github.com/harzowl/openfnv/issues/2).
