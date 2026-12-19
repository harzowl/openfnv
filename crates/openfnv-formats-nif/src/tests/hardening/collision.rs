//! Allocation, count-limit and mutation tests for NIF collision blocks.

use crate::{CollisionShape, Nif};

use super::super::*;

fn packed_shape_body(data_index: u32) -> Vec<u8> {
    let mut body = Vec::new();

    push_u32(&mut body, 0);
    push_u32(&mut body, 0);
    push_f32(&mut body, 1.0);
    push_u32(&mut body, 0);
    push_f32(&mut body, 2.0);
    body.extend_from_slice(&[0u8; 12]);
    push_f32(&mut body, 1.0);
    body.extend_from_slice(&[0u8; 16]);
    push_u32(&mut body, data_index);

    body
}

fn packed_data_body(
    triangles: &[(u16, u16, u16)],
    vertices: &[[f32; 3]],
    sub_shapes: u16,
) -> Vec<u8> {
    let mut body = Vec::new();

    push_u32(&mut body, triangles.len() as u32);

    for (a, b, c) in triangles {
        push_u16(&mut body, *a);
        push_u16(&mut body, *b);
        push_u16(&mut body, *c);
        push_u16(&mut body, 0);
    }

    push_u32(&mut body, vertices.len() as u32);
    body.push(0);

    for vertex in vertices {
        push_vec3(&mut body, *vertex);
    }

    push_u16(&mut body, sub_shapes);
    body.resize(body.len() + usize::from(sub_shapes) * 12, 0);

    body
}

fn convex_body(vertices: &[[f32; 3]], normals: &[[f32; 3]]) -> Vec<u8> {
    let mut body = Vec::new();

    push_u32(&mut body, 0);
    push_f32(&mut body, 0.0);
    body.extend_from_slice(&[0u8; 24]);
    push_u32(&mut body, vertices.len() as u32);

    for vertex in vertices {
        push_vec3(&mut body, *vertex);
        push_f32(&mut body, 0.0);
    }

    push_u32(&mut body, normals.len() as u32);

    for normal in normals {
        push_vec3(&mut body, *normal);
    }

    body
}

fn parse_packed(shape: &[u8], data: &[u8]) -> crate::Result<Option<CollisionShape>> {
    let bytes = multi_nif(
        &[b"bhkPackedNiTriStripsShape\0", b"hkPackedNiTriStripsData\0"],
        &[0, 1],
        &[shape, data],
        0,
    );
    let nif = Nif::from_bytes(bytes).expect("packed fixture");

    nif.parse_collision_shape(nif.blocks()[0])
}

#[test]
fn packed_trimesh_round_trips() {
    let shape = packed_shape_body(1);
    let data = packed_data_body(
        &[(0, 1, 2)],
        &[[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 2.0, 0.0]],
        0,
    );
    let parsed = parse_packed(&shape, &data).expect("parse").expect("shape");

    let CollisionShape::Trimesh {
        vertices,
        triangles,
    } = parsed
    else {
        panic!("expected trimesh");
    };

    assert_eq!(triangles.len(), 1);
    assert_eq!(triangles[0].first, 0);
    assert_eq!(triangles[0].second, 1);
    assert_eq!(triangles[0].third, 2);
    assert_eq!(vertices.len(), 3);
    assert_eq!(vertices[1].x, 2.0);
    assert_eq!(vertices[2].y, 4.0);
}

#[test]
fn rejects_oversized_packed_trimesh_counts() {
    let shape = packed_shape_body(1);
    let mut triangles = Vec::new();
    push_u32(&mut triangles, u32::MAX);
    assert_unexpected_eof(parse_packed(&shape, &triangles));

    for compressed in [0u8, 1u8] {
        let mut vertices = Vec::new();
        push_u32(&mut vertices, 0);
        push_u32(&mut vertices, u32::MAX);
        vertices.push(compressed);
        assert_unexpected_eof(parse_packed(&shape, &vertices));
    }

    let mut sub_shapes = packed_data_body(&[], &[], 0);
    sub_shapes.truncate(sub_shapes.len() - 2);
    push_u16(&mut sub_shapes, u16::MAX);
    assert_unexpected_eof(parse_packed(&shape, &sub_shapes));
}

#[test]
fn checks_packed_vertex_boundaries_for_both_encodings() {
    let shape = packed_shape_body(1);
    let mut uncompressed = Vec::new();
    push_u32(&mut uncompressed, 0);
    push_u32(&mut uncompressed, 3);
    uncompressed.push(0);
    uncompressed.extend_from_slice(&[0u8; 3 * 12 - 1]);
    assert_unexpected_eof(parse_packed(&shape, &uncompressed));

    let mut compressed = Vec::new();
    push_u32(&mut compressed, 0);
    push_u32(&mut compressed, 30);
    compressed.push(1);
    compressed.extend_from_slice(&[0u8; 30 * 6]);
    push_u16(&mut compressed, 0);

    let parsed = parse_packed(&shape, &compressed)
        .expect("parse")
        .expect("shape");
    assert!(matches!(parsed, CollisionShape::Trimesh { vertices, .. } if vertices.len() == 30));

    compressed.truncate(compressed.len() - 2);
    assert_unexpected_eof(parse_packed(&shape, &compressed));
}

#[test]
fn convex_hull_round_trips_and_checks_counts() {
    let vertices = [[1.0f32, 2.0, 3.0], [-1.0, 0.0, 0.5]];
    let normals = [[0.0f32, 0.0, 1.0]];
    let body = convex_body(&vertices, &normals);
    let nif = one_block(b"bhkConvexVerticesShape\0", &body);
    let parsed = nif
        .parse_collision_shape(nif.blocks()[0])
        .expect("parse")
        .expect("shape");

    let CollisionShape::ConvexHull {
        vertices: parsed_vertices,
    } = parsed
    else {
        panic!("expected convex hull");
    };

    assert_eq!(parsed_vertices.len(), 2);
    assert_eq!(parsed_vertices[0].x, 1.0);
    assert_eq!(parsed_vertices[1].z, 0.5);

    let mut huge_vertices = Vec::new();
    push_u32(&mut huge_vertices, 0);
    push_f32(&mut huge_vertices, 0.0);
    huge_vertices.extend_from_slice(&[0u8; 24]);
    push_u32(&mut huge_vertices, u32::MAX);

    let nif = one_block(b"bhkConvexVerticesShape\0", &huge_vertices);
    assert_unexpected_eof(nif.parse_collision_shape(nif.blocks()[0]));

    let mut huge_normals = convex_body(&vertices[..1], &[]);
    let len = huge_normals.len();
    huge_normals[len - 4..len].copy_from_slice(&u32::MAX.to_le_bytes());

    let nif = one_block(b"bhkConvexVerticesShape\0", &huge_normals);
    assert_unexpected_eof(nif.parse_collision_shape(nif.blocks()[0]));

    let mut truncated = convex_body(&vertices[..1], &normals);
    truncated.truncate(truncated.len() - 1);

    let nif = one_block(b"bhkConvexVerticesShape\0", &truncated);
    assert_unexpected_eof(nif.parse_collision_shape(nif.blocks()[0]));
}

fn next_mutation(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9e37_79b9_7f4a_7c15);

    let mut value = *state;
    value = (value ^ (value >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    value = (value ^ (value >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);

    value ^ (value >> 31)
}

#[test]
fn seeded_mutations_keep_nif_parsers_bounded() {
    let geometry = triangle_body();
    let textures = texture_set_body();
    let shape = packed_shape_body(3);
    let data = packed_data_body(
        &[(0, 1, 2)],
        &[[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
        0,
    );
    let base = multi_nif(
        &[
            b"NiTriShapeData\0",
            b"BSShaderTextureSet\0",
            b"bhkPackedNiTriStripsShape\0",
            b"hkPackedNiTriStripsData\0",
        ],
        &[0, 1, 2, 3],
        &[&geometry, &textures, &shape, &data],
        0,
    );
    let mut state = 0x51a7_2c3du64;

    for _ in 0..128 {
        let mut bytes = base.clone();

        for _ in 0..2 {
            let index = (next_mutation(&mut state) as usize) % bytes.len();
            let value = next_mutation(&mut state) as u8;
            bytes[index] ^= value;
        }

        if let Ok(nif) = Nif::from_bytes(bytes) {
            check_mutated_nif(&nif, base.len());
        }
    }
}

fn check_mutated_nif(nif: &Nif, base_len: usize) {
    assert!(nif.blocks().len() <= base_len);

    for &block in nif.blocks() {
        let _ = nif.parse_geometry_data(block);
        let _ = nif.parse_texture_set(block);
        let _ = nif.parse_collision_shape(block);
        let _ = nif.parse_node(block);
        let _ = nif.parse_shape(block);
        let _ = nif.parse_texturing_property(block);
        let _ = nif.parse_no_lighting_property(block);
        let _ = nif.parse_sky_shader(block);
        let _ = nif.parse_property(block);
    }
}
