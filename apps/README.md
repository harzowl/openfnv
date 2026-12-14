# Apps

`apps/` holds executable entry points only. The game itself lives in `crates/`.

This is the OpenMW-style split: executables here, libraries in `crates/`. It keeps the entry points visible and gives the launcher and editor a clear home. The alternative, a pure-Rust all-crates workspace, was considered and rejected for this project.

The game binary is a thin host: it reads the game data directory from `--game-data-dir`, loads the base plugin, builds a Goodsprings session, and starts the Bevy shell with the session and render plugins. It carries no game rules, no world model and no save logic. Every engine setting has one schema that generates the command line, environment and TOML forms; see the [configuration design](../docs/design/configuration.md) and the generated [reference](../docs/configuration.md).

```sh
cargo run --release -p openfnv-app -- --game-data-dir "/path/to/Fallout New Vegas/Data"
```

Launcher and editor binaries will live here too. They use the same crates as the game; they are not separate implementations.

The final package graph is decided by the crate-graph ticket on the [map](https://github.com/harzowl/openfnv/issues/1).
