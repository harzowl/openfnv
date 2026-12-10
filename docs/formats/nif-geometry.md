# NIF geometry and material blocks

Research ticket #5. Static exterior meshes only.

## Overview

A Fallout: New Vegas mesh is a block table with a scene-graph tree on top. The tree is made of `NiNode` and its Bethesda subclasses. The leaves are `NiTriShape` or `NiTriStrips` blocks, each pointing at a geometry-data block (`NiTriShapeData` or `NiTriStripsData`) that holds vertices, normals, optional tangents, optional vertex colors, UVs and triangle indices. Transforms live on every node and shape: a translation, a 3×3 rotation and a uniform scale, composed down the tree.

Materials and textures are attached to the tree as properties, not baked into the shape. A shape inherits the nearest property of each type from its ancestors. The common Fallout path is a `BSShaderPPLightingProperty` with a `BSShaderTextureSet` of six file names. Older or special meshes use `NiMaterialProperty` plus `NiTexturingProperty` maps that point at `NiSourceTexture` blocks. Alpha, stencil (two-sided), specular, shading and depth behaviour come from small sibling properties.

The slice only needs: the node hierarchy and transforms, `NiTriShape`/`NiTriStrips` with their data blocks, `BSShaderPPLightingProperty` with `BSShaderTextureSet`, `BSShaderNoLightingProperty`, `NiMaterialProperty`, `NiTexturingProperty`/`NiSourceTexture`, and `NiAlphaProperty`/`NiStencilProperty`. Everything else can be skipped by block type or by the per-block size table. Collision (`bhk*`) belongs to the separate collision ticket.

## Header and version handling

The file starts with an ASCII line ending in `\n`. Every supported file contains the text `File Format`. Fallout: New Vegas writes:

```
Gamebryo File Format, Version 20.2.0.7\n
```

After that line, in order:

| Field | Type | Slice handling |
| --- | --- | --- |
| Version | `u32` | Require `0x14020007` (20.2.0.7). |
| Endian flag | `u8` | Require `1` (little-endian). Reject swaps. |
| User version | `u32` | Require `11` for Fallout 3/New Vegas. |
| Block count | `u32` | Number of blocks in the file. |
| BS version | `u32` | Accept `21..=34`; target `34`. The retail engine rejects below `21`. |
| Author | `u8` length (includes NUL) + bytes | Skip after bounds check. |
| Process script | same shape | Skip. |
| Export script | same shape | Skip. |
| Block type count | `u16` | Number of distinct class names. |
| Block type names | `u32` length + bytes, repeated | Map type index to name. |
| Block type index | `u16` per block | High bit `0x8000` marks a block the engine does not instantiate. |
| Block sizes | `u32` per block | Used to skip unknown or skipped blocks. |
| String count | `u32` | Fixed-string table size. |
| Max string length | `u32` | Allocation hint only. |
| Strings | `u32` length + bytes, repeated | `NiFixedString` and file paths index this. |
| Group count | `u32` | Usually zero for static meshes. |
| Group sizes | `u32` per group | Skip. |
| Blocks | bodies in order | Read only known types; skip the rest. |
| Footer | `u32` root count + `u32` link per root | Scene roots to spawn. |

Notes that matter:

- The header version check happens before the block table. Fail closed with a typed error instead of guessing.
- The block type index high bit is the "skip" flag used for blocks with no loader (typically Havok). It is not part of the type index. Always honour the per-block size table so a skipped block does not desynchronise the stream.
- References are `u32` block indices; `0xFFFFFFFF` means null. `NiFixedString` values are `u32` indices into the string table. Do not treat them as C strings in the block body.
- Every `NiObjectNET`-derived block (nodes, shapes, properties, textures) begins with a name (`u32` string-table index), an extra-data list count and refs, then a controller ref. A parser can read and discard the extras/controllers for the slice.
- The footer is the only reliable list of scene roots. Do not assume block 0 is the root.

## Block model

Treat the file as `Vec<Block>` where `Block = { type_name, body }`. Resolve references after the table is read. The reader needs three views:

- Raw block list, enough to skip.
- Typed blocks the slice cares about.
- A resolved object graph with parent/child and property lookups.

## Static geometry

### Scene graph and transforms

`NiNode` adds a child count, child references, an effect count and effect references. The slice reads children and ignores effects. Bethesda subclasses to accept:

- `BSFadeNode` — group node. Retail room tiles store a 90° yaw on the root `BSFadeNode` that is not part of the rendered transform; applying it rotates whole tiles. Keep the root node's translation and scale, but treat its rotation as identity.
- `BSMultiBoundNode` — group node plus a bounds ref; use the children.
- `BSOrderedNode` — group node plus sort bounds; use the children.
- `BSTreeNode` — tree variant with bone lists; use the children.
- `BSLeafAnimNode` — tree-related group; use the children.
- `NiBillboardNode` — billboard mode; defer, treat as a normal node for the slice.
- `NiSwitchNode` / `NiLODNode` — only one child is active. For the slice pick the active/indexed child (or child 0 for LOD) and skip the rest.

Every `NiAVObject` stores a transform in file order: translation `vec3`, rotation `3×3` as nine `f32`, scale `f32`. Scale is documented as uniform. Compose world transforms parent to child. There is no pivot node concept to reconstruct.

### Mesh blocks

`NiTriShape` and `NiTriStrips` add no fields to `NiGeometry`; the difference is only the data block type. `BSSegmentedTriShape` adds segment metadata; ignore the segmentation and render the whole triangle list. The geometry block body is:

1. Base `NiAVObject` data (name, extras, controller, flags, transform, property refs, collision ref).
2. Data block ref.
3. Skin-instance ref (ignore for static).
4. Material data: material count, then a name string-index and an extra `i32` per material, an active-material `i32`, and a needs-update `u8`.

Geometry data (`NiGeometryData` derived) for Fallout 3/New Vegas:

| Field | Type | Notes |
| --- | --- | --- |
| Group ID | `i32` | Ignore. |
| Vertex count | `u16` | Also caps indices. |
| Keep flags | `u8` | Collision only; ignore. |
| Compress flags | `u8` | Ignore. |
| Has vertices | `u8` | Must be true. |
| Vertices | `vec3` × count | Object space. |
| Data flags | `u16` | Fallout uses the Bethesda layout: bit 0 = has UV, bits 6–11 = Havok material, bit 12 = has tangents. |
| Has normals | `u8` | If absent, compute. |
| Normals | `vec3` × count | Present when the flag is set. |
| Tangents/bitangents | two `vec3` × count | Present when bit 12 is set; stored contiguously after the normals as three vectors per vertex. |
| Bound | `vec3` centre + `f32` radius | Can be recomputed. |
| Has vertex colors | `u8` | Optional. |
| Vertex colors | `RGBA f32` × count | Optional. |
| UVs | `vec2` × count | Present when bit 0 is set. Fallout 3/New Vegas uses one set. |
| Consistency | `u16` | Runtime only; ignore. |
| Additional data | ref | Ignore. |

`NiTriShapeData` then adds a triangle-list length `u32`, a has-list `u8`, the `u16` indices, a shared-normal group count `u16`, and for each group a count plus `u16` indices. Shared-normal groups are an optimisation; ignore them.

`NiTriStripsData` adds a strip count `u16`, a `u16` length per strip, a has-points `u8`, and the point list. Convert strips to triangles with parity: for point `i >= 2`, emit `(i-2, i-1, i)` when `i` is even and `(i-2, i, i-1)` when `i` is odd; skip degenerate triangles. This is exactly the fan/parity rule the original engine uses when it expands strips for normals.

Vertex counts and indices are 16-bit. A static mesh cannot exceed 65,535 vertices per data block; split shapes are how the original assets stay under that.

### Bounds

The file bound is a sphere. Bevy wants an AABB for culling and picking. Recompute it from positions after conversion; keep the file sphere only if a later LOD/culling design needs it.

## Materials, textures, and properties

Properties live in the `NiAVObject` property list. Resolve them while walking from root to shape: a shape's own property of a type overrides all ancestors; otherwise the nearest ancestor wins. Do not assume the shader or material sits on the shape itself. A whole subtree often inherits one material from a `BSFadeNode` or `NiNode`.

### `NiMaterialProperty`

For Fallout 3/New Vegas (BS version ≥ 26) the block carries only:

- specular colour (`vec3`)
- emissive colour (`vec3`)
- glossiness (`f32`)
- alpha (`f32`)
- emissive multiplier (`f32`)

Ambient and diffuse colours are not stored at these versions. Base colour therefore comes from the texture (or white if there is none), not from the material block.

### `NiTexturingProperty` and `NiSourceTexture`

`NiTexturingProperty` is the legacy texture path. It carries a flags word and a map count, followed by map records in slot order: base, dark, detail, gloss, glow, bump, normal, parallax, then decals and shader maps. A map record carries a texture link, a filter/clamp flags word and an optional UV transform. A missing map is encoded by its presence value.

`NiSourceTexture` carries:

- use-external `u8`
- file name: for 20.2 this is a `NiFixedString` index (the old length-prefixed form is pre-20.1)
- pixel-data ref (normally null for external textures)
- 12-byte format preferences
- static `u8`, direct-render `u8`, persist-render-data `u8`

Most Fallout static meshes do not use this path. Treat it as a fallback when no Bethesda shader texture set exists, and read the file name from the string table.

### Bethesda shader properties

The primary path is `BSShaderPPLightingProperty`. For BS version 34 the body is:

1. Shader type `u32`.
2. Shader flags `u32`.
3. Shader flags 2 `u32`.
4. Environment-map scale `f32`.
5. Texture clamp mode `u32`.
6. `BSShaderTextureSet` ref.
7. Refraction strength `f32`.
8. Refraction fire period `i32`.
9. Parallax max passes `f32`.
10. Parallax scale `f32`.

`BSShaderTextureSet` is a count `u32` followed by that many length-prefixed file names. Six is the normal count:

| Slot | Meaning |
| --- | --- |
| 0 | diffuse |
| 1 | normal/gloss |
| 2 | glow |
| 3 | height/parallax |
| 4 | environment |
| 5 | environment mask |

`BSShaderNoLightingProperty` reuses the base shader fields and texture clamp mode, then adds a length-prefixed texture file name and four falloff floats. Shader type 33 identifies it; render it as an unlit material.

Other shader properties exist (`SkyShaderProperty`, `TileShaderProperty`, `WaterShaderProperty`, `DistantLODShaderProperty`, `BSDistantTreeShaderProperty`, `TallGrassShaderProperty`). For the slice, map tile/sky variants to unlit and defer water, tree and grass variants.

### Shader flags

Two 32-bit words control the Bethesda shader paths. Only a subset changes the slice:

| Flag | Bit | Slice use |
| --- | --- | --- |
| F3SF1 Specular | 0 | Enable specular response if approximating. |
| F3SF1 Vertex Alpha | 3 | Use vertex alpha. |
| F3SF1 Environment Mapping | 7 | Defer. |
| F3SF1 Alpha Texture | 8 | Alpha comes from the texture; still needs `NiAlphaProperty`. |
| F3SF1 Parallax | 11 | Defer. |
| F3SF1 Refraction | 15 | Defer. |
| F3SF1 Fire Refraction | 16 | Defer. |
| F3SF1 Dynamic Alpha | 19 | Defer animation. |
| F3SF1 Window Environment Mapping | 21 | Defer. |
| F3SF1 Tree Billboard | 22 | Defer. |
| F3SF1 Multiple Textures | 24 | Defer. |
| F3SF1 Decal Single Pass | 26 | Defer. |
| F3SF1 Parallax Occlusion | 28 | Defer. |
| F3SF1 External Emittance | 29 | Use emissive/emittance. |
| F3SF1 ZBuffer Test | 31 | Depth test on. |
| F3SF2 ZBuffer Write | 0 | Depth write on. |
| F3SF2 LOD Landscape/Building | 1, 2 | Defer LOD. |
| F3SF2 Vertex Colors | 5 | Use vertex colours. |
| F3SF2 Vertex Lighting | 10 | Prefer unlit/vertex-lit. |
| F3SF2 Wireframe | 16 | Ignore. |
| F3SF2 Premult Alpha | 19 | Premultiply before blending. |
| F3SF2 Skip Normal Maps | 20 | Do not sample a normal map. |
| F3SF2 Alpha Decal | 21 | Defer. |

Anything not listed is either unknown or irrelevant to a static, lit/unlit exterior mesh and should be preserved in the material record for later work rather than acted on.

### Alpha, stencil, culling, shade, depth

- `NiAlphaProperty`: a `u16` flags word and a `u8` threshold. Bit 0 is blending, bits 1–4 source blend, bits 5–8 destination blend, bit 9 alpha test, bits 10–12 test function, bit 13 no-sort. Map to opaque, mask or blend.
- `NiStencilProperty`: for this version a `u16` mode, a `u32` stencil ref and a `u32` mask. Draw mode sits in bits 10–11: `3` means draw both sides (double-sided), `1` counter-clockwise, `2` clockwise. Double-sided maps to no back-face culling; clockwise means the front-face winding is flipped.
- `NiCullingProperty`, `NiSpecularProperty`, `NiShadeProperty`, `NiZBufferProperty`, `NiWireframeProperty`: small flag blocks. Use culling and depth; ignore wireframe. Smooth versus hard shading changes whether authored normals or face normals are used.
- `NiZBufferProperty` overrides the shader flags when present: test/write bits and test function.

## Blocks the slice can ignore

Safe to skip by type, or by the size table when the type is unknown:

- Collision: `NiCollisionObject` and every `bhk*` block. A separate collision ticket consumes them.
- Animation and controllers: `NiTimeController` and subclasses, interpolators, keyframe data, `NiControllerSequence`.
- Skinning: `NiSkinInstance`, `NiSkinData`, `NiSkinPartition`, bone data.
- Particles: `NiParticleSystem`, `NiParticles`, emitters/modifiers.
- Lights and effects: `NiLight` subclasses, `NiDynamicEffect`, `NiTextureEffect`.
- Cameras, image-space blocks, screen elements, UI/tile blocks.
- Morph data, decal placement, furniture markers, audio hooks.
- Most extra data: strings, integers, floats, furniture, decal vectors. Keep `BSXFlags` and `BSBound` unread for now; they matter for animation and collision later.
- Groups (the stream's object-group table), unless a later streaming design needs them.

The slice should still parse the block table and skip by size. Never guess the next block's offset from the bytes just consumed.

## Conversion contract

### Intermediate representation

Keep the NIF layer independent of Bevy. A suitable contract, in outline:

- `NifScene { roots: Vec<BlockId>, nodes: Map<BlockId, NifNode>, meshes: Map<BlockId, NifMesh>, materials: Map<BlockId, NifMaterial>, textures: Map<BlockId, NifTexture> }`
- `NifNode { name, local_transform, children }`
- `NifMesh { name, positions, normals, tangents, uv0, colors, indices, material, double_sided }`
- `NifMaterial { base_color, base_texture, normal_texture, glow_texture, specular_color, emissive, glossiness, alpha, alpha_mode, unlit, vertex_colors, depth_test, depth_write, cull }`
- `NifTexture { path, filter, clamp }`

The engine layer turns this into Bevy `Transform`, `Mesh` and `StandardMaterial` (or an unlit material) without re-reading NIF.

### Axis and scale

NIF is right-handed with Z up. Bevy is right-handed with Y up. Use one fixed basis change everywhere:

```
(x, y, z)_nif -> (x, z, -y)_bevy
```

Apply it to translations and to every vertex, normal and tangent. For the rotation matrix, conjugate by the basis change (equivalently `B · R · Bᵀ` in column-vector form). The nine floats in the file are row-major; transpose if the chosen math library uses column-vector transforms. Then build a quaternion.

Pick one world unit and use it for terrain, NIF meshes and physics. Keeping one NIF unit as one world unit is the simplest consistent choice for the first slice; a metric scale can be introduced later in one place.

### Mesh conversion

1. Resolve the shape's geometry data block.
2. Read positions, normals, UVs, colours and optional tangents/bitangents.
3. If normals are missing, compute smooth normals from the triangle list.
4. Convert strips to triangles with the parity rule above.
5. Keep triangle index order. The format documents counter-clockwise as the standard face order, which matches Bevy; only flip winding if a snapshot proves culling is inverted.
6. Convert `u16` indices to `u32`.
7. Compute tangents with MikkTSpace when the normal map exists and authored tangents are absent. If authored tangents/bitangents exist, derive the handedness as `sign(dot(cross(normal, tangent), bitangent))`.
8. Copy UVs, optionally flipping V. Verify against a textured quad before baking a flip into the pipeline.
9. Recompute the AABB.
10. Emit one `Mesh` per shape block. Do not merge blocks for the slice.

### Material conversion

Resolve one effective material per shape:

1. If a `BSShaderNoLightingProperty` exists, start from its texture and mark the material unlit.
2. Otherwise, if a `BSShaderPPLightingProperty` exists, take the base map from texture-set slot 0, normal from slot 1, glow from slot 2, height from slot 3, environment from slots 4–5.
3. Otherwise, fall back to `NiTexturingProperty` maps and `NiSourceTexture` filenames.
4. Apply `NiMaterialProperty` specular/emissive/gloss/alpha values.
5. Apply `NiAlphaProperty` to choose `Opaque`, `Mask(threshold)` or `Blend`.
6. Apply `NiStencilProperty` draw mode to cull mode.
7. Apply `NiZBufferProperty` or shader flags to depth test/write.
8. Multiply by vertex colour when present.

Approximate the Gamebryo surface model with Bevy's metallic-roughness model: metallic `0`, roughness from glossiness or the gloss map's alpha, specular colour as a tint, emissive colour times multiplier and glow texture. This is an approximation, not frame parity. Record the original values on the material so a later shader can use them.

Texture paths are archive-relative. Normalise separators, resolve case-insensitively, and let the asset source (ticket #6/#10) open the DDS. Do not assume a leading `textures\` or a lower-case extension.

### Spawning

- One entity per mesh block with `Mesh` and material.
- One entity per node with a `Transform`; children parented to it.
- Spawn each footer root.
- Skip shapes whose data block is missing or empty.
- Preserve NIF names on entities for debugging.

## Edge cases

- Multiple roots. Spawn all footer roots; do not pick block 0.
- Empty geometry or zero triangles. Skip the mesh but keep the node.
- No normals, no UVs, or no vertex colours. These are all optional bits; do not read fixed-size arrays by assumption.
- Tangents present without a normal map, or a normal map without tangents. Recompute as needed.
- Normal stream length. The 16-bit flags can make the normal stream three vectors per vertex; for Fallout 3/New Vegas bit 12 means normal plus tangent plus bitangent. Gate by the Bethesda flags layout, not by the older NIF layout.
- Degenerate strip triangles. Skip them; they are common at strip joins.
- Arrays longer than 65,535 vertices. Not valid for these blocks; fail with a clear error.
- Non-uniform scale. Not supported by the format contract; assume uniform.
- Negative scale. Preserves geometry but flips winding; if accepted, re-evaluate culling.
- Double-sided meshes. `NiStencilProperty` draw-both is common for foliage, cloth and decals.
- Alpha-tested foliage without blending. Use mask mode, not blend, or sorting breaks.
- A property on an ancestor rather than the shape. Always resolve the inherited property set.
- Unknown block types. Skip with the size table; log once per type.
- Skipped/PhysX blocks. High bit set in the type index; do not try to construct them.
- Embedded texture pixels. Rare in Fallout static meshes; if `NiSourceTexture` is not external, fall back to the embedded pixel block or a checker texture.
- String-table misses. Treat as an empty name and continue; do not panic.
- Case and separator differences in texture paths. Resolve through the archive index.
- A shape with collision but no render data, or vice versa. Handle independently.

## Open questions

- Winding convention. Public format documentation calls counter-clockwise the standard face order, so start by keeping index order. A single snapshot with a known cube settles it.
- UV V direction. The format describes OpenGL-style UVs, but DDS authoring and the original renderer may already agree with Bevy. Verify with a textured quad before adding a flip.
- Exact world scale. One NIF unit equals one world unit is proposed for the first slice; confirm against terrain height units.
- Gloss/specular to metallic-roughness. Approximate; needs a visual check against the original material.
- Legacy `NiTexturingProperty` texture links. The link encoding varies across revisions; prefer the Bethesda texture set and treat this path as best-effort.
- LOD/switch child selection. Pick the active child for the slice; the correct distance-based choice is a later decision.
- Footer root order. Preserve file order; no ordering guarantee is documented.

## Sources

- NIF File Format Library (`nif.xml`, niftools project): header, footer, version table, geometry, properties, texture set and shader flag definitions.
- ReverseEngineering.wiki, "NIF (NetImmerse and Gamebryo model)" page: header field order and version/user/BS-version table.
- The original engine's retail loading behaviour, checked locally against the format's field order. No local paths or source identifiers are recorded here.
