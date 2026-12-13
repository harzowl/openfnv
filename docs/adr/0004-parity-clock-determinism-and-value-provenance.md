# 0004 Parity clock, determinism and value provenance

- **Status:** Accepted
- **Date:** 2026-12-13

## Context

Parity is about observable behaviour, including timing. The original game runs a variable frame delta and its own substep policy. A fixed-step clock is easier to test, but it changes the timing-sensitive parts of physics, AI and animation. Rendering, substitutes and gameplay constants have the same problem: a modern implementation can look close and still be wrong.

## Decision

### Clock

- Gameplay uses the original variable frame delta, clamped to 10–166 ms, with the original substep policy.
- A fixed 60 Hz step is used for deterministic tests and captures, not for gameplay.
- A fixed-step game clock is a post-parity modernization. It is a separate decision, recorded in the map's out-of-scope list, and it needs the same oracle evidence before it can replace the original clock.

### Rendering

- We implement the shaders ourselves and target the same visual result as the retail game.
- Retail shader packages are reference material for comparison. They are not loaded, shipped or executed at runtime.
- Each image capture records the GPU, driver, game version, resolution, settings and shader package so a later run can be compared like for like. A change to that setup re-baselines the captures.

### Substitutes

- SpeedTree and FaceGen use independent substitutes that read the original data. The visual difference is recorded as a known difference. No licensed SpeedTree runtime or FaceGen SDK is used.
- AI observable outcomes must match the original game. Internal goal, plan and procedure architecture may differ only if every acceptance scenario matches.

### Determinism

- A fixed seed and the same input timeline produce the same result on the same build and platform.
- Tests and captures use fixed seeds.
- Cross-platform comparisons use bounded tolerances and the chosen physics backend's determinism features. We do not claim bit-identical results across different machines.

### Value provenance

- Every numeric gameplay constant has a source: a public documented default, a reference initializer or formula confirmed against the retail game, or a recorded retail measurement.
- No constant is invented or left as a round-number guess.
- A provisional constant is marked as provisional and tracked by a ticket. It is not a parity claim.
- This applies to speed, jump, gravity, step, snap, slope, damage, timers, interaction ranges and every similar value.

### Units

- Gameplay coordinates use game units. A physics backend is configured so one physics unit is one game unit; gameplay maths is never done in metres.
- The Havok-to-game scale at NIF load is a data conversion, not a gameplay unit conversion. The physics ticket owns the exact value and its test.

## Alternatives

- Fixed-step gameplay from day one. It is more deterministic, but it diverges from the original clock.
- Approximate constants without sources. It produces a plausible game that is not parity.
- Load the retail shader packages at runtime. It is a licensing and portability problem and hides our own shader behaviour.

## Consequences

The clock, renderer, substitutes, AI and every numeric constant have one rule: match the original and prove it. Timing differences are visible as parity issues, not accepted modernisation. The fixed-step clock and any other modernisation wait until parity is proven.
