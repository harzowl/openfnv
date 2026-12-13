# 0014 Bevy-first renderer

- **Status:** Accepted
- **Date:** 2026-12-13

## Context

ADR 0011 put a custom wgpu renderer inside a Bevy host. That duplicated cameras, meshes, materials, textures, lights, draw order and a custom render phase. Bevy 0.20 already provides all of them, and the maintenance cost was slowing the playable engine down. The project direction is to use Bevy wherever it can express the behaviour.

ADR 0007 keeps visual comparison diagnostic. ADR 0003 sets the platform and performance envelope.

## Decision

- Bevy owns rendering: cameras, meshes, images, materials, lights, the clear colour and the sky.
- `openfnv-render` extracts backend-neutral data: vertices, indices, material state, texture sources, collision, terrain and sky colours. It does not own a graphics device.
- `openfnv-bevy` turns that data into `Mesh`, `Image`, `StandardMaterial` and entities, and maps NIF state onto Bevy material state.
- Weather ambient and sunlight drive `GlobalAmbientLight` and `DirectionalLight`. The sky gradient is a Bevy unlit material on a large sphere.
- Use raw wgpu only where Bevy has no equivalent. Record the reason at the call site.
- The custom wgpu phase, shaders, pipeline cache and GPU-only tests are removed. The retail scene test runs on extracted data without a GPU.

## Alternatives

- Keep the custom wgpu phase. It keeps exact control of D3D9 state, but maintains a second renderer and blocks the playable path.
- Use raw wgpu without Bevy. It gives up the Bevy app and asset pipeline, which have to exist anyway.
- Translate every original shader. It is a large compiler project before the next visible result.

## Consequences

The renderer is much smaller and follows Bevy upgrades and features. Some original state is approximated through `StandardMaterial`; the oracle and the material mapping decide where that matters. Bethesda-specific shaders that Bevy cannot express become focused extensions rather than a parallel renderer.
