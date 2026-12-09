# Parity knowledge base

The shared index and source ledger for the Fallout: New Vegas parity effort. The map is **Fallout: New Vegas full parity plan** (#167); its phases and decision tickets live on the issue tracker.

This folder records facts and settled decisions. It is not a scratch pad and not a second issue tracker.

## Source hierarchy

1. **Original game observation** — the oracle. Behaviour, state, timing, images and audio from the retail game win over any reconstruction.
2. **Local decompilation reference** — primary source for engine and gameplay behaviour. Cite units and functions by relative names. Never commit its absolute path, copied code or generated names as facts.
3. **GECK and public format documentation** — primary for on-disk formats, records, settings and editor semantics.
4. **NVForever** — secondary implementation observation only. It is buggy and contains non-original features. Never copy its workarounds.
5. **Hypothesis** — a stated guess that still needs a source or an oracle check.

## Provenance tags

Use one of these on every claim that matters:

- `[documented]` — owned by a public format/API/editor source.
- `[observed]` — reproduced in the original game.
- `[decomp]` — established from the local decompilation reference.
- `[nvforever]` — observed in NVForever; useful as a lead, never as authority.
- `[hypothesis]` — unverified and tracked.

## Rules

- No original assets, copied code, decompiler identifiers, absolute reference paths or retail data paths.
- One home per fact. Link instead of copying.
- Parity beats convenience. Do not record an invented fallback, neutral colour or placement change as accepted behaviour.
- A missing fact is a gap, not a licence to guess.
- Update the index and the owning page when a ticket resolves.

## Index

- [Acceptance](acceptance.md) — oracle, scenarios, comparisons and tolerances.
- [Runtime](runtime.md) — bootstrap, main loop, schedules, determinism and timers.
- Data and formats — pending Phase 1.
- World and streaming — pending Phase 1.
- Rendering and effects — pending Phase 2.
- Physics and collision — pending Phase 2.
- Actors and animation — pending Phase 2.
- AI and navmesh — pending Phase 2.
- Combat and magic — pending Phase 3.
- Items and crafting — pending Phase 3.
- Quests, dialogue and conditions — pending Phase 3.
- Scripting and console — pending Phase 3.
- UI and input — pending Phase 3.
- Audio and voice — pending Phase 3.
- Save model — pending Phase 4.
- Platform and performance — pending Phase 4.
