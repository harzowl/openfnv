# 0007 Visual comparison is diagnostic

- **Status:** Accepted
- **Date:** 2026-12-13
- **Amends:** [0006](0006-per-function-parity-evidence.md)

## Context

Visual comparison against the retail game is expensive, environment-sensitive and unnecessary for most functions. A rendered frame can hide a wrong inventory count, a damage formula or a parser edge case. The end user is the visual authority for the finished product: they will report a visual mismatch when one matters.

## Decision

- Visual comparison is not a required acceptance gate.
- Every covered function still names a behaviour test under [ADR 0006](0006-per-function-parity-evidence.md).
- The maintainer reports a visual mismatch. Only then do we capture the retail frame and the OpenFNV frame and compare them with explicit tolerances.
- Oracle runs may record screenshots for diagnostics. A screenshot does not decide pass or fail unless the scenario explicitly marks a visual check.
- A visual acceptance test is allowed for a specific rendering bug or a rendering function whose output is the picture.
- Keep the visual tier's tooling, but do not make every subsystem pass it.

## Alternatives

- Require visual parity for every subsystem. It is slow, GPU-dependent and proves little about non-visual functions.
- Never compare visuals. It leaves reported visual mismatches without evidence.

## Consequences

Behaviour tests remain the mandatory evidence. Visual work is driven by the maintainer's report, with captures as the diagnostic record. The test suite stays smaller and the visual environment does not gate implementation.
