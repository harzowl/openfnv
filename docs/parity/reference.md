# Reference checkout

OpenFNV reads the public [momusdigital/fnv_decomp](https://github.com/momusdigital/fnv_decomp) reconstruction to establish what the original game does. It is reference material, not a source tree.

## Rules

- The checkout lives outside the repository and is never committed.
- The pinned revision is recorded here and in [`parity/pin.toml`](../../parity/pin.toml).
- The checkout's build output, generated files and file layout are not part of this project.
- Findings are written in our own words. Do not paste decompiled code, decompiler identifiers or line references into public issues, commits or docs.
- Behaviour is confirmed against the retail oracle or public documentation before it is treated as fact.

## Pin

| Field            | Value                                                              |
| ---------------- | ------------------------------------------------------------------ |
| Repository       | `momusdigital/fnv_decomp`                                          |
| Commit           | `091be58e3187654bc499bb8827dd26da43e92f06`                         |
| Game version     | 1.4.0.525, Steam app 22380                                         |
| Manifest         | `build/units.json`                                                 |
| Manifest SHA-256 | `2480b5f982db573f3385413d001a9c060836254dfeb84636dbc254db5225fcac` |

The ledger is generated from this manifest. See [the ledger guide](ledger.md).

## Why it is not vendored

The reference's dedication covers the contributors' own reconstruction, not the game. Vendoring it would put decompiled game code in a GPL repository and blur the line this project draws between reference and implementation. Keeping it external also makes the pin explicit and replaceable.
