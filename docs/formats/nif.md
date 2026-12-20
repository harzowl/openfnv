# NIF meshes

Fallout: New Vegas stores meshes as Gamebryo NIF files, usually inside BSA archives. The reader in [`openfnv-formats-nif`](../../crates/openfnv-formats-nif/) starts with the container: header, block type names, block index, string table, groups and footer roots. Typed blocks and the scene graph come later.

## Header

The file starts with an ASCII line ending in `\n`:

```text
Gamebryo File Format, Version 20.2.0.7
```

The numeric fields follow, little-endian:

| Field          | Type                | Value                                 |
| -------------- | ------------------- | ------------------------------------- |
| Version        | `u32`               | `0x14020007` (20.2.0.7)               |
| Endian flag    | `u8`                | `1` for little-endian                 |
| User version   | `u32`               | `11` for Fallout 3 and New Vegas      |
| Block count    | `u32`               | Number of blocks                      |
| Stream version | `u32`               | Accept `21` through `34`; retail `34` |
| Author         | `u8` length + bytes | Length includes the NUL               |
| Process script | same                | Skipped                               |
| Export script  | same                | Skipped                               |

The reader rejects another version, a big-endian file, another user version and a stream version outside the range.

## Collision

`Nif::collision_bodies` follows the static Havok chain: `bhkCollisionObject` (target, flags, body reference), `bhkRigidBody`/`bhkRigidBodyT` (shape reference) and `bhkConvexVerticesShape`. The convex reader skips the 24 header bytes after the surface and shell, reads the vertex count and vector4 vertices, then the normal count and 12-byte normals. Box, sphere and capsule shapes are also read.

A `bhkRigidBodyT` body carries a local translation and quaternion; a plain `bhkRigidBody` ignores them. Only active collision objects with a supported shape are returned; wrapper and list shapes follow.

## Tables

After the header:

1. A `u16` block type count, then each type name as a `u32` length and bytes.
2. One `u16` type index per block.
3. One `u32` body size per block.
4. A `u32` string count, a `u32` maximum-length hint, then each string as a `u32` length and bytes.
5. A `u32` group count and one `u32` size per group.

Block bodies follow the tables in order. The type index's high bit `0x8000` marks a block the engine does not instantiate, usually a Havok block. Mask the flag before looking up the type and always use the size table to skip the body.

Block bodies contain `u32` references to other blocks; `0xFFFFFFFF` is null. `NiFixedString` values are `u32` indices into the string table, not C strings in the body.

## Scene nodes

`Nif::parse_node` reads the node types: `NiNode`, `BSFadeNode`, `BSMultiBoundNode`, `BSOrderedNode`, `BSTreeNode`, `BSLeafAnimNode`, `NiBillboardNode`, `NiSwitchNode` and `NiLODNode`. Bethesda subclasses share the `NiNode` prefix; fields after the parsed prefix are ignored.

A node body is:

1. `NiObjectNET`: name string index, extra-data references, controller reference.
2. `NiAVObject`: a 32-bit flags word, translation as three floats, rotation as nine floats in row-major order, scale, property references and a collision-object reference.
3. `NiNode`: child references and effect references.

A null reference is `0xFFFFFFFF`. String and block indices are validated. The retail `10mmammo.nif` root is a `BSFadeNode` named `44MagnumAmmoBox`, with one child and a collision-object reference.

`Nif::bound` reads the first root node's `BSBound` extra data: a name string index, the box centre and its half extents. The player skeleton carries a centre at `(0, 0, 66.22)` with half extents `(23.10, 17.64, 66.22)`, which sizes the character controller at startup.

`Nif::furniture_markers` reads `BSFurnitureMarker` extra data from scene nodes: each 16-byte entry stores a model-space position, heading in thousandths of a radian and marker kind byte.

## Geometry data

`Nif::parse_geometry_data` reads `NiTriShapeData` and `NiTriStripsData`:

1. Group ID, vertex count, keep/compress flags and the vertex-presence byte.
2. Positions, data flags, normals, then tangents and bitangents when the tangent bit is set.
3. Bound centre and radius, optional vertex colours, one UV set when bit 0 is set, consistency and the additional-data reference.
4. A triangle list or a strip list. Strips expand to triangles with the alternating parity rule and degenerate triangles are dropped.

Indices are 16-bit and every point is checked against the vertex count. The retail `10mmammo.nif` geometry block has 24 vertices, normals, tangents, bitangents and UVs, and one strip whose expanded triangles are non-degenerate.

The additional-data reference is parsed when present. `Nif::parse_additional_geometry` decodes `NiAdditionalGeometryData`: a vertex count, channel descriptions (type, bytes per vertex, total bytes, stride, data block and offset), data blocks with sub-block and data-size tables, and de-interleaved per-vertex channel bytes. Distant-land LOD files carry one float channel of per-vertex morph heights.

## Materials and textures

`Nif::parse_shader` reads `BSShaderPPLightingProperty`: the `NiObjectNET` prefix, a 16-bit property flag word, shader type, the two 32-bit shader flag words, environment scale, clamp mode, a texture-set reference, refraction strength as a raw float passed to the shader, refraction fire period as a serialized integer frame period, and the parallax maximum-passes and scale values. The second shader flag word bit 22 is `No_Transparency_Multisampling`; when set, the material keeps its alpha test instead of using transparency multisampling.

`Nif::parse_texture_set` reads `BSShaderTextureSet`: a `u32` count followed by that many length-prefixed paths. The normal six slots are diffuse, normal/gloss, glow, height/parallax, environment and environment mask.

`Nif::parse_no_lighting_property` reads `BSShaderNoLightingProperty`: the shared shader header, clamp mode and a length-prefixed texture path. `Nif::parse_texturing_property` reads the legacy `NiTexturingProperty` map slots and resolves each referenced `NiSourceTexture` path through `Nif::parse_source_texture`. A shader texture set supplies the base and normal maps first; legacy maps fill in only when neither is present.

`Nif::parse_material_property` reads `NiMaterialProperty`: specular and emissive colours, glossiness, alpha and emissive multiplier.

`Nif::parse_sky_shader` reads `SkyShaderProperty`: the `NiObjectNET` prefix, property flags, shader type, two shader flag words, environment scale, sky type word, a length-prefixed texture path and the sky property kind. Kinds 2, 3 and 5 are the atmosphere, cloud layer and star properties. The runtime colour, blend value and layer index are not serialized.

The retail `Meshes\Sky\Atmosphere.nif` carries one kind-2 mesh, `Clouds.nif` carries four kind-3 meshes in layer order and `Stars.nif` carries one kind-5 mesh.

## Precipitation models

`Nif::parse_precipitation_model` walks the footer roots, composes node translation, rotation and scale and inherits properties down the graph. It selects root particle systems (`NiParticleSystem` and `NiMeshParticleSystem`), and under a root node it selects direct particle-system children and the first particle system under each direct child node.

Each system records its exact parent `NiBillboardNode` mode: mode 0 selects camera-facing billboards; every other mode or no billboard parent selects camera-up billboards.

The system tail supplies the world-space reset flag and modifier references. The parser follows the controller chain to the first `NiPSysEmitterCtlr`; its modifier name selects the matching emitter and its birth-rate `NiFloatInterpolator` supplies the rate at time zero. Supported emitters are `NiPSysBoxEmitter`, `NiPSysSphereEmitter`, `NiPSysCylinderEmitter` and `NiPSysMeshEmitter`.

The parser keeps the first `NiPSysRotationModifier` speed, the first active planar `NiPSysGravityModifier` with zero decay and turbulence as a constant system-space acceleration, the first active `NiPSysGrowFadeModifier`, and the first `NiPSysMeshUpdateModifier` mesh. Gravity strength includes the engine's `1.6` scale and the gravity object's rotation relative to the particle system. Grow and fade times apply when their particle generation is zero. A mesh-particle system needs a `NiTriShape` with `NiTriShapeData` geometry as its template; mesh emitters accept shape or strip geometry.

Emitter and mesh transforms are converted into particle-system space, and a world-space system resets its world rotation and translation while preserving scale. That same reset transform is the system's model-space placement; other systems keep their composed node placement. The first non-empty texture path from the inherited material properties becomes the system texture. `initial_radius` is kept because it is also the billboard quad scale.

`is_snow_model` selects the rotating snow shader only when the requested model path equals `Sky\Snow.NIF`, ignoring ASCII case; weather flags and mesh names do not select snow.

## State properties

`Nif::parse_property` reads the small render-state properties:

| Block                | Fields                                   |
| -------------------- | ---------------------------------------- |
| `NiAlphaProperty`    | `u16` flags, `u8` threshold              |
| `NiStencilProperty`  | `u16` flags, `u32` reference, `u32` mask |
| `NiZBufferProperty`  | `u16` flags                              |
| `NiShadeProperty`    | `u16` flags                              |
| `NiSpecularProperty` | `u16` flags                              |

The raw flags are kept. Accessors expose the documented bits: alpha blending, source and destination blend, alpha test and function, no-sort; stencil enable and draw mode; depth test, write and function; smooth shading; specular enable. `NiCullingProperty` is not parsed yet.

## Scene building

`NiTriShape`, `NiTriStrips` and `BSSegmentedTriShape` blocks carry the shared object prefix, a geometry-data reference, a skin-instance reference and an inline material list. `Nif::parse_shape` reads them. A `BSSegmentedTriShape` block ends with a segment count and 9-byte entries holding a flags byte, a starting vertex index and a triangle count. `Nif::segments` decodes that table, validates that each segment starts where the previous run ended, and `build_scene` keeps it on the resulting `Mesh`. Distant-object blocks use it to hide the merged geometry over loaded full-detail cells one cell segment at a time.

`Nif::build_scene` follows the footer roots, composes each object's translation, rotation and scale into a column-vector world matrix, and resolves the property list from the root down. The file stores the rotation as three matrix rows that multiply the column vector; keeping them as rows matches the engine, while transposing turns rotated fan blades vertical and rotates room tiles.

A root `BSFadeNode` rotation is a bounding and coordinate marker, not a render transform; the builder keeps its translation and scale but ignores the rotation. Shapes named `EditorMarker` are editor-only and are skipped.

A shape's own property overrides an inherited one. The shader's texture-set reference is resolved into the texture paths. The result is a `Scene` of world-space `Mesh` values, each with geometry, a 4x4 transform and a resolved `Material`.

A shape without a geometry reference, an invalid block reference or nesting deeper than 64 levels fails the build.

`Nif::scene_nodes` walks the same footer-root hierarchy and returns each node's name, parent index, local matrix and bind world matrix. `Nif::parse_skin` reads `NiSkinInstance`/`BSDismemberSkinInstance` bone references and their `NiSkinData` bone transforms and per-vertex `(u16 index, f32 weight)` tables into `MeshSkin`. The runtime actor assembly uses those bind matrices and hierarchy to pose and CPU-skin placed actors.

## Keyframe animations

`openfnv-formats-kf` reads Gamebryo `.kf` files through the NIF container reader and parses the first `NiControllerSequence`. Each 29-byte controlled block records the interpolator and controller references, priority, node name, property type, controller type, controller id and interpolator id. `NiTransformInterpolator` carries a bind transform and optional `NiTransformData` key groups; `NiBSplineCompTransformInterpolator` carries spline and basis references, transform handles and compact dequantization ranges. Rotation, translation and scale keys skip the tangent bytes selected by their stored key type.

Sequence sampling accepts `Seconds` positions and returns local node transforms keyed by controlled node name. `StartLoop`/`EndLoop` text keys define the loop span when present; `sample_loop` wraps that span and `sample_clamped` holds the final pose. Missing animation channels keep the skeleton's bind-pose local component instead of replacing it with NIF sentinel values. The renderer composes sampled locals over the model hierarchy, skins body and head parts, and drives placed actors and the live appearance preview from shipped idle clips. `text_keys_between` exposes crossed event labels for future animation-note consumers.

## Footer

After the block bodies, a `u32` root count and one `u32` block index per root. The footer is the reliable scene root list; block zero is not necessarily the root.

## Limits

- Container type, block, string, group and root counts are checked against the remaining bytes before their vectors are allocated. The type count is also bounded by its 16-bit field.
- Typed block counts for node children, shape materials, texture paths, geometry vertices and points, strips and precipitation references are checked against remaining block bytes before allocation.
- Collision shape wrappers stop at 8 levels, scene and precipitation traversal stop at 64 node levels, and emitter controller chains follow at most 64 links.
- `bhkPackedNiTriStripsData` validates triangle, compressed or uncompressed vertex and sub-shape counts against the remaining block bytes before allocation. `bhkConvexVerticesShape` validates its vertex and normal counts the same way.

## Reader

```rust
use openfnv::formats::nif::Nif;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mesh = Nif::open("mesh.nif")?;

    for block in mesh.blocks() {
        let _type = mesh.block_type(*block);
        let _body = mesh.block_body(*block);
    }

    let _roots = mesh.roots();
    Ok(())
}
```

## Tests

Synthetic files cover the header fields, type and string tables, block index, skip flag, footer roots, scene nodes, shapes, triangle and strip geometry, shader, texture set, material and state blocks, scene building and transforms, precipitation controllers, box, sphere, cylinder and mesh emitters, gravity, grow/fade, templates, billboard modes, world-space resets and every rejection.

Hardening tests cover truncated table and geometry boundaries, absurd block, type, string, group and root counts, oversized node, shape, texture, geometry, packed trimesh and convex hull counts, `bhkPackedNiTriStripsData` triangle and vertex round-trips for both vertex encodings, `bhkConvexVerticesShape` round-trips and seeded byte mutations.

The env-gated real tests parse a known mesh from a locally owned `Fallout - Meshes.bsa` and the add-on rain models from a locally owned `HonestHearts - Main.bsa`, check their structures and geometry, and skip when the archives are absent. No game data is committed.
