//! Synthetic collision block body builders.

use super::{NifBuilder, write_floats};

/// The active collision-object flag.
const ACTIVE_FLAGS: u16 = 0x0081;
/// Bytes in `bhkWorldObjectCInfo`.
const WORLD_OBJECT_INFO_BYTES: usize = 16;
/// Bytes in `bhkEntityCInfo`.
const ENTITY_INFO_BYTES: usize = 4;
/// First unused creation-info word.
const CREATION_UNUSED_01_BYTES: usize = 4;
/// Second unused creation-info word.
const CREATION_UNUSED_02_BYTES: usize = 4;
/// Creation response, padding, and contact delay.
const CREATION_RESPONSE_BYTES: usize = 4;
/// Word before the body translation.
const CREATION_PRE_TRANSLATION_BYTES: usize = 4;
/// Movement fields that the parser ignores.
const MOVEMENT_BYTES: usize = 32;
/// Havok 4x3 inertia tensor.
const INERTIA_TENSOR_BYTES: usize = 48;
/// Center-of-mass vector4.
const CENTER_BYTES: usize = 16;
/// Creation-info trailing bytes.
const CREATION_TRAILING_BYTES: usize = 12;
/// Unused bytes on a box shape.
const BOX_UNUSED_BYTES: usize = 8;
/// Unused bytes on a capsule shape.
const CAPSULE_UNUSED_BYTES: usize = 8;
/// Unused bytes on a cylinder shape.
const CYLINDER_UNUSED_BYTES: usize = 8;
/// Trailing unused bytes on a cylinder shape.
const CYLINDER_TRAILING_BYTES: usize = 12;
/// Size of a world-object info property.
const WORLD_PROPERTY_BYTES: usize = 12;
/// Unused bytes on a transform shape.
const TRANSFORM_UNUSED_BYTES: usize = 8;
/// Unused bytes before a strip shape's grow-by value.
const STRIP_UNUSED_BYTES: usize = 20;
/// Bytes after a packed shape's user data.
const PACKED_UNUSED_BYTES: usize = 4;
/// MOPP unused prefix.
const MOPP_UNUSED_BYTES: usize = 12;
/// MOPP payload size.
const MOPP_DATA_BYTES: usize = 4;

/// A rigid-body creation fixture.
pub struct BodyFixture {
    /// Packed Havok filter.
    pub filter: u32,
    /// Body-local translation, used by `bhkRigidBodyT`.
    pub translation: [f32; 3],
    /// Havok quaternion stored as x, y, z, w.
    pub rotation: [f32; 4],
    /// Body mass.
    pub mass: f32,
    /// Body friction.
    pub friction: f32,
    /// Body restitution.
    pub restitution: f32,
    /// Havok motion-system byte.
    pub motion: u8,
}

impl Default for BodyFixture {
    fn default() -> Self {
        Self {
            filter: 1,
            translation: [0.0, 0.0, 0.0],
            rotation: [0.0, 0.0, 0.0, 1.0],
            mass: 0.0,
            friction: 0.5,
            restitution: 0.1,
            motion: 7,
        }
    }
}

/// Writes a rigid-body block body around a shape reference.
pub fn body_body(fixture: &BodyFixture, shape: u32) -> Vec<u8> {
    let mut bytes = Vec::new();
    write_u32(&mut bytes, shape);
    write_u32(&mut bytes, fixture.filter);
    bytes.extend_from_slice(&[0u8; WORLD_OBJECT_INFO_BYTES]);
    bytes.extend_from_slice(&[0u8; ENTITY_INFO_BYTES]);
    bytes.extend_from_slice(&[0u8; CREATION_UNUSED_01_BYTES]);
    write_u32(&mut bytes, fixture.filter);
    bytes.extend_from_slice(&[0u8; CREATION_UNUSED_02_BYTES]);
    bytes.extend_from_slice(&[0u8; CREATION_RESPONSE_BYTES]);
    bytes.extend_from_slice(&[0u8; CREATION_PRE_TRANSLATION_BYTES]);
    write_vec4(&mut bytes, fixture.translation, 0.0);
    write_floats(&mut bytes, &fixture.rotation);
    bytes.extend_from_slice(&[0u8; MOVEMENT_BYTES]);
    bytes.extend_from_slice(&[0u8; INERTIA_TENSOR_BYTES]);
    bytes.extend_from_slice(&[0u8; CENTER_BYTES]);
    write_f32(&mut bytes, fixture.mass);
    write_f32(&mut bytes, 0.1);
    write_f32(&mut bytes, 0.05);
    write_f32(&mut bytes, fixture.friction);
    write_f32(&mut bytes, fixture.restitution);
    write_f32(&mut bytes, 104.4);
    write_f32(&mut bytes, 31.57);
    write_f32(&mut bytes, 0.15);
    bytes.push(fixture.motion);
    bytes.extend_from_slice(&[0u8; 3]);
    bytes.extend_from_slice(&[0u8; CREATION_TRAILING_BYTES]);
    write_u32(&mut bytes, 0);
    write_u32(&mut bytes, 0);

    bytes
}

/// Adds a `bhkCollisionObject` and returns its block index.
pub fn add_collision_object(builder: &mut NifBuilder, target: u32, body: u32) -> u32 {
    builder.add(
        "bhkCollisionObject",
        collision_object_body(target, ACTIVE_FLAGS, body),
    )
}

/// Adds an inactive `bhkCollisionObject`.
pub fn add_inactive_collision_object(builder: &mut NifBuilder, target: u32, body: u32) -> u32 {
    builder.add("bhkCollisionObject", collision_object_body(target, 0, body))
}

/// Adds a phantom collision object.
pub fn add_phantom_object(
    builder: &mut NifBuilder,
    type_name: &str,
    target: u32,
    body: u32,
) -> u32 {
    builder.add(type_name, collision_object_body(target, ACTIVE_FLAGS, body))
}

/// Builds a collision-object body.
fn collision_object_body(target: u32, flags: u16, body: u32) -> Vec<u8> {
    let mut bytes = Vec::new();
    write_u32(&mut bytes, target);
    bytes.extend_from_slice(&flags.to_le_bytes());
    write_u32(&mut bytes, body);

    bytes
}

/// Starts a convex shape with its material and shell radius.
fn convex_prefix() -> Vec<u8> {
    let mut bytes = Vec::new();
    write_u32(&mut bytes, 7);
    write_f32(&mut bytes, 0.05);

    bytes
}

/// Starts a list shape with its child references.
fn list_prefix(children: &[u32]) -> Vec<u8> {
    let mut bytes = Vec::new();
    write_children(&mut bytes, children);
    write_u32(&mut bytes, 7);

    bytes
}

/// Builds a box shape with half extents.
pub fn box_shape_body(half_extents: [f32; 3]) -> Vec<u8> {
    let mut bytes = convex_prefix();
    bytes.extend_from_slice(&[0u8; BOX_UNUSED_BYTES]);
    write_vec3(&mut bytes, half_extents);
    write_f32(&mut bytes, 0.0);

    bytes
}

/// Builds a sphere shape.
pub fn sphere_shape_body(radius: f32) -> Vec<u8> {
    let mut bytes = Vec::new();
    write_u32(&mut bytes, 7);
    write_f32(&mut bytes, radius);

    bytes
}

/// Builds a capsule shape.
pub fn capsule_shape_body(first: [f32; 3], second: [f32; 3], radius: f32) -> Vec<u8> {
    let mut bytes = convex_prefix();
    bytes.extend_from_slice(&[0u8; CAPSULE_UNUSED_BYTES]);
    write_vec3(&mut bytes, first);
    write_f32(&mut bytes, radius);
    write_vec3(&mut bytes, second);
    write_f32(&mut bytes, radius);

    bytes
}

/// Builds a cylinder shape.
pub fn cylinder_shape_body(start: [f32; 3], end: [f32; 3], radius: f32) -> Vec<u8> {
    let mut bytes = convex_prefix();
    bytes.extend_from_slice(&[0u8; CYLINDER_UNUSED_BYTES]);
    write_vec4(&mut bytes, start, 0.0);
    write_vec4(&mut bytes, end, 0.0);
    write_f32(&mut bytes, radius);
    bytes.extend_from_slice(&[0u8; CYLINDER_TRAILING_BYTES]);

    bytes
}

/// Builds a convex-vertices shape.
pub fn convex_vertices_body(vertices: &[[f32; 3]]) -> Vec<u8> {
    let mut bytes = convex_prefix();
    bytes.extend_from_slice(&[0u8; WORLD_PROPERTY_BYTES * 2]);
    write_u32(&mut bytes, vertices.len() as u32);

    for vertex in vertices {
        write_vec4(&mut bytes, *vertex, 0.0);
    }

    write_u32(&mut bytes, 0);

    bytes
}

/// Builds a transform shape around a child.
pub fn transform_shape_body(shape: u32, translation: [f32; 3]) -> Vec<u8> {
    let mut bytes = Vec::new();
    write_u32(&mut bytes, shape);
    write_u32(&mut bytes, 7);
    write_f32(&mut bytes, 0.05);
    bytes.extend_from_slice(&[0u8; TRANSFORM_UNUSED_BYTES]);
    write_matrix44(&mut bytes, translation);

    bytes
}

/// Builds a list shape containing child shapes.
pub fn list_shape_body(children: &[u32]) -> Vec<u8> {
    let mut bytes = list_prefix(children);
    bytes.extend_from_slice(&[0u8; WORLD_PROPERTY_BYTES * 2]);
    write_u32(&mut bytes, 0);

    bytes
}

/// Builds a convex-list shape containing child shapes.
pub fn convex_list_shape_body(children: &[u32]) -> Vec<u8> {
    let mut bytes = list_prefix(children);
    write_f32(&mut bytes, 0.05);
    write_u32(&mut bytes, 0);
    write_f32(&mut bytes, 0.0);
    bytes.extend_from_slice(&[0u8; WORLD_PROPERTY_BYTES]);
    bytes.push(0);
    write_f32(&mut bytes, 0.0);

    bytes
}

/// Builds a packed triangle-soup shape.
pub fn packed_shape_body(data: u32, scale: [f32; 3]) -> Vec<u8> {
    let mut bytes = Vec::new();
    write_u32(&mut bytes, 0);
    bytes.extend_from_slice(&[0u8; PACKED_UNUSED_BYTES]);
    write_f32(&mut bytes, 0.1);
    bytes.extend_from_slice(&[0u8; PACKED_UNUSED_BYTES]);
    write_vec4(&mut bytes, scale, 0.0);
    write_f32(&mut bytes, 0.1);
    write_vec4(&mut bytes, scale, 0.0);
    write_u32(&mut bytes, data);

    bytes
}

/// Builds `hkPackedNiTriStripsData` with uncompressed vertices.
pub fn packed_data_body(vertices: &[[f32; 3]], triangles: &[[u16; 3]]) -> Vec<u8> {
    let mut bytes = Vec::new();
    write_u32(&mut bytes, triangles.len() as u32);

    for triangle in triangles {
        for index in triangle {
            bytes.extend_from_slice(&index.to_le_bytes());
        }
        bytes.extend_from_slice(&0u16.to_le_bytes());
    }

    write_u32(&mut bytes, vertices.len() as u32);
    bytes.push(0);

    for vertex in vertices {
        write_floats(&mut bytes, vertex);
    }

    bytes.extend_from_slice(&0u16.to_le_bytes());

    bytes
}

/// Builds a MOPP tree around a child shape.
pub fn mopp_body(shape: u32) -> Vec<u8> {
    let mut bytes = Vec::new();
    write_u32(&mut bytes, shape);
    bytes.extend_from_slice(&[0u8; MOPP_UNUSED_BYTES]);
    write_f32(&mut bytes, 1.0);
    write_u32(&mut bytes, MOPP_DATA_BYTES as u32);
    write_vec4(&mut bytes, [0.0, 0.0, 0.0], 1.0);
    bytes.extend_from_slice(&[0u8; MOPP_DATA_BYTES]);

    bytes
}

/// Builds a strip shape that references existing strip-data blocks.
pub fn strip_shape_body(data_blocks: &[u32], filters: &[u32]) -> Vec<u8> {
    let mut bytes = Vec::new();
    write_u32(&mut bytes, 7);
    write_f32(&mut bytes, 0.1);
    bytes.extend_from_slice(&[0u8; STRIP_UNUSED_BYTES]);
    write_u32(&mut bytes, 1);
    write_vec4(&mut bytes, [1.0, 1.0, 1.0], 0.0);
    write_u32(&mut bytes, data_blocks.len() as u32);

    for data in data_blocks {
        write_u32(&mut bytes, *data);
    }

    write_u32(&mut bytes, filters.len() as u32);
    for filter in filters {
        write_u32(&mut bytes, *filter);
    }

    bytes
}

/// Writes an identity matrix with a translation.
fn write_matrix44(bytes: &mut Vec<u8>, translation: [f32; 3]) {
    write_floats(bytes, &[1.0, 0.0, 0.0, 0.0]);
    write_floats(bytes, &[0.0, 1.0, 0.0, 0.0]);
    write_floats(bytes, &[0.0, 0.0, 1.0, 0.0]);
    write_floats(
        bytes,
        &[translation[0], translation[1], translation[2], 1.0],
    );
}

/// Writes a vector4.
fn write_vec4(bytes: &mut Vec<u8>, vector: [f32; 3], w: f32) {
    write_floats(bytes, &[vector[0], vector[1], vector[2], w]);
}

/// Writes a vector3.
fn write_vec3(bytes: &mut Vec<u8>, vector: [f32; 3]) {
    write_floats(bytes, &vector);
}

/// Writes a child reference list.
fn write_children(bytes: &mut Vec<u8>, children: &[u32]) {
    write_u32(bytes, children.len() as u32);

    for child in children {
        write_u32(bytes, *child);
    }
}

/// Writes a little-endian `u32`.
fn write_u32(bytes: &mut Vec<u8>, value: u32) {
    bytes.extend_from_slice(&value.to_le_bytes());
}

/// Writes a little-endian `f32`.
fn write_f32(bytes: &mut Vec<u8>, value: f32) {
    bytes.extend_from_slice(&value.to_le_bytes());
}
