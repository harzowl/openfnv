# 0005: NIF to Bevy mesh and material contract

## Status

Accepted.

## Context

Static meshes come from NIF files. The slice needs nodes, triangles, textures, and alpha, and nothing else. The format research fixes the header, block table, geometry layout, and material properties. Parsing must stay testable without a GPU, and every reference to the same base record must share one mesh.

## Decision

- `openfnv-formats` parses a NIF into a Bevy-free `NifScene` in NIF space: Z-up, NIF units. `openfnv-engine` converts to Bevy once, with `(x, y, z) -> (x, z, -y)`, and one NIF unit equals one world unit.
- The header must be 20.2.0.7, little-endian, user version 11, BS version `21..=34`. Block type names are resolved once into a `BlockType` enum with nested `NodeKind`, `ShapeKind`, `ShapeDataKind`, `MaterialKind`, `TextureKind`, and `StateKind`. The block loop matches the enum. The high-bit skip flag and index mask live in a private `BlockTypeIndex` newtype.
- Supported blocks: `NiNode` and the Bethesda node subclasses, `NiTriShape`, `NiTriStrips`, `BSSegmentedTriShape` with their data blocks, the Bethesda shader and texture properties, `NiMaterialProperty`, `NiTexturingProperty`, `NiSourceTexture`, and the alpha, stencil, depth, culling, shade, and specular properties. Everything else is skipped by the per-block size table.
- Structural damage returns a typed `NifError` with an offset. Unknown blocks, missing shape data, and bad indices become `NifWarning`s; the rest of the scene survives. A missing NIF at the cell is logged and the instance is skipped.
- Geometry conversion expands strips with the parity rule, drops degenerates, widens indices to `u32`, computes missing normals, keeps authored tangents, generates tangents only when a normal map exists, keeps UVs as authored, recomputes the AABB, and emits one mesh per shape.
- Materials resolve from root to shape, with the shape overriding ancestors. `BSShaderPPLightingProperty` plus `BSShaderTextureSet` is the primary path; `NiMaterialProperty` plus `NiTexturingProperty`/`NiSourceTexture` is the fallback; `BSShaderNoLightingProperty` maps to unlit. Alpha, culling, and depth come from their property blocks. The IR keeps the original values and shader flags; the engine maps to `StandardMaterial`.
- Each `AssetPath` is parsed once into an `Arc<NifScene>`. Mesh and material handles are cached by `(AssetPath, MeshId)` and `(AssetPath, MaterialId)` and shared by every reference. One entity per node carries the transform; one entity per shape carries the mesh.

## Consequences

The parser stays Bevy-free and fixture-testable. The engine owns one axis conversion and one material mapping. Repeated references share GPU resources. Unsupported content degrades per block or per shape instead of failing the cell.
