//! Terrain mesh and landscape layer blending tests.

use std::collections::BTreeMap;

use openfnv_core::{Direction, FormId, Position, Rgba, TextureCoordinate};
use openfnv_data::{Landscape, Quadrant};
use openfnv_formats_esm::Signature;

use crate::{RenderMaterial, Vertex};

/// Minimal landscape mesh tests fixtures.
type BaseSpec = (u32, Quadrant);

/// Vertex weight entry.
type WeightSpec = (u16, f32);

/// Alpha layer test fixture.
type AlphaSpec<'a> = (u32, Quadrant, u8, &'a [WeightSpec]);

/// Builds a landscape with heights, colours and the supplied layer records.
fn layered_landscape(bases: &[BaseSpec], alphas: &[AlphaSpec<'_>]) -> Landscape {
    let mut fields: Vec<(Signature, Vec<u8>)> = Vec::new();
    fields.push((Signature::new(b'V', b'H', b'G', b'T'), height_payload()));
    fields.push((Signature::new(b'V', b'C', b'L', b'R'), vec![0u8; 3267]));

    for (texture, quadrant) in bases {
        fields.push((
            Signature::new(b'B', b'T', b'X', b'T'),
            base_payload(*texture, *quadrant),
        ));
    }

    for (texture, quadrant, layer, weights) in alphas {
        fields.push((
            Signature::new(b'A', b'T', b'X', b'T'),
            alpha_payload(*texture, *quadrant, *layer),
        ));
        fields.push((
            Signature::new(b'V', b'T', b'X', b'T'),
            weight_payload(weights),
        ));
    }

    Landscape::decode(
        fields
            .iter()
            .map(|(signature, data)| openfnv_data::RecordField::new(*signature, data.as_slice())),
    )
    .expect("landscape")
}

/// Builds a height payload with base height 100 and flat deltas.
fn height_payload() -> Vec<u8> {
    let mut heights = Vec::new();
    heights.extend_from_slice(&100.0f32.to_le_bytes());
    heights.extend_from_slice(&[0u8; 1089]);
    heights.extend_from_slice(&[0, 0, 0]);

    heights
}

/// Builds one eight-byte `BTXT` payload.
fn base_payload(texture: u32, quadrant: Quadrant) -> Vec<u8> {
    let mut data = texture.to_le_bytes().to_vec();
    data.extend_from_slice(&[quadrant.index(), 8, 0xff, 0xff]);

    data
}

/// Builds one eight-byte `ATXT` payload.
fn alpha_payload(texture: u32, quadrant: Quadrant, layer: u8) -> Vec<u8> {
    let mut data = texture.to_le_bytes().to_vec();
    data.extend_from_slice(&[quadrant.index(), 9, layer, 0]);

    data
}

/// Builds one `VTXT` payload from sparse vertex weights.
fn weight_payload(weights: &[(u16, f32)]) -> Vec<u8> {
    let mut data = Vec::with_capacity(weights.len() * 8);

    for (vertex, opacity) in weights {
        data.extend_from_slice(&vertex.to_le_bytes());
        data.extend_from_slice(&0u16.to_le_bytes());
        data.extend_from_slice(&opacity.to_le_bytes());
    }

    data
}

/// Returns a unique texture path for a test texture form.
fn texture_paths(ids: &[u32]) -> BTreeMap<FormId, String> {
    ids.iter()
        .map(|raw| {
            (
                FormId::from_raw(*raw),
                format!("textures\\terrain_{raw:08x}.dds"),
            )
        })
        .collect()
}

#[test]
fn builds_four_terrain_quadrants() {
    let landscape = terrain_landscape();
    let meshes = crate::terrain::TerrainMesh::for_landscape(&landscape, 2, 3);

    assert_eq!(meshes.len(), 4);
    assert_eq!(meshes[0].quadrant, Quadrant::BottomLeft);
    assert_eq!(meshes[3].quadrant, Quadrant::TopRight);

    for mesh in &meshes {
        assert_eq!(mesh.vertices.len(), 289);
        assert_eq!(mesh.indices.len(), 1536);
        assert_eq!(mesh.weights.len(), mesh.vertices.len() * mesh.layers.len());

        for vertex in 0..mesh.vertices.len() {
            let sum: f32 = (0..mesh.layers.len())
                .filter_map(|layer| mesh.weight(vertex, layer))
                .sum();

            assert!((sum - 1.0).abs() < 1.0e-4, "{sum}");
        }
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
    assert_eq!(meshes[2].layers.first().map(|id| id.raw()), Some(0x4321));
    assert_eq!(meshes[0].vertices[0].uv, TextureCoordinate::new(0.0, 0.0));
    assert_eq!(meshes[0].vertices[16].uv, TextureCoordinate::new(8.0, 0.0));
    assert_eq!(meshes[3].vertices[0].uv, TextureCoordinate::new(8.0, 8.0));
    assert_eq!(meshes[0].vertices[0].color, Rgba::new(0.0, 0.0, 0.0, 1.0));
    assert_eq!(&meshes[0].indices[..6], &[0, 1, 17, 1, 18, 17]);
}

#[test]
fn terrain_triangles_face_up() {
    let landscape = terrain_landscape();
    let mesh = &crate::terrain::TerrainMesh::for_landscape(&landscape, 0, 0)[0];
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
    assert!(crate::terrain::TerrainMesh::for_landscape(&Landscape::default(), 0, 0).is_empty());
}

#[test]
fn merges_duplicate_texture_paths_and_drops_base_alpha_layers() {
    let landscape = layered_landscape(
        &[(0x10, Quadrant::BottomLeft)],
        &[
            (0x11, Quadrant::BottomLeft, 0, &[(0, 0.25), (1, 0.7)]),
            (0x12, Quadrant::BottomLeft, 1, &[(0, 0.25), (1, 0.6)]),
            (0x13, Quadrant::BottomLeft, 2, &[(0, 0.4), (1, 0.4)]),
        ],
    );
    let paths = BTreeMap::from([
        (FormId::from_raw(0x10), "textures\\base.dds".to_string()),
        (
            FormId::from_raw(0x11),
            "Textures\\Duplicate.DDS".to_string(),
        ),
        (
            FormId::from_raw(0x12),
            "textures\\duplicate.dds".to_string(),
        ),
        (FormId::from_raw(0x13), "textures\\base.dds".to_string()),
    ]);
    let meshes =
        crate::terrain::TerrainMesh::for_landscape_resolved(&landscape, 0, 0, &paths, None);
    let mesh = &meshes[0];

    assert_eq!(
        mesh.layers.iter().map(|id| id.raw()).collect::<Vec<_>>(),
        vec![0x10, 0x11]
    );
    assert_eq!(mesh.weight(0, 0), Some(0.5));
    assert_eq!(mesh.weight(0, 1), Some(0.5));
    assert_eq!(mesh.weight(1, 0), Some(0.0));
    assert_eq!(mesh.weight(1, 1), Some(1.0));
}

#[test]
fn shared_cell_edges_sample_the_southwest_owner() {
    let west = west_landscape();
    let east = east_landscape();
    let south = south_landscape();
    let paths = texture_paths(&[
        0x20, 0x21, 0x22, 0x23, 0x24, 0x25, 0x30, 0x31, 0x32, 0x33, 0x34, 0x35, 0x40, 0x41, 0x42,
        0x43, 0x44,
    ]);
    let west_boundary = west_boundary_snapshot(&south);
    let east_boundary = east_boundary_snapshot(&west, &south);
    let west_meshes = crate::terrain::TerrainMesh::for_landscape_resolved(
        &west,
        0,
        0,
        &paths,
        Some(&west_boundary),
    );
    let east_meshes = crate::terrain::TerrainMesh::for_landscape_resolved(
        &east,
        1,
        0,
        &paths,
        Some(&east_boundary),
    );

    compare_edge(&west_meshes[1], 16, &east_meshes[0], 0);
    compare_edge(&west_meshes[3], 16, &east_meshes[2], 0);

    let corner = nonzero_layers(&west_meshes[1], 16);
    let corner_base = corner.get(&0x43).copied().unwrap_or(0.0);
    let corner_alpha = corner.get(&0x44).copied().unwrap_or(0.0);

    assert!((corner_base - 0.4).abs() < 1.0e-5, "{corner_base}");
    assert!((corner_alpha - 0.6).abs() < 1.0e-5, "{corner_alpha}");
}

/// Returns base layers for all four quadrants in file order.
fn all_bases(textures: [u32; 4]) -> Vec<(u32, Quadrant)> {
    Quadrant::ALL
        .into_iter()
        .zip(textures)
        .map(|(quadrant, texture)| (texture, quadrant))
        .collect()
}

/// Returns sparse weights along one quadrant edge column.
fn edge_weights(column: usize, weight: f32) -> Vec<(u16, f32)> {
    (0..17)
        .map(|row| {
            let vertex = row * 17 + column;

            (u16::try_from(vertex).expect("vertex"), weight)
        })
        .collect()
}

/// Builds the west cell's layered test landscape.
fn west_landscape() -> Landscape {
    let bottom_right = edge_weights(16, 0.5);
    let top_right = edge_weights(16, 0.25);

    layered_landscape(
        &all_bases([0x20, 0x21, 0x22, 0x23]),
        &[
            (0x24, Quadrant::BottomRight, 0, &bottom_right),
            (0x25, Quadrant::TopRight, 0, &top_right),
        ],
    )
}

/// Builds the east cell's layered test landscape.
fn east_landscape() -> Landscape {
    let bottom_left = edge_weights(0, 0.9);
    let top_left = edge_weights(0, 0.9);

    layered_landscape(
        &all_bases([0x30, 0x31, 0x32, 0x33]),
        &[
            (0x34, Quadrant::BottomLeft, 0, &bottom_left),
            (0x35, Quadrant::TopLeft, 0, &top_left),
        ],
    )
}

/// Builds the south cell's corner landscape.
fn south_landscape() -> Landscape {
    let corner = [(u16::try_from(288).expect("vertex"), 0.6)];

    layered_landscape(
        &all_bases([0x40, 0x41, 0x42, 0x43]),
        &[(0x44, Quadrant::TopRight, 0, &corner)],
    )
}

/// Builds the west cell's south boundary snapshot.
fn west_boundary_snapshot(south: &Landscape) -> crate::terrain::TerrainBoundarySnapshot {
    crate::terrain::TerrainBoundarySnapshot {
        south_right: Some(crate::terrain::QuadrantSource::from_landscape(
            south,
            Quadrant::TopRight,
        )),
        ..Default::default()
    }
}

/// Builds the east cell's west and south boundary snapshot.
fn east_boundary_snapshot(
    west: &Landscape,
    south: &Landscape,
) -> crate::terrain::TerrainBoundarySnapshot {
    crate::terrain::TerrainBoundarySnapshot {
        west_lower: Some(crate::terrain::QuadrantSource::from_landscape(
            west,
            Quadrant::BottomRight,
        )),
        west_upper: Some(crate::terrain::QuadrantSource::from_landscape(
            west,
            Quadrant::TopRight,
        )),
        southwest: Some(crate::terrain::QuadrantSource::from_landscape(
            south,
            Quadrant::TopRight,
        )),
        ..Default::default()
    }
}

/// Compares one vertical quadrant edge against its neighbour's shared edge.
fn compare_edge(
    left: &crate::TerrainMesh,
    left_column: usize,
    right: &crate::TerrainMesh,
    right_column: usize,
) {
    for row in 0..17 {
        let left_layers = nonzero_layers(left, row * 17 + left_column);
        let right_layers = nonzero_layers(right, row * 17 + right_column);

        assert_eq!(
            left_layers.keys().collect::<Vec<_>>(),
            right_layers.keys().collect::<Vec<_>>(),
            "row {row}"
        );

        for (texture, weight) in &left_layers {
            let other = right_layers.get(texture).copied().unwrap_or(0.0);

            assert!((weight - other).abs() < 1.0e-5, "row {row}, {texture:x}");
        }
    }
}

/// Returns non-zero layer weights keyed by texture form value.
fn nonzero_layers(mesh: &crate::TerrainMesh, vertex: usize) -> BTreeMap<u32, f32> {
    mesh.layers
        .iter()
        .enumerate()
        .filter_map(|(index, texture)| {
            let weight = mesh.weight(vertex, index).unwrap_or(0.0);

            (weight > 0.0).then_some((texture.raw(), weight))
        })
        .collect()
}

#[test]
fn converts_terrain_surface_weights_to_vertex_attributes() {
    use bevy::mesh::VertexAttributeValues;

    let vertex = Vertex {
        position: Position::ZERO,
        normal: Direction::z_axis(),
        uv: TextureCoordinate::new(0.0, 0.0),
        color: Rgba::opaque_white(),
    };
    let scene = crate::SceneMesh {
        vertices: vec![vertex; 3],
        indices: vec![0, 1, 2],
        material: RenderMaterial::from_nif(&openfnv_formats_nif::Material::default()),
        texture: None,
        terrain: Some(crate::TerrainSurface {
            layers: vec![Some(0), Some(1)],
            weights: vec![0.25, 0.75, 0.5, 0.5, 1.0, 0.0],
        }),
    };
    let mesh = scene.bevy_mesh().expect("terrain mesh");

    let Some(VertexAttributeValues::Float32x4(first)) =
        mesh.attribute(crate::terrain::material::ATTRIBUTE_TERRAIN_WEIGHTS_0)
    else {
        panic!("missing first weight channel");
    };

    assert_eq!(
        first,
        &vec![
            [0.25, 0.75, 0.0, 0.0],
            [0.5, 0.5, 0.0, 0.0],
            [1.0, 0.0, 0.0, 0.0]
        ]
    );
    assert!(matches!(
        mesh.attribute(crate::terrain::material::ATTRIBUTE_TERRAIN_WEIGHTS_1),
        Some(VertexAttributeValues::Float32x4(values)) if values.iter().all(|value| *value == [0.0; 4])
    ));
}

fn terrain_landscape() -> Landscape {
    layered_landscape(&[(0x4321, Quadrant::TopLeft)], &[])
}

mod retail;
