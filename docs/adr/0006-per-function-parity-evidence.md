# 0006 Per-function parity evidence

- **Status:** Accepted
- **Date:** 2026-12-13

## Context

The reference lists 68,657 functions. The ledger gives each one a row, but a row is only a claim until a test exercises the function's observable behaviour. A rendered frame can prove a visual result; it cannot prove an inventory count, a damage formula, a quest stage transition or a parser edge case. Treating a screenshot or a subsystem smoke test as proof would hide exactly the mismatches parity is meant to catch.

## Decision

- Every in-scope function has a ledger row.
- Every row marked `partial`, `implemented`, `partial-verified`, `verified` or `replacement` names a test in its `test` field.
- The test must exercise the function's observable behaviour. Compiling the function, loading a cell or rendering a scene is not enough unless that is the function's behaviour.
- Choose the tier by the observable output:
  - pure logic, formats and arithmetic: a unit test, property test or synthetic golden test with captured cases;
  - game rules, state and timing: a unit test against captured retail values, or a retail-oracle scenario step;
  - rendering and visual output: a visual-frame comparison with an explicit tolerance.
- Visual comparison is one tier. It is not the default and it does not substitute for a non-visual function's test.
- One test may cover several functions only when it asserts each function's output. Every covered row names that test.
- `partial` means a tested subset exists and the `note` names the missing behaviour. It is progress, not parity.
- `implemented` means the named test exists and passes. `partial-verified` means the end-user confirmed a tested subset, recorded with scope and evidence in `parity/confirmations.toml`. `verified` means the end-user confirmed the whole function. A partial confirmation never verifies another function.
- Test identifiers are specific and stable:
  - Rust: `<path>::<test_name>`;
  - oracle: `<scenario>#<label>`.
- The ledger checker requires a non-empty `test` for a covered row and checks that a test path or scenario path exists. It cannot prove coverage; review and the oracle do.
- A generic `smoke` test, a screenshot of a scene and a "it compiles" claim are not per-function evidence.

## Alternatives

- Subsystem smoke tests. They are useful, but they do not tell us which functions are covered.
- Visual-only acceptance. It proves the picture and hides the state.
- Trust the reference reading without a test. It is a hypothesis, not evidence.

## Consequences

The test count grows with the implementation, but coverage becomes measurable per function. The ledger's `test` column is the index; the test tier depends on the function's observable output. Visual checks stay important for the visual tier and cannot be used as a shortcut elsewhere.
