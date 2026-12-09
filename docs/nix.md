# Nix

The flake is optional. It gives Linux developers the Rust toolchain, the C compiler, the quality tools, and the Linux libraries Bevy rendering needs.

```sh
nix develop
cargo xtask check
```

It follows `nixpkgs-unstable` and targets `x86_64-linux` and `aarch64-linux`. Windows builds use a native Rust install; the flake does not cover them.

If you already manage Rust yourself and only need the C toolchain:

```sh
nix shell nixpkgs#stdenv.cc
```
