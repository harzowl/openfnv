# 0010 Crate graph and facade

- **Status:** Accepted
- **Date:** 2026-12-13

## Context

The project wants small crates per subsystem, re-exported by a thin facade so `openfnv::formats::bsa` stays the stable public path. The object model in [ADR 0009](0009-object-model-and-bevy-boundary.md) fixes a Bevy-free parity core and a host mirror.

The graph must decide where identity lives, which crate owns each middleware, how the domain layers depend on each other, and when a new crate earns its place. Over-splitting creates empty crates and artificial boundaries; under-splitting couples unrelated vocabularies.

## Decision

- A crate exists when a subsystem has its own public vocabulary, its own dependency edge, or owns one middleware dependency. File size and helper reuse do not create a crate.
- Formats are named `openfnv-formats-<format>`. Subsystems are named `openfnv-<subsystem>`.
- `openfnv-core` owns runtime identity, generational handles, arenas and ordered containers. `openfnv-formats-esm` depends on it for `FormId` and `ResolvedFormId`; plugin-specific types such as `Master` and `LoadOrder` stay at the format boundary.
- The domain layers are `openfnv-data` (typed plugin records), `openfnv-world` (worldspaces, cells, references), `openfnv-game` (rules and simulation) and `openfnv-save`. Dependencies flow `formats → data → world → game`, with `save` reading the layers below it.
- Gameplay subsystems become their own crates when their contract lands: actors, AI, combat, quests, dialogue, script and UI. Until then `openfnv-game` holds the code.
- Bevy is confined to `openfnv-host` and the apps. wgpu is confined to `openfnv-render`, Rapier to `openfnv-physics`, cpal to `openfnv-audio`. The core, data, world, game and save crates import none of them.
- Support crates are `openfnv-diagnostics` (tracing and logs), `openfnv-settings` (generated settings schema and platform paths) and `openfnv-assets` (archive-versus-loose lookup).
- Apps depend on the `openfnv` facade. Crates depend directly on each other. The facade re-exports the public crates.
- The target graph is recorded in [`docs/design/crate-graph.md`](../design/crate-graph.md). Crates are created on first use; the target list keeps the split intentional.

## Alternatives

- One large engine crate. It avoids dependency plumbing but couples formats, rules, rendering and platform code with no enforceable direction.
- One crate per file or helper. It creates empty boundaries, slows builds and makes the facade noise.
- A game crate that owns rendering, physics and audio. It pulls middleware into the core and makes the Bevy-free rule impossible to enforce.
- Bevy as the top-level dependency of every crate. It blocks parity work behind ECS decisions and prevents non-Bevy tests and tools.

## Consequences

The dependency direction is enforceable and the core stays portable and testable. The facade gives apps one stable path while crates keep precise dependencies. The graph is larger than a single crate, so CI builds more crates; the admission rule keeps it from growing without a subsystem behind each crate. The design page is the map for future crates and must change with the workspace.
