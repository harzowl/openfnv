# Crates

The workspace is split into small crates per subsystem and re-exported by a thin `openfnv` facade, so `openfnv::formats::bsa` is the stable public path.

The initial graph is decided in the crate-graph ticket on the [map](https://github.com/harzowl/openfnv/issues/1). Rules:

- `openfnv-core` and the game crates stay free of Bevy.
- `openfnv-render` and `openfnv-bevy` sit at the host edge.
- A crate owns one subsystem and one public vocabulary.
- No crate depends on another just to reuse one helper; shared helpers get their own crate.

No game crate exists yet. The first one lands after the map clears the crate graph and object model.
