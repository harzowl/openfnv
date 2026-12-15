# Nix

The flake provides the pinned Rust toolchain and the libraries the engine needs. The [README](../README.md#build) gives the general build instructions; the flake is one supported development environment on Linux.

```sh
nix develop
```

The shell includes:

- Rust 1.100.1 with `rustfmt` and `clippy`
- `cargo-deny`, `cargo-mutants`, `cargo-nextest`
- a C toolchain and `pkg-config`
- ALSA, X11, Wayland, udev and Vulkan loader libraries
- `sway`, `grim` and `wtype` for headless oracle runs
- `ffmpeg`, `jq` and Python for development tools

The shell sets `LD_LIBRARY_PATH` for the runtime libraries. It does not install a game.

The flake pins the toolchain and the registry inputs. To update, change the pin and run `nix flake update`, then run the full check.
