//! Allocation, count-limit and truncation tests for the NIF container.

use crate::Nif;

use super::super::*;

const IDENTITY: [[f32; 3]; 3] = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];

fn container_prefix(block_count: u32) -> Vec<u8> {
    let mut bytes = Vec::new();
    bytes.extend_from_slice(b"Gamebryo File Format, Version 20.2.0.7\n");
    bytes.extend_from_slice(&0x1402_0007u32.to_le_bytes());
    bytes.push(1);
    bytes.extend_from_slice(&11u32.to_le_bytes());
    bytes.extend_from_slice(&block_count.to_le_bytes());
    bytes.extend_from_slice(&34u32.to_le_bytes());

    for script in [b"a\0".as_slice(), b"\0".as_slice(), b"\0".as_slice()] {
        bytes.push(script.len() as u8);
        bytes.extend_from_slice(script);
    }

    bytes
}

#[test]
fn rejects_absurd_container_counts_before_allocating() {
    let mut type_count = container_prefix(0);
    push_u16(&mut type_count, u16::MAX);
    assert_unexpected_eof(Nif::from_bytes(type_count));

    let mut block_count = container_prefix(u32::MAX);
    push_u16(&mut block_count, 0);
    assert_unexpected_eof(Nif::from_bytes(block_count));

    let mut string_count = container_prefix(0);
    push_u16(&mut string_count, 0);
    push_u32(&mut string_count, u32::MAX);
    push_u32(&mut string_count, 0);
    assert_unexpected_eof(Nif::from_bytes(string_count));

    let mut group_count = container_prefix(0);
    push_u16(&mut group_count, 0);
    push_u32(&mut group_count, 0);
    push_u32(&mut group_count, 0);
    push_u32(&mut group_count, u32::MAX);
    assert_unexpected_eof(Nif::from_bytes(group_count));

    let mut roots = nif(0x1402_0007, 1, 11, 34, 0, 0);
    let end = roots.len();
    roots[end - 8..end - 4].copy_from_slice(&u32::MAX.to_le_bytes());
    assert_unexpected_eof(Nif::from_bytes(roots));
}

#[test]
fn rejects_truncated_container_and_geometry_boundaries() {
    let base = nif(0x1402_0007, 1, 11, 34, 0, 0);

    for cut in base.len() - 8..base.len() {
        assert_unexpected_eof(Nif::from_bytes(base[..cut].to_vec()));
    }

    let mut truncated_geometry = triangle_body();
    truncated_geometry.truncate(truncated_geometry.len() - 1);

    let geometry = one_block(b"NiTriShapeData\0", &truncated_geometry);
    assert_unexpected_eof(geometry.parse_geometry_data(geometry.blocks()[0]));
}

#[test]
fn rejects_oversized_node_shape_and_texture_counts() {
    let mut node = Vec::new();
    av_object_prefix_rotated(&mut node, IDENTITY);
    push_u32(&mut node, u32::MAX);

    let node = one_block(b"NiNode\0", &node);
    assert_unexpected_eof(node.parse_node(node.blocks()[0]));

    let mut shape = Vec::new();
    av_object_prefix_rotated(&mut shape, IDENTITY);
    push_u32(&mut shape, u32::MAX);
    push_u32(&mut shape, u32::MAX);
    push_u32(&mut shape, u32::MAX);

    let shape = one_block(b"NiTriShape\0", &shape);
    assert_unexpected_eof(shape.parse_shape(shape.blocks()[0]));

    let mut textures = Vec::new();
    push_u32(&mut textures, u32::MAX);

    let textures = one_block(b"BSShaderTextureSet\0", &textures);
    assert_unexpected_eof(textures.parse_texture_set(textures.blocks()[0]));
}

#[test]
fn rejects_oversized_geometry_counts() {
    let vertices = one_block(b"NiTriShapeData\0", &geometry_prefix(u16::MAX));
    assert_unexpected_eof(vertices.parse_geometry_data(vertices.blocks()[0]));

    let mut points = geometry_prefix(3);

    for value in [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]] {
        push_vec3(&mut points, value);
    }

    finish_geometry(&mut points, [0.0, 0.0, 0.0], 1.0);
    push_u16(&mut points, 1);
    push_u32(&mut points, u32::MAX);
    points.push(1);

    let points = one_block(b"NiTriShapeData\0", &points);
    assert_unexpected_eof(points.parse_geometry_data(points.blocks()[0]));

    let mut strips = geometry_prefix(4);

    for value in [
        [0.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        [1.0, 1.0, 0.0],
    ] {
        push_vec3(&mut strips, value);
    }

    finish_geometry(&mut strips, [0.0, 0.0, 0.0], 1.0);
    push_u16(&mut strips, 2);
    push_u16(&mut strips, u16::MAX);

    let strips = one_block(b"NiTriStripsData\0", &strips);
    assert_unexpected_eof(strips.parse_geometry_data(strips.blocks()[0]));
}
