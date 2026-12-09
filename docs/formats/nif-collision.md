# NIF collision blocks

## Overview

Static world collision is a small part of the NIF collision vocabulary. The usable chain is:

```
NiAVObject
  -> bhkCollisionObject
       -> bhkRigidBody or bhkRigidBodyT
            -> bhkShape (usually a bhkMoppBvTreeShape wrapping a packed mesh)
                 -> hkPackedNiTriStripsData / NiTriStripsData / primitive parameters
```

Everything else in the Havok block family is for actors, ragdolls, constraints, actions, triggers, or runtime bookkeeping. Those blocks can be parsed or skipped, but they do not describe the static world the player walks on.

For the first slice, treat a body as static world collision when all of these hold:

- the collision object is `bhkCollisionObject`, not `bhkPCollisionObject`, `bhkSPCollisionObject`, or `bhkBlendCollisionObject`;
- the body is a `bhkRigidBody` or `bhkRigidBodyT`;
- the body's motion system is fixed or keyframed, or its mass is zero;
- its filter layer is one of the static world layers below, and the "no collision" flag is clear.

That gives Rapier a fixed body plus one or more trimesh, convex, or primitive colliders. The player is a separate kinematic capsule. MOPP data is thrown away and the triangle mesh is rebuilt as a Rapier trimesh.

## Which blocks describe static world collision

### Attachment chain

`NiAVObject` owns a collision object reference. The collision object points back at the scene object and forward to the body:

- `bhkCollisionObject` — the normal Bethesda collision object. This is the one used by static world meshes, movable props, and simple placed objects.
- `bhkNiCollisionObject` — the common base. It supplies the target object, the collision-object flags, and the body reference.
- `bhkRigidBody` — the body used by static world objects and ordinary movable objects.
- `bhkRigidBodyT` — a body whose local translation and rotation are meaningful. The `T` variant is what lets a collision body sit at an offset from its scene node.
- `bhkEntity` / `bhkWorldObject` — bases that carry the shape reference and the collision filter.

The block names for the non-static variants are significant:

- `bhkPCollisionObject` and `bhkSPCollisionObject` hold phantoms, not rigid bodies. They are used for triggers, regions, and interaction volumes, not for walking surfaces.
- `bhkBlendCollisionObject` is for skeletons and blended actor collision. It does not describe static world geometry.
- `bhkAabbPhantom`, `bhkSimpleShapePhantom`, and `bhkCachingShapePhantom` are phantom bodies. They report overlap but do not block movement.

### Shape blocks

The body points at one shape. Shapes are a small recursive tree; the useful static-world cases are:

| Block | Role | Slice handling |
| --- | --- | --- |
| `bhkMoppBvTreeShape` | Acceleration wrapper around a shape collection | Unwrap; ignore the MOPP code and rebuild the BVH in Rapier |
| `bhkPackedNiTriStripsShape` | Packed triangle soup, usually the main static mesh | Convert to a trimesh |
| `bhkNiTriStripsShape` | Triangle-strip mesh from `NiTriStripsData` | Convert strips to a triangle list |
| `bhkListShape` | Compound of arbitrary sub-shapes | Flatten into compound colliders |
| `bhkConvexListShape` | Compound of convex sub-shapes | Flatten into convex colliders |
| `bhkTransformShape` | One child shape with its own 4x4 transform | Apply the transform, recurse |
| `bhkConvexTransformShape` | Convex child with its own 4x4 transform | Apply the transform, recurse |
| `bhkBoxShape` | Box with half extents | Cuboid |
| `bhkSphereShape` | Sphere | Ball |
| `bhkCapsuleShape` | Capsule with two axis points and radii | Capsule |
| `bhkCylinderShape` | Cylinder with two axis points and radius | Cylinder or convex hull |
| `bhkConvexVerticesShape` | Convex hull from vertices and separating planes | Convex hull from the vertices; the planes are derived data |
| `bhkMultiSphereShape` | Several spheres | Compound of balls; rare |
| `bhkTriangleShape` | One triangle | Trimesh or skip |
| `bhkPlaneShape` / `bhkHeightFieldShape` | Plane or height field | Unused in practice for Fallout: New Vegas static meshes; defer |

Most outdoor static meshes arrive as `bhkMoppBvTreeShape -> bhkPackedNiTriStripsShape -> hkPackedNiTriStripsData`. Simpler props may be a box, sphere, capsule, or convex hull, sometimes wrapped in a list or transform shape. Interior set pieces often use packed meshes or list shapes.

### Filters, layers, and materials

Every body and every sub-shape carries a Havok filter. The filter is a 32-bit value with three useful fields:

- bits 0–6: collision layer (the engine masks the layer byte with `0x7f`);
- bits 8–12: part number, used for actor hit locations;
- bits 16–31: collision group.

The second byte also carries flags:

- bit 13: MOPP scaled;
- bit 14: no collision;
- bit 15: linked group.

A practical decoder is:

```text
layer  = value & 0x7f
part   = (value >> 8) & 0x1f
group  = (value >> 16) & 0xffff
```

The filter exists twice on a rigid body: once on the world object and once in the rigid-body creation info. The two should agree; treat the world-object filter as the runtime authority and log a mismatch.

The Fallout 3/New Vegas layer values that matter for static walking are:

| Layer | Name | Slice handling |
| --- | --- | --- |
| 1 | Static | Include |
| 2 | AnimStatic | Include as fixed for the slice; make kinematic later if it moves |
| 3 | Transparent | Include; this is usually collision-only geometry |
| 4 | Clutter | Include only when the body is fixed; movable clutter needs real physics |
| 9 | Trees | Include |
| 10 | Props | Include only when the body is fixed |
| 13 | Terrain | Include when it is a NIF body; landscape itself comes from LAND records |
| 14 | Trap | Include when the body is fixed |
| 17 | Ground | Include; the original engine treats this as the landscape material layer |
| 26 | TransparentSmall | Include when fixed |
| 27 | InvisibleWall | Include |
| 28 | TransparentSmallAnim | Include when fixed |

These layers are not walking surfaces and should be excluded from the player's collision mask:

| Layers | Reason |
| --- | --- |
| 5–8 | Weapons, projectiles, spells, and bipeds |
| 11 | Water |
| 12 | Triggers |
| 15 | NonCollidable |
| 16, 24 | Cloud trap and gas trap volumes |
| 18 | Portals |
| 19–20 | Debris |
| 21–23 | Acoustic spaces and actor/projectile zones |
| 25 | Shell casings |
| 29–31 | Dead bipeds, character controller, and avoid boxes |
| 33–43 | Camera, door detection, pick, line-of-sight, path, and custom query layers |

Layer 32 (`Collisionbox`) needs a data check before it is enabled. It may be an actor or camera helper rather than a world surface, so leave it out of the first slice.

Materials are a separate axis from blocking. `HavokMaterial` is a material identifier used for footstep sounds, impact effects, and friction selection. The body also stores friction and restitution. For the first slice, blocking can use the body friction/restitution or a global default; per-shape material can be retained for later surface behaviour.

## How shapes and transforms are encoded

### Transforms

NIF scene nodes use `NiTransform`: a 3×3 rotation, a translation, and a uniform scale. Collision shapes add three more transform sources:

1. the scene-node world transform, accumulated from the reference placement and the node hierarchy;
2. the body-local transform, only for `bhkRigidBodyT`;
3. the shape-local transform from `bhkTransformShape` or `bhkConvexTransformShape`.

The composition is:

```text
collider_world = node_world * body_local_T * shape_local
```

`bhkRigidBodyT` stores a local translation and rotation relative to its scene node. The original engine rotates the local translation by the node rotation, adds it to the node position, and composes the rotations parent-first. A plain `bhkRigidBody` has the same fields in the file, but its translation and rotation are not enabled. Using them for a plain body applies the offset twice.

Shape-local transforms are full 4×4 matrices. Extract the affine part, compose it after the body transform, and recurse for nested transform shapes.

### Geometry

`bhkPackedNiTriStripsShape` points at `hkPackedNiTriStripsData`. Despite the name, the payload is a triangle soup:

- a triangle array with three vertex indices per triangle;
- a vertex array;
- a `Compressed` flag and, if set, compressed vertices;
- a sub-shape array, where each sub-shape has its own filter, vertex count, and material.

The packed shape itself also stores a radius, a scale vector, and duplicate radius/scale fields. Use the first copy and warn if the duplicates disagree. The radius is a convex-shell padding around the surface, not a scale factor; it can be ignored for the first walkable slice or used as a small collision margin.

`bhkNiTriStripsShape` points at one or more `NiTriStripsData` blocks. Those store vertices and triangle strips, not a plain triangle list, so the parser has to expand the strips. It carries a material, a radius, a scale vector, and a filter per strip-data block. The material does not appear to affect blocking in the original engine, but the filter does.

The remaining primitive shapes are direct:

- box: half extents;
- sphere: radius;
- capsule: two axis points plus radii;
- cylinder: two axis points plus radius;
- convex vertices: points plus outward half-space planes; build a hull from the points and ignore the planes;
- multi-sphere: sphere list with bounds.

### Scale

Scale appears in three places and they are not interchangeable:

- the scene-node `NiTransform` scale applies to the whole hierarchy;
- the shape's scale vector applies to that shape's vertices;
- the shape's radius is a padding value, not a scale.

For the first slice, support uniform positive scale. Reject or warn on non-uniform scale, negative scale, or zero scale rather than silently producing a bad collider.

## What maps cleanly to a character controller

### Static world

For each qualifying body, create a Rapier fixed rigid body with one or more colliders:

- packed triangle data → trimesh collider;
- strip data → trimesh collider after strip expansion;
- convex vertices → convex-hull collider;
- box, sphere, capsule, cylinder → matching Rapier primitive;
- list and transform shapes → compound colliders with local transforms.

The body has zero mass. Gravity, damping, velocity, and inertia from the NIF are irrelevant for a fixed body. The transform that matters is the composed scene/body/shape transform described above.

MOPP data should not be decoded for the first slice. Rapier builds its own BVH for a trimesh; the serialized MOPP tree is Havok-specific and quantized against a particular shape and scale.

### Player

Use a kinematic capsule and Rapier's character controller, not a dynamic rigid body. The controller needs:

- a capsule sized to the player;
- a fixed physics tick;
- autostep and snap-to-ground;
- a maximum climb angle and a minimum slide angle;
- a small skin/offset so the capsule does not jitter on triangle edges;
- upward gravity and vertical velocity handled by the controller.

The character controller moves the capsule against the static world and terrain. It should use a query filter that includes only world colliders plus terrain, excludes the player's own collider, and excludes triggers, water, and query-only layers.

### Collision filtering

Rapier interaction groups map naturally to the Havok filter:

- membership group = the Havok layer (or a small remapped set);
- filter mask = the layers that can block the player.

A simpler first-slice scheme is a `WORLD` group and a `PLAYER` group. World colliders are members of `WORLD`; the player is a member of `PLAYER` and filters against `WORLD`. Keep the original layer value on the collider so a later actor/trigger pass can refine the masks without reparsing the NIF.

The group and part fields are not needed for static walking. They matter for actor hit locations, triggers, and gameplay queries.

### Terrain

NIF collision only covers placed objects. Exterior landscape collision comes from LAND heightmap data, not from these collision blocks. The character controller must be tested against both the NIF static world and the terrain heightfield.

### Units and coordinates

Collision data is in the same NIF coordinate frame as render geometry, but the rigid-body offsets and shape dimensions are stored in Havok units. Render geometry is authored in game units. Apply the 7 game-units-per-Havok-unit scale when building colliders, then use the shared axis seam; do not add a collision-only axis swap.

Example: a fence whose render bounds are about 265 × 147 game units has collision bounds of about 36 × 21 Havok units, which become 252 × 147 game units after the scale. Body translations follow the same rule: a stored offset of one Havok unit is seven game units.

## What to ignore

For static world collision, skip or parse-and-discard:

- `bhkPCollisionObject`, `bhkSPCollisionObject`, and all phantom bodies;
- `bhkBlendCollisionObject` and blended actor collision;
- all `bhk*Constraint` blocks and all `bhk*Action` blocks;
- ragdoll data, pose arrays, and blend controllers;
- dynamic bodies and movable clutter, unless the slice explicitly wants physics props;
- MOPP code, MOPP origin, and MOPP quantization data;
- body linear/angular velocity, inertia tensor, damping, time factor, gravity factor, deactivation, solver settings, collision response, contact callback delay, and wind flags for fixed bodies;
- triangle welding information and stored normals;
- debug display flags and collision-object update flags other than `ACTIVE`;
- collision sound and impact material data for the first slice;
- all non-blocking layers listed above.

## Required data

The parser should expose enough information that the physics layer never re-reads a NIF. A minimal export is:

- collision object: target node, flags, body kind;
- rigid body: motion system, mass, filter, friction, restitution, shape;
- shape tree: kind, local transform, scale, radius, material, filter, children;
- packed mesh: vertices, triangle indices, sub-shape filter/material ranges, compressed flag;
- strip mesh: vertices, expanded triangles, per-strip filter/material, scale;
- node world transform and the body-local transform.

At runtime, keep the original layer and material identifiers on the collider. They are cheap to store and expensive to reconstruct.

Reproducible checks that should exist:

- filter decoder: known layer/part/group values round-trip;
- transform composition: node × body T × shape matches a hand-computed matrix;
- fixture NIFs for box, sphere, capsule, convex hull, packed mesh, strip mesh, list shape, and transform shape;
- plain body versus `T` body: only `T` applies the local offset;
- packed mesh with sub-shapes: filters and materials stay attached to the right triangles;
- controller: capsule lands on a trimesh, walks up a slope below the limit, is blocked by a wall, steps up a small ledge, and ignores a phantom trigger;
- debug view: colliders draw in the same place as the rendered mesh.

## Edge cases

- `bhkRigidBody` versus `bhkRigidBodyT`: the same fields exist on both, but only `T` enables the local offset. Applying the offset to a plain body double-transforms it.
- Nested transforms: a transform shape under a list shape under a body under a moving node needs the full chain. Do not flatten a child shape without its accumulated transform.
- Scene-node scale: uniform scale is common; non-uniform scale is not safe to assume. Warn and skip or bake deliberately.
- Shape scale versus radius: scale changes the geometry; radius is a collision shell. Treating radius as scale makes objects the wrong size.
- Packed vertex compression: `hkPackedNiTriStripsData` can store compressed vertices. The format warning is real: the packed values are not guaranteed to be ordinary IEEE half-floats. Verify on sample assets before relying on it; if decoding is not ready, fail loudly rather than producing garbage geometry.
- Packed sub-shape assignment: triangles and vertices are separate arrays, while sub-shapes carry a vertex count and material. The parser must map a triangle to its sub-shape consistently; verify this against real data, because a wrong mapping silently changes surface materials and filters.
- `bhkNiTriStripsShape`: the payload is strips, not a triangle list. Strip expansion must handle degenerate and restart cases.
- Degenerate triangles: zero-area or repeated-index triangles should be dropped before building a Rapier trimesh.
- Duplicate filter copies: the body creation info and world object both carry a filter. Prefer the world object and log mismatches.
- Multiple collision objects: a node hierarchy can contain several collision objects. Walk the whole scene graph rather than reading only the root.
- Animated statics: doors and moving platforms may be layer `AnimStatic` and may actually move. Treat them as fixed for the first slice and revisit when kinematic bodies arrive.
- Large meshes: a single packed mesh can be large. Build trimeshes with a bounded chunk size or per-cell batching so a cell load does not stall.
- Instancing: the same NIF can be placed many times. Cache the parsed collision graph and instantiate transforms per reference.
- `ACTIVE` flag: a collision object with the active bit clear may be disabled. Honor it for static world objects; the other flags are update/sync hints and can be ignored.
- Linked group and no-collision flags: honor `no collision`; linked-group semantics can be deferred.
- Terrain versus NIF: do not expect landscape collision in the NIF. A missing NIF collider under an exterior cell is normal; the LAND heightfield supplies the ground.

## Open questions

- The exact compressed-vertex encoding in `hkPackedNiTriStripsData` for Fallout: New Vegas assets. The format documentation warns that compressed vertices may use a non-IEEE packing. This needs a data check before the parser claims support.
- The precise triangle-to-sub-shape mapping for packed meshes. The block stores global triangle and vertex arrays plus per-sub-shape vertex counts; the assignment rule should be validated on real assets.
- The meaning of the `bhkMoppBvTreeShape` scale/offset versus the child shape's own scale. The format documentation calls the MOPP scale a quantization factor, while some tooling describes it as a shape scale. The child shape is the safer geometry authority; verify before applying the MOPP scale to vertices.
- Whether layer 13 (`Terrain`) or layer 17 (`Ground`) is the landscape layer in every content path. The original engine's material lookup uses 17 for landscape, so 17 is the one to treat as ground.
- Whether per-shape materials on `bhkNiTriStripsShape` are used by the original engine. Public tooling notes say this material may be ignored; do not make gameplay depend on it.
- How common non-uniform scale is on placed references. The first slice should support uniform scale only and report the rest.
- Whether every static world mesh uses `bhkRigidBodyT` or whether some rely on node transforms alone. The parser and physics layer must support both.

## Sources

- NIF format documentation: `nif.xml` from the niftools/nifxml project, especially `bhkCollisionObject`, `bhkRigidBody`, `bhkRigidBodyT`, `bhkWorldObject`, `HavokFilter`, `Fallout3Layer`, the `bhk*Shape` blocks, `hkPackedNiTriStripsData`, and `hkSubPartData`.
- Public modding documentation for Fallout 3/New Vegas NIF block roles, especially the GECK wiki page on NIF block types and collision layers.
- Behaviour cross-checked against the original engine: filter field decoding, static body motion handling, local transforms on `bhkRigidBodyT`, and the decision to rebuild acceleration data instead of consuming MOPP.
