# Parity knowledge base

The shared index and source ledger for the Fallout: New Vegas parity effort. The map is **Fallout: New Vegas full parity plan** (#167); its phases and decision tickets live on the issue tracker.

This folder records facts and settled decisions. It is not a scratch pad and not a second issue tracker.

OpenFNV is a clean-room implementation. The local decompilation only shortens the search for a solution: it is a hint for what to investigate, never the solution itself. We design and write independent code.

## Source hierarchy

1. **Original game observation** — the oracle. Behaviour, state, timing, images and audio from the retail game win over any reconstruction.
2. **GECK and public format documentation** — primary for on-disk formats, records, settings and editor semantics.
3. **Local decompilation reference** — a hint that shortens the search. It may be consulted for game-data facts such as form types, FormIDs and record relationships, and for behaviour leads to verify. It is not authority, not a solution, and not implementation guidance. Its codebase cleanliness and structure can be inaccurate or assumed. Confirm every claim against the oracle or public docs.
4. **Hypothesis** — a stated guess that still needs a source or an oracle check.

## Provenance tags

Use one of these on every claim that matters:

- `[documented]` — owned by a public format/API/editor source.
- `[observed]` — reproduced in the original game.
- `[decomp]` — a lead from the local decompilation reference; not yet confirmed by the oracle or public docs.
- `[hypothesis]` — unverified and tracked.

## Rules

- This is a clean-room implementation: never copy another implementation's code, decompiler-generated code identifiers, comments, structure or assets.
- Allowed decompilation use: look up game-data facts such as form types, FormIDs, signatures and record relationships, and find behaviour leads to verify.
- Not allowed: use decompilation as implementation guidance, design, acceptance evidence, or a source of code or structure. Write independent code.
- No original assets, copied code, decompiler identifiers in product code, absolute reference paths or retail data paths. Research notes may cite relative unit/function names to locate a lead; those names never enter product code.
- One home per fact. Link instead of copying.
- Parity beats convenience. Do not record an invented fallback, neutral colour or placement change as accepted behaviour.
- A missing fact is a gap, not a licence to guess.
- Update the index and the owning page when a ticket resolves.

## Index

- [Acceptance](acceptance.md) — oracle, scenarios, comparisons and tolerances.
- [Runtime](runtime.md) — bootstrap, main loop, schedules, determinism and timers.
- [Settings and localisation](settings-localisation.md) — INIs, presets, registry, plugin activation, GMST and shipped languages.
- [Formats and DLC](formats-dlc.md) — records, archives, load order, asset formats and official content mounting.
- [World and streaming](world.md) — grid, reference lifetime, terrain seams, LOD, canopy, water, weather, sky and regions.
- [Content inventory](content-inventory.md) — base-game and DLC content counts and verification matrix.
- [Rendering and effects](rendering.md) — scene graph, materials, shaders, image spaces, decals, particles, shadows, SpeedTree, FaceGen, water, sky, LOD and post-processing.
- [Physics and collision](physics.md) — Havok shapes and layers, character control, projectiles, explosions, raycasts, islands and the Rapier mapping.
- [Actors and animation](actors-animation.md) — actor state, actor values, process levels, skeletons, locomotion, idles, furniture, first person, FaceGen, head tracking and death/ragdoll.
- [AI and navmesh](ai-navmesh.md) — packages and selection, detection, combat, navmesh records, path building and process ordering.
- [Combat and magic](combat.md) — damage, armour, condition, criticals, spread, projectiles, explosions, melee, active effects, VATS and difficulty.
- [Items and crafting](items.md) — item forms, stacks, ownership, containers, barter, leveled lists, recipes, repair and weapon mods.
- [Quests and dialogue](quests-dialogue.md) — stages, objectives, conditions, topics/infos/responses, conversation state, challenges and achievements.
- [Scripting and console](scripting.md) — script units, scopes, event blocks, the command table, condition functions, VM, compiler and console.
- [UI and input](ui-input.md) — XML tiles, menu classes and stack, HUD, Pip-Boy, menus, minigames, notifications and bindings.
- [Audio and voice](audio.md) — mix buses, attenuation, loops, impacts, region and weather sound, media sets, voice, lip sync and radio.
- [Save model](save-model.md) — the own-format `.ofsave` container, state deltas, identity, atomic writes, slots, migration and equivalence testing.
- [Platform and performance](platform.md) — the Linux/Windows 64-bit envelope, hardware tiers, frame and memory budgets, display, controllers, crash handling and 64-bit limits.
- [Implementation plan](implementation-plan.md) — the ordered implementation phases, tickets, oracle probes, acceptance mapping and definition of done.
- [Phase 5 report](phase5-report.md) — the data-core and parity-harness gate package.
- [Phase 6 report](phase6-report.md) — the settings, archive and asset-pipeline gate package.
