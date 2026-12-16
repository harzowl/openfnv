//! Terrain mesh tests.

use openfnv_core::{Position, Rgba, TextureCoordinate};

#[test]
fn builds_four_terrain_quadrants() {
    let landscape = terrain_landscape();
    let meshes = crate::terrain_meshes(&landscape, 2, 3);

    assert_eq!(meshes.len(), 4);
    assert_eq!(meshes[0].quadrant, openfnv_data::Quadrant::BottomLeft);
    assert_eq!(meshes[3].quadrant, openfnv_data::Quadrant::TopRight);

    for mesh in &meshes {
        assert_eq!(mesh.vertices.len(), 289);
        assert_eq!(mesh.indices.len(), 1536);
    }

    assert_eq!(
        meshes[0].vertices[0].position,
        Position::new(2.0 * 4096.0, 3.0 * 4096.0, 800.0)
    );
    assert_eq!(
        meshes[0].vertices[288].position,
        Position::new(2.0 * 4096.0 + 2048.0, 3.0 * 4096.0 + 2048.0, 800.0)
    );
    assert_eq!(
        meshes[3].vertices[0].position,
        Position::new(2.0 * 4096.0 + 2048.0, 3.0 * 4096.0 + 2048.0, 800.0)
    );
    assert_eq!(meshes[2].base_texture.map(|id| id.raw()), Some(0x4321));
    assert_eq!(meshes[0].vertices[0].uv, TextureCoordinate::new(0.0, 0.0));
    assert_eq!(meshes[0].vertices[16].uv, TextureCoordinate::new(8.0, 0.0));
    assert_eq!(meshes[3].vertices[0].uv, TextureCoordinate::new(8.0, 8.0));
    assert_eq!(meshes[0].vertices[0].color, Rgba::new(0.0, 0.0, 0.0, 1.0));
    assert_eq!(&meshes[0].indices[..6], &[0, 1, 17, 1, 18, 17]);
}

#[test]
fn terrain_triangles_face_up() {
    let landscape = terrain_landscape();
    let mesh = &crate::terrain_meshes(&landscape, 0, 0)[0];
    let first = mesh.vertices[0].position;
    let second = mesh.vertices[1].position;
    let third = mesh.vertices[17].position;
    let edge_a = Position::new(second.x - first.x, second.y - first.y, second.z - first.z);
    let edge_b = Position::new(third.x - first.x, third.y - first.y, third.z - first.z);
    let normal_z = edge_a.x * edge_b.y - edge_a.y * edge_b.x;

    assert!(normal_z > 0.0);
}

#[test]
fn a_landscape_without_heights_has_no_meshes() {
    assert!(crate::terrain_meshes(&openfnv_data::Landscape::default(), 0, 0).is_empty());
}

fn terrain_landscape() -> openfnv_data::Landscape {
    let mut heights = Vec::new();
    heights.extend_from_slice(&100.0f32.to_le_bytes());
    heights.extend_from_slice(&[0u8; 1089]);
    heights.extend_from_slice(&[0, 0, 0]);

    let base = [0x21u8, 0x43, 0, 0, 2, 9, 0xff, 0xff];

    openfnv_data::Landscape::decode([
        (
            openfnv_formats_esm::Signature::new(*b"VHGT"),
            heights.as_slice(),
        ),
        (
            openfnv_formats_esm::Signature::new(*b"VCLR"),
            vec![0u8; 3267].as_slice(),
        ),
        (
            openfnv_formats_esm::Signature::new(*b"BTXT"),
            base.as_slice(),
        ),
    ])
    .expect("landscape")
}
