//! Geometry-data parsing, strip expansion, normals, and bounds.

use super::super::block::ShapeDataKind;
use super::super::error::Result;
use super::super::math::{Aabb, Color, Tangent, Vector2, Vector3};
use super::super::reader::Cursor;
use super::super::types::NifMesh;

/// Bit 0: the BS geometry data carries one UV set.
const BS_DATA_FLAG_HAS_UV: u16 = 0x0001;

/// Bit 12: tangents and bitangents follow the normals.
const BS_DATA_FLAG_HAS_TANGENTS: u16 = 0x1000;

/// Number of vertices in one triangle.
const TRIANGLE_POINTS: usize = 3;

/// The shared prefix of every geometry-data block.
struct GeometryBase {
    /// Object-space positions.
    positions: Vec<Vector3>,

    /// Authored normals, empty when absent.
    normals: Vec<Vector3>,

    /// Authored tangents and bitangents, empty when absent.
    tangents: Vec<Tangent>,

    /// First UV set.
    uvs: Vec<Vector2>,

    /// Optional vertex colours.
    colors: Vec<Color>,
}

/// Parses one geometry-data block into an expanded mesh.
pub(crate) fn parse(kind: ShapeDataKind, cursor: &mut Cursor<'_>) -> Result<NifMesh> {
    let base = read_base(cursor)?;

    match kind {
        ShapeDataKind::TriShapeData => {
            let indices = read_triangle_list(cursor, base.positions.len())?;
            Ok(finish(base, indices))
        }
        ShapeDataKind::TriStripsData => {
            let indices = read_strip_list(cursor, base.positions.len())?;
            Ok(finish(base, indices))
        }
    }
}

/// Reads the fields shared by triangle-list and strip data.
fn read_base(cursor: &mut Cursor<'_>) -> Result<GeometryBase> {
    let _group_id = cursor.read_i32()?;
    let vertex_count = usize::from(cursor.read_u16()?);
    let _keep_flags = cursor.read_u8()?;
    let _compress_flags = cursor.read_u8()?;
    let has_vertices = cursor.read_u8()? != 0;

    let positions = read_optional_vectors(cursor, vertex_count, has_vertices)?;
    let data_flags = cursor.read_u16()?;
    let has_normals = cursor.read_u8()? != 0;

    let normals = read_optional_vectors(cursor, vertex_count, has_normals)?;
    let tangents = read_tangents(cursor, vertex_count, has_normals, data_flags)?;

    let _bound_center = cursor.read_vector3()?;
    let _bound_radius = cursor.read_f32()?;

    let has_colors = cursor.read_u8()? != 0;
    let colors = read_colors(cursor, vertex_count, has_colors)?;
    let uvs = read_uvs(cursor, vertex_count, data_flags)?;

    let _consistency = cursor.read_u16()?;
    let _additional_data = cursor.read_ref()?;

    Ok(GeometryBase {
        positions,
        normals,
        tangents,
        uvs,
        colors,
    })
}

/// Reads a vector array when its presence flag is set.
fn read_optional_vectors(
    cursor: &mut Cursor<'_>,
    count: usize,
    present: bool,
) -> Result<Vec<Vector3>> {
    if !present {
        return Ok(Vec::new());
    }

    read_vectors(cursor, count)
}

/// Reads tangents and bitangents when both normals and the tangent bit exist.
fn read_tangents(
    cursor: &mut Cursor<'_>,
    count: usize,
    has_normals: bool,
    data_flags: u16,
) -> Result<Vec<Tangent>> {
    if !has_normals || data_flags & BS_DATA_FLAG_HAS_TANGENTS == 0 {
        return Ok(Vec::new());
    }

    let tangents = read_vectors(cursor, count)?;
    let bitangents = read_vectors(cursor, count)?;
    let mut result = Vec::with_capacity(count);

    for (tangent, bitangent) in tangents.into_iter().zip(bitangents) {
        result.push(Tangent { tangent, bitangent });
    }

    Ok(result)
}

/// Reads RGBA vertex colours when present.
fn read_colors(cursor: &mut Cursor<'_>, count: usize, present: bool) -> Result<Vec<Color>> {
    if !present {
        return Ok(Vec::new());
    }

    let mut colors = Vec::with_capacity(count);

    for _ in 0..count {
        colors.push(cursor.read_color()?);
    }

    Ok(colors)
}

/// Reads one UV set when the data flag says it exists.
fn read_uvs(cursor: &mut Cursor<'_>, count: usize, data_flags: u16) -> Result<Vec<Vector2>> {
    if data_flags & BS_DATA_FLAG_HAS_UV == 0 {
        return Ok(Vec::new());
    }

    let mut uvs = Vec::with_capacity(count);

    for _ in 0..count {
        uvs.push(cursor.read_vector2()?);
    }

    Ok(uvs)
}

/// Reads a vector array.
fn read_vectors(cursor: &mut Cursor<'_>, count: usize) -> Result<Vec<Vector3>> {
    let mut vectors = Vec::with_capacity(count);

    for _ in 0..count {
        vectors.push(cursor.read_vector3()?);
    }

    Ok(vectors)
}

/// Reads a triangle-list data block and widens its indices.
fn read_triangle_list(cursor: &mut Cursor<'_>, vertex_count: usize) -> Result<Vec<u32>> {
    let _num_triangles = cursor.read_u16()?;
    let point_count = cursor.read_u32()?;
    let has_triangles = cursor.read_u8()? != 0;
    let mut indices = Vec::new();

    if has_triangles {
        let points = read_points(cursor, point_count as usize)?;
        append_triangles(&mut indices, &points, vertex_count);
    }

    let _match_groups = cursor.read_u16()?;

    Ok(indices)
}

/// Reads a strip-list data block and expands the strips.
fn read_strip_list(cursor: &mut Cursor<'_>, vertex_count: usize) -> Result<Vec<u32>> {
    let _num_triangles = cursor.read_u16()?;
    let strip_count = cursor.read_u16()?;
    let mut lengths = Vec::with_capacity(usize::from(strip_count));

    for _ in 0..strip_count {
        lengths.push(cursor.read_u16()?);
    }

    let has_points = cursor.read_u8()? != 0;
    let mut indices = Vec::new();

    for length in lengths {
        if !has_points {
            continue;
        }

        let points = read_points(cursor, usize::from(length))?;
        append_strip(&mut indices, &points, vertex_count);
    }

    Ok(indices)
}

/// Reads raw 16-bit vertex points.
fn read_points(cursor: &mut Cursor<'_>, count: usize) -> Result<Vec<u16>> {
    let mut points = Vec::with_capacity(count);

    for _ in 0..count {
        points.push(cursor.read_u16()?);
    }

    Ok(points)
}

/// Appends non-degenerate triangles from a flat list.
fn append_triangles(indices: &mut Vec<u32>, points: &[u16], vertex_count: usize) {
    for triangle in points.chunks_exact(TRIANGLE_POINTS) {
        append_triangle(indices, vertex_count, triangle[0], triangle[1], triangle[2]);
    }
}

/// Expands one strip with the engine's alternating parity rule.
///
/// Even point indices emit `(i - 2, i - 1, i)` and odd indices emit
/// `(i - 2, i, i - 1)`. Both orderings keep the strip's front face consistent
/// as the winding alternates. Repeated indices at strip joins are degenerates
/// and are dropped.
fn append_strip(indices: &mut Vec<u32>, points: &[u16], vertex_count: usize) {
    for index in 2..points.len() {
        if index % 2 == 0 {
            append_triangle(
                indices,
                vertex_count,
                points[index - 2],
                points[index - 1],
                points[index],
            );
        } else {
            append_triangle(
                indices,
                vertex_count,
                points[index - 2],
                points[index],
                points[index - 1],
            );
        }
    }
}

/// Appends one triangle after dropping repeats and out-of-range indices.
fn append_triangle(
    indices: &mut Vec<u32>,
    vertex_count: usize,
    first: u16,
    second: u16,
    third: u16,
) {
    if first == second || second == third || first == third {
        return;
    }

    let vertices = [first, second, third];

    if vertices
        .iter()
        .any(|vertex| usize::from(*vertex) >= vertex_count)
    {
        return;
    }

    indices.push(u32::from(first));
    indices.push(u32::from(second));
    indices.push(u32::from(third));
}

/// Finishes a mesh: computes missing normals and the AABB.
fn finish(mut base: GeometryBase, indices: Vec<u32>) -> NifMesh {
    if base.normals.len() != base.positions.len() {
        base.normals = compute_normals(&base.positions, &indices);
    }

    let bounds = Aabb::from_positions(&base.positions);

    NifMesh {
        positions: base.positions,
        normals: base.normals,
        tangents: base.tangents,
        uvs: base.uvs,
        colors: base.colors,
        indices,
        bounds,
    }
}

/// Accumulates face normals into smooth per-vertex normals.
fn compute_normals(positions: &[Vector3], indices: &[u32]) -> Vec<Vector3> {
    let mut sums = vec![Vector3::ZERO; positions.len()];

    for triangle in indices.chunks_exact(TRIANGLE_POINTS) {
        let first = positions[triangle[0] as usize];
        let second = positions[triangle[1] as usize];
        let third = positions[triangle[2] as usize];
        let normal = second.subtract(first).cross(third.subtract(first));

        for index in triangle {
            let slot = &mut sums[*index as usize];
            *slot = slot.plus(normal);
        }
    }

    sums.into_iter().map(Vector3::normalized).collect()
}
