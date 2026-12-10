//! Mesh fixtures and geometry-data body builders.

use super::{NifBuilder, TestTransform, shape_body, write_floats};

/// Mesh data used to build a shape-data block.
#[derive(Default)]
pub struct MeshFixture {
    /// Vertex positions.
    pub positions: Vec<[f32; 3]>,

    /// Optional authored normals.
    pub normals: Option<Vec<[f32; 3]>>,

    /// Optional authored tangents.
    pub tangents: Option<Vec<[f32; 3]>>,

    /// Optional authored bitangents.
    pub bitangents: Option<Vec<[f32; 3]>>,

    /// Optional UV set.
    pub uvs: Option<Vec<[f32; 2]>>,

    /// Optional vertex colours.
    pub colors: Option<Vec<[f32; 4]>>,

    /// Triangle-list indices.
    pub triangles: Vec<[u16; 3]>,
}

/// A single-triangle fixture.
pub fn triangle_fixture() -> MeshFixture {
    MeshFixture {
        positions: vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
        normals: Some(vec![[0.0, 0.0, 1.0], [0.0, 0.0, 1.0], [0.0, 0.0, 1.0]]),
        triangles: vec![[0, 1, 2]],
        ..MeshFixture::default()
    }
}

/// A four-vertex strip fixture with no normals or triangles.
pub fn quad_fixture() -> MeshFixture {
    MeshFixture {
        positions: vec![
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            [1.0, 1.0, 0.0],
        ],
        ..MeshFixture::default()
    }
}

/// A single-triangle fixture without normals.
pub fn bare_triangle_fixture() -> MeshFixture {
    MeshFixture {
        positions: vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
        triangles: vec![[0, 1, 2]],
        ..MeshFixture::default()
    }
}

/// A square with normals, tangents, UVs, and colours.
pub fn square_fixture() -> MeshFixture {
    let normals = vec![[0.0, 0.0, 1.0]; 4];
    let tangents = vec![[1.0, 0.0, 0.0]; 4];
    let bitangents = vec![[0.0, 1.0, 0.0]; 4];
    let colors = vec![[1.0, 1.0, 1.0, 1.0]; 4];

    MeshFixture {
        positions: vec![
            [-1.0, -1.0, 0.0],
            [1.0, -1.0, 0.0],
            [1.0, 1.0, 0.0],
            [-1.0, 1.0, 0.0],
        ],
        normals: Some(normals),
        tangents: Some(tangents),
        bitangents: Some(bitangents),
        uvs: Some(vec![[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]]),
        colors: Some(colors),
        triangles: vec![[0, 1, 2], [0, 2, 3]],
    }
}

/// Adds a triangle-list data block and a shape that references it.
pub fn add_shape(
    builder: &mut NifBuilder,
    name: Option<u32>,
    transform: &TestTransform,
    fixture: &MeshFixture,
    properties: &[u32],
) -> u32 {
    let data = add_shape_data(builder, fixture);

    add_shape_using_data(builder, name, transform, data, properties)
}

/// Adds a triangle-list data block and returns its index.
pub fn add_shape_data(builder: &mut NifBuilder, fixture: &MeshFixture) -> u32 {
    builder.add("NiTriShapeData", shape_data_body(fixture))
}

/// Adds a shape that references an existing data block.
pub fn add_shape_using_data(
    builder: &mut NifBuilder,
    name: Option<u32>,
    transform: &TestTransform,
    data: u32,
    properties: &[u32],
) -> u32 {
    let body = shape_body(builder, name, transform, Some(data), properties);

    builder.add("NiTriShape", body)
}

/// Adds a strip-list data block and a strip shape that references it.
pub fn add_strip_shape(
    builder: &mut NifBuilder,
    fixture: &MeshFixture,
    strips: &[Vec<u16>],
    properties: &[u32],
) -> u32 {
    let data = builder.add("NiTriStripsData", strip_data_body(fixture, strips));
    let body = shape_body(
        builder,
        None,
        &TestTransform::default(),
        Some(data),
        properties,
    );

    builder.add("NiTriStrips", body)
}

/// Builds a triangle-list shape-data body.
pub fn shape_data_body(fixture: &MeshFixture) -> Vec<u8> {
    let mut bytes = geometry_prefix(fixture);
    bytes.extend_from_slice(&(fixture.triangles.len() as u16).to_le_bytes());

    let points = fixture.triangles.len() as u32 * 3;
    bytes.extend_from_slice(&points.to_le_bytes());
    bytes.push(1);

    for triangle in &fixture.triangles {
        for index in triangle {
            bytes.extend_from_slice(&index.to_le_bytes());
        }
    }

    bytes.extend_from_slice(&0u16.to_le_bytes());

    bytes
}

/// Builds a strip-list shape-data body.
pub fn strip_data_body(fixture: &MeshFixture, strips: &[Vec<u16>]) -> Vec<u8> {
    let mut bytes = geometry_prefix(fixture);
    let triangles: usize = strips
        .iter()
        .map(|strip| strip.len().saturating_sub(2))
        .sum();
    bytes.extend_from_slice(&(triangles as u16).to_le_bytes());
    bytes.extend_from_slice(&(strips.len() as u16).to_le_bytes());

    for strip in strips {
        bytes.extend_from_slice(&(strip.len() as u16).to_le_bytes());
    }

    bytes.push(1);

    for strip in strips {
        for point in strip {
            bytes.extend_from_slice(&point.to_le_bytes());
        }
    }

    bytes
}

/// Writes the shared `NiGeometryData` prefix.
fn geometry_prefix(fixture: &MeshFixture) -> Vec<u8> {
    let mut bytes = Vec::new();
    bytes.extend_from_slice(&0i32.to_le_bytes());
    bytes.extend_from_slice(&(fixture.positions.len() as u16).to_le_bytes());
    bytes.extend_from_slice(&[0, 0, 1]);

    for position in &fixture.positions {
        write_floats(&mut bytes, position);
    }

    let has_uv = fixture.uvs.is_some();
    let has_tangents = fixture.normals.is_some() && fixture.tangents.is_some();
    let mut flags = 0u16;

    if has_uv {
        flags |= 0x0001;
    }

    if has_tangents {
        flags |= 0x1000;
    }

    bytes.extend_from_slice(&flags.to_le_bytes());

    bytes.push(u8::from(fixture.normals.is_some()));

    if let Some(normals) = &fixture.normals {
        for normal in normals {
            write_floats(&mut bytes, normal);
        }
    }

    if has_tangents {
        write_tangent_pair(&mut bytes, fixture);
    }

    write_floats(&mut bytes, &[0.0, 0.0, 0.0]);
    bytes.extend_from_slice(&1.0f32.to_le_bytes());
    bytes.push(u8::from(fixture.colors.is_some()));

    if let Some(colors) = &fixture.colors {
        for color in colors {
            write_floats(&mut bytes, color);
        }
    }

    if let Some(uvs) = &fixture.uvs {
        for uv in uvs {
            write_floats(&mut bytes, uv);
        }
    }

    bytes.extend_from_slice(&0u16.to_le_bytes());
    bytes.extend_from_slice(&u32::MAX.to_le_bytes());

    bytes
}

/// Writes the authored tangent and bitangent arrays.
fn write_tangent_pair(bytes: &mut Vec<u8>, fixture: &MeshFixture) {
    if let Some(tangents) = &fixture.tangents {
        for tangent in tangents {
            write_floats(bytes, tangent);
        }
    }

    if let Some(bitangents) = &fixture.bitangents {
        for bitangent in bitangents {
            write_floats(bytes, bitangent);
        }
    }
}
