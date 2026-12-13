# 0009 Object model and Bevy boundary

- **Status:** Accepted
- **Date:** 2026-12-13

## Context

The engine needs identities for base forms, placed references, cells, actors and script instances. Gamebryo used inheritance and reference counting; a Rust engine must choose ownership, deletion and iteration rules that are deterministic enough for parity and saves.

Bevy hosts the app today, but the parity core is kept free of Bevy so ECS scheduling and component rules cannot block parity work. Migrating gameplay, logic and rendering to Bevy is a post-parity goal if it preserves parity and the performance envelope.

The prototype is on the `research/4-object-model` branch. It exercises arenas, typed component tables, stale handles, reference moves, cell cascade, save identity and a host-side mirror.

## Decision

- Forms, references, cells, actors and script instances live in typed arenas in the Bevy-free core, addressed by generational handles. Bevy entities only mirror those handles; they are not game identity.
- Domain types stay concrete and named. A form has a small header in an arena; per-kind data lives in typed component tables keyed by form handles. The tables are private storage, not dynamic string-keyed components.
- Deletion bumps the slot generation, leaves a tombstone and makes the old handle fail on lookup. Slots are not reused immediately, so a stale handle cannot silently address a new form.
- Each container keeps an explicit deterministic order that mirrors the original source order: load order for forms and record order for cell children. FormID indexes are secondary maps. Simulation never iterates a hash map.
- The world owns the arenas. Each cell owns an ordered list of reference handles. A reference holds its base-form handle and parent cell; moving it updates both sides. Cell teardown cascades to its references.
- Actors are references with actor data, not a separate form identity. Script instances are runtime state in a separate arena keyed by their owner. Saves store FormID, RefID and aliases, never runtime handles.
- The core exposes a narrow command/query API to the host. Bevy mirrors state for presentation and input and sends commands back through that API. Bevy types do not enter the core during parity.
- After parity, migrating gameplay, logic and rendering to Bevy is tracked as a post-parity goal. Keep the seam narrow enough that the host adapter can be replaced without changing game rules. Revisit the goal if Bevy cannot preserve parity or the performance envelope.

## Alternatives

- Bevy entities as game identity now. It couples parity to ECS scheduling and component iteration order, and makes the Bevy-free core impossible.
- Refcounted trait objects per form type. It brings aliasing and cycle problems, poor cache locality and awkward save identity.
- One large form enum holding every kind's data. It grows without bound, wastes space for most forms and works against per-kind tables and later Bevy components.
- Immediate slot reuse after deletion. It produces ABA failures where a stale reference silently addresses a new form.
- Hash-map iteration for simulation. It is nondeterministic across builds and runs, which breaks parity and save comparisons.

## Consequences

The model is deterministic, testable and independent of Bevy. Rustdoc still exposes domain types; the tables stay behind accessors. Deletion needs explicit invalidation checks, and runtime-created forms need a save alias table. A later Bevy migration can re-express the typed tables as components at the cost of rewriting the host adapter, not the game rules.
