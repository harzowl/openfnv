//! Packed triangle soup and `NiTriStripsData` shape readers.

use super::super::super::block::ShapeDataKind;
use super::super::super::scene::geometry;
use super::super::prelude::*;
use super::super::transform::read_uniform_scale;
use super::super::types::{CollisionShape, CollisionWarning, SkipReason, Triangle};
use super::{ParsedShape, open_or_skip, shape_reference, skip, with_cursor};

/// Bytes in one packed triangle record: three indices plus weld info.
const PACKED_TRIANGLE_BYTES: usize = 8;

/// Bytes in the three indices of a packed triangle.
const PACKED_INDEX_BYTES: usize = 6;

/// Bytes in a packed sub-shape record.
const PACKED_SUB_SHAPE_BYTES: usize = 12;

/// Bytes skipped after a packed shape's user data.
const PACKED_UNUSED_BYTES: usize = 4;

/// Bytes skipped in a strip shape before its grow-by field.
const STRIP_UNUSED_BYTES: usize = 20;

/// Sign bit of an IEEE binary16 value.
const HALF_SIGN: u16 = 0x8000;

/// Exponent field mask of an IEEE binary16 value.
const HALF_EXPONENT_MASK: u16 = 0x7c00;

/// Shift of the exponent field in an IEEE binary16 value.
const HALF_EXPONENT_SHIFT: u16 = 10;

/// Mantissa mask of an IEEE binary16 value.
const HALF_MANTISSA_MASK: u16 = 0x03ff;

/// All exponent bits set, marking infinity or NaN.
const HALF_EXPONENT_MAX: u16 = 0x1f;

/// Bias subtracted from the binary16 exponent.
const HALF_EXPONENT_BIAS: i32 = 15;

/// Scale that turns a binary16 mantissa into a fraction.
const HALF_MANTISSA_SCALE: f32 = 1.0 / 1024.0;

/// Scale for subnormal binary16 values.
const HALF_SUBNORMAL_SCALE: f32 = 1.0 / 16_777_216.0;

/// Shape-level fields of a packed triangle shape.
struct PackedHeader {
    data: Option<BlockId>,
    scale: Option<f32>,
}

/// Reads a packed triangle-soup shape.
pub(super) fn packed(
    table: &BlockTable,
    warnings: &mut Vec<CollisionWarning>,
    id: BlockId,
) -> Result<Option<ParsedShape>> {
    let Some(header) = with_cursor(table, warnings, id, |cursor| {
        let _user_data = cursor.read_u32()?;
        cursor.skip(PACKED_UNUSED_BYTES)?;

        let _radius = cursor.read_f32()?;
        cursor.skip(PACKED_UNUSED_BYTES)?;

        let scale = read_uniform_scale(cursor)?;
        let _radius_copy = cursor.read_f32()?;
        let _scale_copy = read_uniform_scale(cursor)?;
        let data = cursor.read_ref()?;

        Ok(Some(PackedHeader { data, scale }))
    })?
    else {
        return Ok(None);
    };

    // The shape keeps duplicate radius and scale fields. The first copy is the
    // authority, and the child data block is the geometry authority.
    let Some(data) = shape_reference(table, warnings, id, header.data) else {
        return Ok(None);
    };
    let Some(scale) = header.scale else {
        skip(table, warnings, id, SkipReason::InvalidTransform);
        return Ok(None);
    };

    read_packed_data(table, warnings, data, scale)
}

/// Payload of `hkPackedNiTriStripsData`.
struct PackedPayload {
    vertices: Vec<Vector3>,
    triangles: Vec<Triangle>,
}

/// Reads the `hkPackedNiTriStripsData` payload.
fn read_packed_data(
    table: &BlockTable,
    warnings: &mut Vec<CollisionWarning>,
    id: BlockId,
    scale: f32,
) -> Result<Option<ParsedShape>> {
    if table.type_name(id) != Some("hkPackedNiTriStripsData") {
        skip(table, warnings, id, SkipReason::MissingReference);
        return Ok(None);
    }

    let Some(payload) = with_cursor(table, warnings, id, |cursor| {
        let triangle_count = cursor.read_u32()? as usize;
        let mut indices = Vec::with_capacity(triangle_count);

        for _ in 0..triangle_count {
            indices.push((cursor.read_u16()?, cursor.read_u16()?, cursor.read_u16()?));
            cursor.skip(PACKED_TRIANGLE_BYTES - PACKED_INDEX_BYTES)?;
        }

        let vertex_count = cursor.read_u32()? as usize;
        let compressed = cursor.read_u8()? != 0;
        let vertices = read_packed_vertices(cursor, vertex_count, compressed)?;
        let sub_shape_count = usize::from(cursor.read_u16()?);
        cursor.skip(sub_shape_count * PACKED_SUB_SHAPE_BYTES)?;

        Ok(Some(PackedPayload {
            vertices: vertices
                .into_iter()
                .map(|vertex| vertex.multiply_scalar(scale))
                .collect(),
            triangles: indices
                .into_iter()
                .map(|(a, b, c)| Triangle {
                    a: u32::from(a),
                    b: u32::from(b),
                    c: u32::from(c),
                })
                .collect(),
        }))
    })?
    else {
        return Ok(None);
    };

    Ok(Some(ParsedShape::new(CollisionShape::Trimesh {
        vertices: payload.vertices,
        triangles: payload.triangles,
    })))
}

/// Reads packed vertices, either ordinary floats or binary16 values.
fn read_packed_vertices(
    cursor: &mut Cursor<'_>,
    count: usize,
    compressed: bool,
) -> Result<Vec<Vector3>> {
    let mut vertices = Vec::with_capacity(count);

    for _ in 0..count {
        if compressed {
            vertices.push(Vector3::new(
                read_half(cursor)?,
                read_half(cursor)?,
                read_half(cursor)?,
            ));
        } else {
            vertices.push(cursor.read_vector3()?);
        }
    }

    Ok(vertices)
}

/// Header fields of a strip shape.
struct StripHeader {
    material: u32,
    scale: Option<f32>,
    data_blocks: Vec<Option<BlockId>>,
    filters: Vec<u32>,
}

/// Reads a strip shape and expands every referenced `NiTriStripsData` block.
pub(super) fn strips(
    source: &BlockTable,
    problems: &mut Vec<CollisionWarning>,
    shape_id: BlockId,
) -> Result<Option<ParsedShape>> {
    let Some(strip_header) = with_cursor(source, problems, shape_id, |reader| {
        Ok(Some(read_strip_header(reader)?))
    })?
    else {
        return Ok(None);
    };

    let Some(factor) = strip_header.scale else {
        skip(source, problems, shape_id, SkipReason::InvalidTransform);
        return Ok(None);
    };
    let (vertices, triangles) = expand_strips(
        source,
        problems,
        shape_id,
        &strip_header.data_blocks,
        factor,
    )?;

    let mut shape = ParsedShape::new(CollisionShape::Trimesh {
        vertices,
        triangles,
    });
    shape.material = strip_header.material;
    shape.filter = strip_header
        .filters
        .first()
        .copied()
        .map(super::super::filter::CollisionFilter::from_raw)
        .unwrap_or_default();

    Ok(Some(shape))
}

/// Reads the fixed part of a strip shape.
fn read_strip_header(reader: &mut Cursor<'_>) -> Result<StripHeader> {
    let material = reader.read_u32()?;
    let _shell_radius = reader.read_f32()?;
    reader.skip(STRIP_UNUSED_BYTES)?;

    let _grow_by = reader.read_u32()?;
    let scale = read_uniform_scale(reader)?;
    let strip_count = reader.read_u32()? as usize;
    let mut data_blocks = Vec::with_capacity(strip_count);

    for _ in 0..strip_count {
        data_blocks.push(reader.read_ref()?);
    }

    let filter_count = reader.read_u32()? as usize;
    let mut filters = Vec::new();

    for _ in 0..filter_count {
        filters.push(reader.read_u32()?);
    }

    Ok(StripHeader {
        material,
        scale,
        data_blocks,
        filters,
    })
}

/// Expands every referenced strip-data block into one triangle list.
fn expand_strips(
    table: &BlockTable,
    warnings: &mut Vec<CollisionWarning>,
    id: BlockId,
    data_blocks: &[Option<BlockId>],
    scale: f32,
) -> Result<(Vec<Vector3>, Vec<Triangle>)> {
    let mut vertices = Vec::new();
    let mut triangles = Vec::new();

    for reference in data_blocks {
        let Some(data) = reference else {
            skip(table, warnings, id, SkipReason::MissingReference);
            continue;
        };

        if table.type_name(*data) != Some("NiTriStripsData") {
            skip(table, warnings, id, SkipReason::MissingReference);
            continue;
        }

        let Some(mut cursor) = open_or_skip(table, warnings, *data) else {
            continue;
        };
        let mesh = geometry::parse(ShapeDataKind::TriStripsData, &mut cursor)?;
        append_mesh(
            &mut vertices,
            &mut triangles,
            &mesh.positions,
            &mesh.indices,
            scale,
        );
    }

    Ok((vertices, triangles))
}

/// Appends a mesh's vertices and expanded triangles with an index offset.
fn append_mesh(
    vertices: &mut Vec<Vector3>,
    triangles: &mut Vec<Triangle>,
    positions: &[Vector3],
    indices: &[u32],
    scale: f32,
) {
    let base = vertices.len() as u32;
    vertices.extend(positions.iter().map(|vertex| vertex.multiply_scalar(scale)));

    for triangle in indices.chunks_exact(3) {
        triangles.push(Triangle {
            a: base + triangle[0],
            b: base + triangle[1],
            c: base + triangle[2],
        });
    }
}

/// Reads one binary16 value.
///
/// Fallout: New Vegas stores compressed packed vertices as ordinary IEEE
/// binary16 values. Non-IEEE packing is a known format risk, so this decoder
/// stays isolated here instead of being reused as a general half-float reader.
fn read_half(cursor: &mut Cursor<'_>) -> Result<f32> {
    let bits = cursor.read_u16()?;
    let sign = if (bits & HALF_SIGN) == 0 { 1.0 } else { -1.0 };
    let exponent = (bits & HALF_EXPONENT_MASK) >> HALF_EXPONENT_SHIFT;
    let mantissa = bits & HALF_MANTISSA_MASK;

    let magnitude = if exponent == 0 {
        f32::from(mantissa) * HALF_SUBNORMAL_SCALE
    } else if exponent == HALF_EXPONENT_MAX {
        if mantissa == 0 {
            f32::INFINITY
        } else {
            f32::NAN
        }
    } else {
        let fraction = 1.0 + f32::from(mantissa) * HALF_MANTISSA_SCALE;
        fraction * power_of_two(i32::from(exponent) - HALF_EXPONENT_BIAS)
    };

    Ok(sign * magnitude)
}

/// Raises two to an integer power without a dependency.
fn power_of_two(exponent: i32) -> f32 {
    let mut value = 1.0f32;

    for _ in 0..exponent.unsigned_abs() {
        if exponent >= 0 {
            value *= 2.0;
        } else {
            value *= 0.5;
        }
    }

    value
}
