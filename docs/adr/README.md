# Architecture decisions

| ADR                                                           | Title                                             | Status                      |
| ------------------------------------------------------------- | ------------------------------------------------- | --------------------------- |
| [0001](0001-record-architecture-decisions.md)                 | Record architecture decisions                     | Accepted                    |
| [0002](0002-settings-and-platform-directories.md)             | Settings and platform directories                 | Superseded by 0015 and 0016 |
| [0003](0003-platform-and-performance-envelope.md)             | Platform and performance envelope                 | Accepted                    |
| [0004](0004-parity-clock-determinism-and-value-provenance.md) | Parity clock, determinism and value provenance    | Accepted                    |
| [0005](0005-reuse-maintained-crates.md)                       | Reuse maintained crates before writing plumbing   | Accepted                    |
| [0006](0006-per-function-parity-evidence.md)                  | Per-function parity evidence                      | Accepted                    |
| [0007](0007-visual-comparison-is-diagnostic.md)               | Visual comparison is diagnostic                   | Accepted                    |
| [0008](0008-parity-ini-configuration.md)                      | Read the original INI configuration during parity | Superseded by 0016          |
| [0009](0009-object-model-and-bevy-boundary.md)                | Object model and Bevy boundary                    | Accepted                    |
| [0015](0015-engine-settings-generation.md)                    | Generate engine settings from one schema          | Accepted                    |
| [0016](0016-own-settings-and-ini-provenance.md)               | Own game settings and record INI provenance       | Accepted                    |
| [0017](0017-audio-and-video-implementation.md)                | Choose the audio and video implementation         | Accepted                    |

A new ADR is added when a decision is costly to reverse, surprising without context, and the result of a real trade-off. The investigation lives in the issue; the ADR is the durable summary.

Prior implementation decisions for the plugin record model, asset source, world and cell model, NIF contract, physics, render baseline, LOD and Bink decoder are inputs, not accepted rules. The map's object-model, crate-graph, renderer, physics and audio tickets re-decide them. The prior own-format save model is superseded by reading original saves first and migrating to a native format later.

The locked cross-cutting rules are owned settings and platform directories (ADR 0016), generated settings schema (ADR 0015), the platform and performance envelope (ADR 0003), the parity clock and value provenance (ADR 0004), reuse of maintained crates (ADR 0005), and the object model and Bevy boundary (ADR 0009).
