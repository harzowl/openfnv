# Implementation plan: first playable slice

## Scope

Goodsprings, `WastelandNV`, grid `(-18, 0)`, from `docs/design/target-cell.md`. Load the cell, render terrain and statics, walk with collision. No NPCs, items, scripts, audio, weather, LOD, or DLC.

The decisions are ADR 0002 through 0007. The offscreen harness is in `docs/design/fixture-render.md`.

## Stage 1: formats

These six can run in parallel.

1. **ESM container and record model** (ADR 0002). `Plugin`, `LoadOrder`, groups, records, `GameString`, compression, typed records. Tests: minimal header, nested groups, compressed record, `XXXX`, truncation, missing master.
2. **Asset source and BSA** (ADR 0003). `AssetPath`, BSA index, loose files, `Arc` cache, precedence. Tests: synthetic archives, priority, loose override, normalisation.
3. **DDS decode** (`docs/formats/dds-textures.md`). BC1/2/3 and uncompressed to RGBA8, sRGB and linear by slot. Tests: synthetic headers and known blocks.
4. **NIF geometry** (ADR 0005). Header, block table, typed block enum, nodes, shapes, materials, `NifScene`. Tests: synthetic NIFs per block and failure.
5. **NIF collision** (ADR 0006). Static chain, trimeshes, convex hulls, primitives, `NifCollision`. Tests: synthetic collision blocks.
6. **Terrain LAND** (ADR 0004). 33x33 heights, normals, colours, layers, cell-local mesh data. Tests: known grids, seams, quadrant flags.

## Stage 2: engine shell

7. **Windowed render shell** (ADR 0007). `DefaultPlugins` minus `LogPlugin`, window, camera, sun, fog, clear colour, `F3` and `F4`. Runs alongside stage 1; the fixture harness already proves offscreen rendering.

## Stage 3: conversion and physics

8. **NIF and terrain to Bevy** (ADR 0005, 0007). Meshes, materials, DDS images, shared handles, four terrain quadrants. Depends on 3, 4, 6, 7.
9. **Rapier world and colliders** (ADR 0006). Terrain heightfield, NIF static colliders, layers, configurable fixed step. Depends on 2, 5, 6.
10. **Player controller and input** (ADR 0006). Capsule, character controller, `MovementConfig`, first-person camera, `F3` debug. Depends on 7, 9.

## Stage 4: cell and acceptance

11. **Cell loader** (ADR 0002, 0004, 0006). Find the worldspace and cell, load `LAND` and static `REFR`s, resolve bases, spawn the player. Depends on 1, 2, 8, 9, 10.
12. **Goodsprings acceptance and Windows** (target cell, ADR 0007). Run the acceptance script; build and start the Windows binary. Depends on 11.

## Parallelism

- Stage 1 and 7 start together.
- 8 waits on 3, 4, 6, 7. 9 waits on 2, 5, 6. 10 waits on 7, 9.
- 11 joins everything; 12 is the gate.

## Acceptance

`docs/design/target-cell.md` is the script. The slice is done when it passes on Linux and the Windows build starts.
