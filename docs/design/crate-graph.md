# Crate graph

This is the target graph decided in the crate-graph ticket. It follows [ADR 0010](../adr/0010-crate-graph-and-facade.md).

## Rules

- A crate exists when a subsystem has its own public vocabulary, its own dependency edge, or owns one middleware dependency.
- No helper-only crates and no empty skeleton crates. The target list is recorded now; a crate appears when its first real code or contract lands.
- Formats are named `openfnv-formats-<format>`; subsystems are named `openfnv-<subsystem>`.
- Apps depend on the `openfnv` facade and `openfnv-settings`. Crates depend directly on each other.
- Bevy is confined to `apps/openfnv`, `openfnv-render` and `openfnv-host`. `openfnv-render` owns rendering and wgpu; `openfnv-host` owns the app window, input, schedules and session plugin. Rapier is confined to `openfnv-physics`, cpal to `openfnv-audio`.
- `openfnv-core`, `openfnv-data`, `openfnv-world`, `openfnv-game` and `openfnv-save` have no host or middleware dependencies.
- Coupled crates move together. A new crate updates this page, the facade map and the shared workspace policy in [`xtask.toml`](../../xtask.toml) ([workspace rules](../../docs/repo-kit/rules/rust/workspace.md)).

## Target graph

| Layer      | Crate                   | Purpose                                                    | May depend on                                                                                                                                               |
| ---------- | ----------------------- | ---------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Foundation | `openfnv-core`          | Identity, generational handles, arenas, ordered containers | Nothing but the standard library                                                                                                                            |
| Foundation | `openfnv-diagnostics`   | Structured tracing, logs and panic reporting               | `openfnv-core`                                                                                                                                              |
| Foundation | `openfnv-settings`      | Generated settings schema, platform directories and paths  | `openfnv-diagnostics`                                                                                                                                       |
| Foundation | `openfnv-assets`        | Archive-versus-loose lookup and shared byte cache          | `openfnv-formats-bsa`, `openfnv-settings`                                                                                                                   |
| Loading    | `openfnv-models`        | Shared model cache, placement and static collision extract | `openfnv-assets`, `openfnv-core`, `openfnv-data`, `openfnv-formats-nif`, `openfnv-world`                                                                    |
| Formats    | `openfnv-formats-bsa`   | BSA archives                                               | Nothing                                                                                                                                                     |
| Formats    | `openfnv-formats-esm`   | ESM/ESP plugins and load order                             | `openfnv-core` for identity                                                                                                                                 |
| Formats    | `openfnv-formats-dds`   | Texture headers and payloads                               | Nothing                                                                                                                                                     |
| Formats    | `openfnv-formats-nif`   | Meshes, materials and scene data                           | Nothing                                                                                                                                                     |
| Formats    | `openfnv-formats-kf`    | Animations                                                 | `openfnv-formats-nif`                                                                                                                                       |
| Formats    | `openfnv-formats-land`  | Terrain                                                    | Nothing                                                                                                                                                     |
| Formats    | `openfnv-formats-navm`  | Navmesh                                                    | Nothing                                                                                                                                                     |
| Formats    | `openfnv-formats-sav`   | Save container                                             | Nothing                                                                                                                                                     |
| Formats    | `openfnv-formats-audio` | Audio file decoding                                        | Nothing                                                                                                                                                     |
| Domain     | `openfnv-data`          | Typed plugin records from ESM subrecords                   | `openfnv-core`, `openfnv-formats-esm`                                                                                                                       |
| Domain     | `openfnv-world`         | Worldspaces, cells, references and streaming               | `openfnv-core`, `openfnv-data`                                                                                                                              |
| Domain     | `openfnv-game`          | Rules, session loop and simulation                         | `openfnv-core`, `openfnv-data`, `openfnv-world`, `openfnv-obscript`, `openfnv-physics`, `openfnv-save`                                                      |
| Domain     | `openfnv-save`          | Game-state persistence                                     | `openfnv-core`, `openfnv-data`, `openfnv-world`, `openfnv-game`                                                                                             |
| Loading    | `openfnv-loader`        | Builds the runtime world from plugin records               | `openfnv-core`, `openfnv-data`, `openfnv-formats-esm`, `openfnv-world`                                                                                      |
| Gameplay   | `openfnv-actors`        | Actors and actor values                                    | `openfnv-core`, `openfnv-world`, `openfnv-game`                                                                                                             |
| Gameplay   | `openfnv-ai`            | AI packages and navigation                                 | `openfnv-core`, `openfnv-world`, `openfnv-game`                                                                                                             |
| Gameplay   | `openfnv-combat`        | Damage, weapons and combat state                           | `openfnv-core`, `openfnv-world`, `openfnv-game`                                                                                                             |
| Gameplay   | `openfnv-quests`        | Quests and objectives                                      | `openfnv-core`, `openfnv-world`, `openfnv-game`                                                                                                             |
| Gameplay   | `openfnv-dialogue`      | Dialogue, topics and scenes                                | `openfnv-core`, `openfnv-world`, `openfnv-game`                                                                                                             |
| Gameplay   | `openfnv-obscript`      | Compiled ObScript runtime, command host and scheduler      | `openfnv-core`, `openfnv-data`, `openfnv-world`                                                                                                             |
| Gameplay   | `openfnv-ui`            | Data-driven menu, settings, console and debug models       | `agent-config`, `openfnv-core`, `openfnv-obscript`, `openfnv-save`                                                                                          |
| Host       | `openfnv-render`        | Bevy renderer, scene extraction and sky                    | `openfnv-core`, `openfnv-world`, `openfnv-game`, `openfnv-assets`, `openfnv-models`, `openfnv-formats-nif`, `openfnv-formats-dds`, `openfnv-settings`, Bevy |
| Host       | `openfnv-physics`       | Rapier collision and character motion                      | `openfnv-core`, `openfnv-world`                                                                                                                             |
| Host       | `openfnv-audio`         | cpal mixer and playback                                    | `openfnv-core`, `openfnv-formats-audio`                                                                                                                     |
| Host       | `openfnv-input`         | Action mapping                                             | `openfnv-settings`                                                                                                                                          |
| Host       | `openfnv-host`          | Bevy app host, window, input and session plugin            | `openfnv-render`, `openfnv-models`, `openfnv-ui`, `openfnv-game`, `openfnv-core`, `openfnv-world`, `agent-config`, `openfnv-settings`                       |
| Facade     | `openfnv`               | Stable public paths over the subsystem crates              | Public crates                                                                                                                                               |
| App        | `apps/openfnv`          | Game executable                                            | `openfnv`, `openfnv-settings`, Bevy                                                                                                                         |
| Dev        | `openfnv-test-support`  | Shared test fixtures                                       | Dev only                                                                                                                                                    |
| Dev        | `xtask`                 | Repository checks                                          | Dev only                                                                                                                                                    |

The gameplay rows other than `openfnv-obscript` are target crates. They appear when their contract lands; until then `openfnv-game` holds the code. `openfnv-obscript` holds the first script runtime slice and is exposed as `openfnv::obscript`. The editor, launcher and further app crates follow the same rule.

## Dependency direction

```text
formats ──> core
data    ──> core + formats-esm
world   ──> core + data
obscript ──> core + data + world
game    ──> core + data + world + obscript
save    ──> core + data + world + game
loader  ──> core + data + formats + world
host    ──> core + world + formats
bevy    ──> host + game
facade  ──> public crates
apps    ──> facade
```

No crate points back at the app. The core domain never imports a host crate. `openfnv-host` depends on `openfnv-render`; render does not depend on the host.

## First walking skeleton

Create the crates the first skeleton needs: `openfnv-core`, `openfnv-diagnostics`, `openfnv-settings`, `openfnv-assets`, the BSA/ESM/DDS/NIF format crates, `openfnv-data`, `openfnv-world`, `openfnv-loader`, `openfnv-game`, `openfnv-save`, `openfnv-render`, `openfnv-physics`, `openfnv-host`, `openfnv` and the game app. Defer the gameplay splits, audio, input and UI until their subsystems land.
