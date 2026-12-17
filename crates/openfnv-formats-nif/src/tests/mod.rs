//! Shared NIF test builders and helpers.

mod container;
mod geometry;
mod hardening;
mod hardening_collision;
mod materials;
mod nodes;
mod precipitation;
mod precipitation_fixture;
mod precipitation_models;
mod properties;
mod retail;
mod scene;
mod shapes;

use crate::{Nif, NifError};

fn push_u16(bytes: &mut Vec<u8>, value: u16) {
    bytes.extend_from_slice(&value.to_le_bytes());
}

fn push_u32(bytes: &mut Vec<u8>, value: u32) {
    bytes.extend_from_slice(&value.to_le_bytes());
}

fn push_u8_string(bytes: &mut Vec<u8>, value: &[u8]) {
    bytes.push(value.len() as u8);
    bytes.extend_from_slice(value);
}

fn push_u32_string(bytes: &mut Vec<u8>, value: &[u8]) {
    push_u32(bytes, value.len() as u32);
    bytes.extend_from_slice(value);
}

fn push_f32(bytes: &mut Vec<u8>, value: f32) {
    bytes.extend_from_slice(&value.to_le_bytes());
}

struct Spec<'a> {
    version: u32,
    endian: u8,
    user: u32,
    bs: u32,
    type_index: u16,
    root: u32,
    type_name: &'a [u8],
    body: &'a [u8],
}

impl Default for Spec<'static> {
    fn default() -> Self {
        Self {
            version: 0x1402_0007,
            endian: 1,
            user: 11,
            bs: 34,
            type_index: 0,
            root: 0,
            type_name: b"NiNode\0",
            body: &[1, 2, 3, 4],
        }
    }
}

fn build_nif(spec: Spec<'_>) -> Vec<u8> {
    let mut bytes = b"Gamebryo File Format, Version 20.2.0.7\n".to_vec();

    push_u32(&mut bytes, spec.version);
    bytes.push(spec.endian);
    push_u32(&mut bytes, spec.user);
    push_u32(&mut bytes, 1);
    push_u32(&mut bytes, spec.bs);
    push_u8_string(&mut bytes, b"a\0");
    push_u8_string(&mut bytes, b"\0");
    push_u8_string(&mut bytes, b"\0");
    push_u16(&mut bytes, 1);
    push_u32_string(&mut bytes, spec.type_name);
    push_u16(&mut bytes, spec.type_index);
    push_u32(&mut bytes, spec.body.len() as u32);
    push_u32(&mut bytes, 1);
    push_u32(&mut bytes, 16);
    push_u32_string(&mut bytes, b"Root\0");
    push_u32(&mut bytes, 0);
    bytes.extend_from_slice(spec.body);
    push_u32(&mut bytes, 1);
    push_u32(&mut bytes, spec.root);

    bytes
}

fn nif(version: u32, endian: u8, user: u32, bs: u32, type_index: u16, root: u32) -> Vec<u8> {
    build_nif(Spec {
        version,
        endian,
        user,
        bs,
        type_index,
        root,
        ..Spec::default()
    })
}

fn geometry_prefix(vertex_count: u16) -> Vec<u8> {
    let mut body = Vec::new();

    push_u32(&mut body, 0);
    push_u16(&mut body, vertex_count);
    body.push(0);
    body.push(0);
    body.push(1);

    body
}

fn push_vec3(body: &mut Vec<u8>, value: [f32; 3]) {
    for part in value {
        push_f32(body, part);
    }
}

fn finish_geometry(body: &mut Vec<u8>, center: [f32; 3], radius: f32) {
    push_u16(body, 0);
    body.push(0);
    push_vec3(body, center);
    push_f32(body, radius);
    body.push(0);
    push_u16(body, 0);
    push_u32(body, u32::MAX);
}

fn push_points(body: &mut Vec<u8>, points: &[u16]) {
    body.push(1);

    for point in points {
        push_u16(body, *point);
    }
}

fn triangle_body() -> Vec<u8> {
    let mut body = geometry_prefix(3);

    for value in [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]] {
        push_vec3(&mut body, value);
    }

    finish_geometry(&mut body, [0.0, 0.0, 0.0], 1.0);
    push_u16(&mut body, 1);
    push_u32(&mut body, 3);
    push_points(&mut body, &[0, 1, 2]);
    push_u16(&mut body, 0);

    body
}

fn strips_body() -> Vec<u8> {
    let mut body = geometry_prefix(4);

    for value in [
        [0.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        [1.0, 1.0, 0.0],
    ] {
        push_vec3(&mut body, value);
    }

    finish_geometry(&mut body, [0.0, 0.0, 0.0], 2.0);
    push_u16(&mut body, 2);
    push_u16(&mut body, 1);
    push_u16(&mut body, 4);
    push_points(&mut body, &[0, 1, 2, 3]);

    body
}

fn one_block(type_name: &[u8], body: &[u8]) -> Nif {
    let bytes = build_nif(Spec {
        type_name,
        body,
        ..Spec::default()
    });

    Nif::from_bytes(bytes).expect("nif")
}

fn block(nif: &Nif, type_name: &str) -> crate::Block {
    nif.blocks()
        .iter()
        .copied()
        .find(|block| nif.block_type(*block) == Some(type_name))
        .expect("block")
}

fn object_prefix(body: &mut Vec<u8>) {
    push_u32(body, u32::MAX);
    push_u32(body, 0);
    push_u32(body, u32::MAX);
}

fn av_object_prefix_rotated(body: &mut Vec<u8>, rotation: [[f32; 3]; 3]) {
    object_prefix(body);
    push_u32(body, 0);

    for value in [0.0f32, 0.0, 0.0] {
        push_f32(body, value);
    }

    for row in rotation {
        for value in row {
            push_f32(body, value);
        }
    }

    push_f32(body, 1.0);
    push_u32(body, 0);
    push_u32(body, u32::MAX);
}

fn shape_body(data: u32) -> Vec<u8> {
    shape_body_rotated(data, [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]])
}

fn shape_body_rotated(data: u32, rotation: [[f32; 3]; 3]) -> Vec<u8> {
    let mut body = Vec::new();

    av_object_prefix_rotated(&mut body, rotation);
    push_u32(&mut body, data);
    push_u32(&mut body, u32::MAX);
    push_u32(&mut body, 0);
    push_u32(&mut body, 0);
    body.push(0);

    body
}

fn multi_nif(types: &[&[u8]], indices: &[u16], bodies: &[&[u8]], root: u32) -> Vec<u8> {
    let mut bytes = b"Gamebryo File Format, Version 20.2.0.7\n".to_vec();

    push_u32(&mut bytes, 0x1402_0007);
    bytes.push(1);
    push_u32(&mut bytes, 11);
    push_u32(&mut bytes, bodies.len() as u32);
    push_u32(&mut bytes, 34);
    push_u8_string(&mut bytes, b"a\0");
    push_u8_string(&mut bytes, b"\0");
    push_u8_string(&mut bytes, b"\0");
    push_u16(&mut bytes, types.len() as u16);

    for name in types {
        push_u32_string(&mut bytes, name);
    }

    for index in indices {
        push_u16(&mut bytes, *index);
    }

    for body in bodies {
        push_u32(&mut bytes, body.len() as u32);
    }

    push_u32(&mut bytes, 1);
    push_u32(&mut bytes, 16);
    push_u32_string(&mut bytes, b"Root\0");
    push_u32(&mut bytes, 0);

    for body in bodies {
        bytes.extend_from_slice(body);
    }

    push_u32(&mut bytes, 1);
    push_u32(&mut bytes, root);

    bytes
}

fn shader_prefix(body: &mut Vec<u8>, environment_scale: f32) {
    object_prefix(body);
    push_u16(body, 1);
    push_u32(body, 1);
    push_u32(body, 0x100);
    push_u32(body, 0x0001_8200);
    push_f32(body, environment_scale);
}

fn shader_body() -> Vec<u8> {
    let mut body = Vec::new();

    shader_prefix(&mut body, 1.0);
    push_u32(&mut body, 3);
    push_u32(&mut body, u32::MAX);
    push_f32(&mut body, 0.0);
    push_u32(&mut body, 0);
    push_f32(&mut body, 4.0);
    push_f32(&mut body, 1.0);

    body
}

fn material_body() -> Vec<u8> {
    let mut body = Vec::new();

    object_prefix(&mut body);

    for value in [0.1f32, 0.2, 0.3] {
        push_f32(&mut body, value);
    }

    for value in [0.4f32, 0.5, 0.6] {
        push_f32(&mut body, value);
    }

    push_f32(&mut body, 60.0);
    push_f32(&mut body, 0.5);
    push_f32(&mut body, 2.0);

    body
}

fn texture_set_body() -> Vec<u8> {
    let mut body = Vec::new();

    push_u32(&mut body, 2);
    push_u32_string(&mut body, b"textures\\a.dds\0");
    push_u32_string(&mut body, b"textures\\b.dds\0");

    body
}

fn node_body(child: u32) -> Vec<u8> {
    let mut body = Vec::new();

    push_u32(&mut body, 0);
    push_u32(&mut body, 0);
    push_u32(&mut body, u32::MAX);
    push_u32(&mut body, 0x0008_000e);

    for value in [1.0f32, 2.0, 3.0] {
        push_f32(&mut body, value);
    }

    for value in [1.0f32, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0] {
        push_f32(&mut body, value);
    }

    push_f32(&mut body, 2.0);
    push_u32(&mut body, 0);
    push_u32(&mut body, u32::MAX);
    push_u32(&mut body, 1);
    push_u32(&mut body, child);
    push_u32(&mut body, 0);

    body
}

/// Returns an identity 4x4 matrix for test assertions.
pub(crate) const fn identity_matrix() -> openfnv_core::TransformMatrix {
    openfnv_core::TransformMatrix::IDENTITY
}

/// Asserts that a parser rejected truncated or overflowing input as EOF.
fn assert_unexpected_eof<T>(result: crate::Result<T>) {
    assert!(matches!(result, Err(NifError::UnexpectedEof { .. })));
}
