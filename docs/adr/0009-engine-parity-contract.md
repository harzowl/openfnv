# 0009: Engine parity contract

## Status

Accepted. Phase 2 decisions, 2026-12-09. Amended by ADR 0012 for substitute tolerance and the Bink decoder.

## Context

Phase 2 maps the original renderer, physics, actors and AI. Those pages leave implementation choices open. This ADR settles the choices that change boundaries, test method or long-lived structure.

## Decision

### Rendering

- We implement the shaders ourselves and target the same visual result as the retail game.
- Retail `.sdp` packages are reference material for comparison. They are not loaded, shipped or executed at runtime.
- The local development machine is the image oracle for local comparisons. Each capture records the GPU, driver, game version, resolution, settings and shader package so a later run can be compared like for like. A change to that setup re-baselines the captures.

### Physics clock and scale

- Reproduce the original frame clock: variable delta, clamped to the documented 10–166 ms range, with the original substep policy.
- A fixed 60 Hz step is used for deterministic tests and captures, not for gameplay.
- One Rapier unit is one game unit. Gameplay coordinates are never converted to metres.
- The existing 7× Havok-to-game conversion at NIF load stays.
- Rapier's `length_unit` is set to the measured number of game units per metre. It is a measured value, not an assumed 7.

### Substitutes and AI

- SpeedTree and FaceGen use independent substitutes that read the original data. The visual difference is recorded as a known difference; no licensed SpeedTree runtime or FaceGen SDK is used.
- AI observable outcomes must match the original game now. Internal goal, plan and procedure architecture may differ only if every acceptance scenario matches.

### Determinism

- A fixed seed and the same input timeline produce the same result on the same build and platform.
- Tests and captures use fixed seeds.
- Cross-platform comparisons use bounded tolerances and Rapier's determinism features where they help. We do not claim bit-identical results across different machines.

### Value provenance

- Every numeric gameplay constant has a source: a public documented default, a decompilation initializer or formula confirmed against the retail game, or a recorded retail measurement.
- No constant is invented or left as a round-number guess.
- A provisional constant is marked as provisional and tracked by a ticket. It is not a parity claim.
- This applies to speed, jump, gravity, step, snap, slope, damage, timers, interaction ranges and every similar value.

## Consequences

Phase 2 has one contract for rendering, physics, AI, determinism and numeric sources. Where Rapier cannot reproduce Havok exactly, the difference is bounded and recorded. Where a value has no source yet, it stays visible as a gap instead of becoming silent behaviour.
