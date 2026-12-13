# Crates

The game itself lives here. The workspace is split into small crates per subsystem and re-exported by a thin `openfnv` facade, so `openfnv::formats::bsa` is the stable public path.

The initial graph is decided in the crate-graph ticket on the [map](https://github.com/harzowl/openfnv/issues/1). Rules:

- `openfnv-core` and the game crates stay free of Bevy.
- `openfnv-render` and `openfnv-bevy` sit at the host edge.
- The game rules, world model, actors, quests, save and scripting live in crates, not in the binary.
- `apps/` holds executable entry points only and depends on the crates.
- A crate owns one subsystem and one public vocabulary.
- No crate depends on another just to reuse one helper; shared helpers get their own crate.

No game crate exists yet. The first one lands after the map clears the crate graph and object model.
