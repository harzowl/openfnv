# Legal

This page is the canonical legal notice for OpenFNV. It is not legal advice.

## The short version

- You need a legally owned copy of **Fallout: New Vegas**, Steam app **22380**, version **1.4.0.525**. OpenFNV does not include the game and cannot be played without it.
- No game assets, game data, executables, DLLs, installers or decryption keys are in this repository.
- OpenFNV does not bypass copy protection or DRM.
- OpenFNV is not affiliated with or endorsed by ZeniMax Media, Bethesda Softworks or Obsidian Entertainment.
- The project's own code is licensed under GPL-3.0-or-later. That licence covers only the project's original work, never the game.

## Game ownership

OpenFNV is an engine, not a copy of the game. It reads data files from an installation you own. The supported target is the Steam PC release, version 1.4.0.525. Other releases are not supported.

If you do not own the game, you may not use OpenFNV with game data.

## What the repository contains

The repository contains original Rust code, tests, documentation, synthetic fixtures and development tools. It does not contain:

- `.esm`, `.esp`, `.bsa`, `.ba2`, `.nif`, `.dds`, `.ogg`, `.lip`, `.kf`, `.spt`, menu files, fonts, shaders or other game content;
- `FalloutNV.exe`, game DLLs, launchers or installers;
- disassembly, decompiler output or game memory dumps;
- anything that decrypts, patches or bypasses the game's protection.

Synthetic fixtures are created by the project. They are not extracted game files.

## The decompilation reference

The project reads a public, community-made decompilation of the game to establish behaviour. That reference is kept outside this repository and is never committed.

The decompilation's public-domain dedication covers only the contributors' own reconstruction. It does not grant rights in Fallout: New Vegas, its code, its data, its assets or its trademarks. OpenFNV therefore treats the decompilation as reference material, not as a source tree: the Rust implementation is written independently, and behaviour is confirmed against the retail game or public documentation.

The pinned reference revision is recorded in [docs/parity/reference.md](docs/parity/reference.md). No decompiled source or decompiler output is published in issues, pull requests or release artefacts.

## Test captures

Testing may run the retail game and record observations, screenshots, audio or video. Those captures are derived from the game and from your installation. They are test evidence, not project content.

- Raw captures stay outside the repository.
- Captures are not published to GitHub or shipped in releases.
- Committed tests use synthetic fixtures or expectations expressed as the project's own test data.

## Licence

OpenFNV's original code is licensed under the GNU General Public License, version 3 or later. The full text is in [LICENSE](LICENSE).

The GPL covers the project's original work. It cannot grant rights in ZeniMax's game, and it does not make a derivative of the game lawful.

Dependencies must be compatible with GPL-3.0-or-later. `cargo-deny` enforces the allowlist.

## Trademarks

Fallout, Fallout: New Vegas, Bethesda, Bethesda Softworks and ZeniMax are trademarks or registered trademarks of ZeniMax Media Inc. Obsidian Entertainment developed Fallout: New Vegas. All rights remain with their owners.

OpenFNV uses the game's name to describe compatibility. It does not use the name as its own brand and does not claim endorsement.

## Before a binary release

The project has not published a playable binary. Before it does, the licence and distribution position must be reviewed by a lawyer, including the status of a close reimplementation of the game's behaviour and the publication of any captured evidence.

## Contributions

By contributing, you confirm that you wrote the contribution or have the right to submit it, and that it contains no game assets, decompiled output or copied code from another implementation. You licence your contribution under GPL-3.0-or-later.
