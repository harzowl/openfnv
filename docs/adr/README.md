# Architecture decisions

| ADR | Title | Status |
| --- | --- | --- |
| [0001](0001-record-architecture-decisions.md) | Record architecture decisions | Accepted |
| [0002](0002-settings-and-platform-directories.md) | Settings and platform directories | Accepted |
| [0003](0003-platform-and-performance-envelope.md) | Platform and performance envelope | Accepted |
| [0004](0004-parity-clock-determinism-and-value-provenance.md) | Parity clock, determinism and value provenance | Accepted |
| [0005](0005-reuse-maintained-crates.md) | Reuse maintained crates before writing plumbing | Accepted |

A new ADR is added when a decision is costly to reverse, surprising without context, and the result of a real trade-off. The investigation lives in the issue; the ADR is the durable summary.

Implementation decisions for the plugin record model, asset source, world and cell model, NIF contract, physics, render baseline and LOD are not carried as accepted rules. They are inputs to the map's object-model, crate-graph, renderer and physics tickets, which re-decide them for the current design.
