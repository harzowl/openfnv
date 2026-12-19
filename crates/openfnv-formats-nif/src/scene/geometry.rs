//! Geometry data parsed from `NiTriShapeData` and `NiTriStripsData` blocks.

use crate::prelude::*;

/// Bit 0: one UV set follows.
const HAS_UV: u16 = 0x0001;

/// Bit 12: tangents and bitangents follow the normals.
const HAS_TANGENTS: u16 = 0x1000;

/// Bytes in one `f32` vector triple: position, normal, tangent or bitangent.
const VECTOR_BYTES: usize = 12;

/// Bytes in one `f32` texture-coordinate pair.
const TEXTURE_COORDINATE_BYTES: usize = 8;

/// Bytes in one `f32` RGBA vertex colour.
const COLOR_BYTES: usize = 16;

/// Bytes in one 16-bit point index or strip-length word.
const POINT_INDEX_BYTES: usize = 2;

/// A parsed geometry-data block with strips expanded to triangles.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GeometryData {
    /// Object-space positions.
    pub positions: Vec<Position>,

    /// Authored normals, empty when absent.
    pub normals: Vec<Direction>,

    /// Authored tangents, empty when absent.
    pub tangents: Vec<Direction>,

    /// Authored bitangents, empty when absent.
    pub bitangents: Vec<Direction>,

    /// First UV set, empty when absent.
    pub uvs: Vec<TextureCoordinate>,

    /// Vertex colours, empty when absent.
    pub colors: Vec<Rgba>,

    /// Flat triples of vertex indices; strips are expanded and degenerates
    /// dropped.
    pub indices: Vec<u32>,

    /// Bound-sphere centre.
    pub bound_center: Position,

    /// Radius of the block's bound sphere in NIF units.
    pub bound_radius: f32,

    /// Linked `NiAdditionalGeometryData` block, when present.
    pub additional_data: Option<u32>,
}

impl Nif {
    /// Parses a geometry-data block.
    ///
    /// Returns `None` for a block that is not `NiTriShapeData` or
    /// `NiTriStripsData`.
    pub fn parse_geometry_data(&self, block: Block) -> Result<Option<GeometryData>> {
        let Some(type_name) = self.block_type(block) else {
            return Ok(None);
        };
        let strips = match type_name {
            "NiTriShapeData" => false,
            "NiTriStripsData" => true,
            _ => return Ok(None),
        };
        let mut cursor = Cursor::new(self.block_body(block), 0);
        let _group = cursor.u32()?;
        let vertex_count = usize::from(cursor.u16()?);
        let _keep_flags = cursor.u8()?;
        let _compress_flags = cursor.u8()?;
        let has_vertices = cursor.u8()? != 0;
        let positions = if has_vertices {
            read_positions(&mut cursor, vertex_count)?
        } else {
            Vec::new()
        };
        let data_flags = cursor.u16()?;
        let has_normals = cursor.u8()? != 0;
        let normals = if has_normals {
            read_directions(&mut cursor, vertex_count)?
        } else {
            Vec::new()
        };
        let (tangents, bitangents) = if has_normals && data_flags & HAS_TANGENTS != 0 {
            (
                read_directions(&mut cursor, vertex_count)?,
                read_directions(&mut cursor, vertex_count)?,
            )
        } else {
            (Vec::new(), Vec::new())
        };
        let (x, y, z) = read_components(&mut cursor)?;
        let bound_center = Position::new(x, y, z);
        let bound_radius = cursor.f32()?;
        let has_colors = cursor.u8()? != 0;
        let colors = if has_colors {
            read_colors(&mut cursor, vertex_count)?
        } else {
            Vec::new()
        };
        let uvs = if data_flags & HAS_UV != 0 {
            read_uvs(&mut cursor, vertex_count)?
        } else {
            Vec::new()
        };
        let _consistency = cursor.u16()?;
        let additional_data = optional_ref(&mut cursor, self)?;
        let indices = if strips {
            read_strips(&mut cursor, vertex_count)?
        } else {
            read_triangles(&mut cursor, vertex_count)?
        };

        Ok(Some(GeometryData {
            positions,
            normals,
            tangents,
            bitangents,
            uvs,
            colors,
            indices,
            bound_center,
            bound_radius,
            additional_data,
        }))
    }
}

/// Reads `count` object-space positions from the cursor.
///
/// Each position consumes three little-endian floats; truncation reports the
/// cursor offset through `read_components`.
fn read_positions(cursor: &mut Cursor<'_>, count: usize) -> Result<Vec<Position>> {
    read_named(cursor, count, Position::new)
}

/// Reads `count` direction vectors from the cursor.
///
/// Each direction consumes three little-endian floats; the values are not
/// normalized here.
fn read_directions(cursor: &mut Cursor<'_>, count: usize) -> Result<Vec<Direction>> {
    read_named(cursor, count, Direction::new)
}

/// Reads `count` named triples through `build`.
fn read_named<T>(
    cursor: &mut Cursor<'_>,
    count: usize,
    build: impl Fn(f32, f32, f32) -> T,
) -> Result<Vec<T>> {
    cursor.ensure_count(count, VECTOR_BYTES)?;

    let mut out = Vec::with_capacity(count);

    for _ in 0..count {
        let (x, y, z) = read_components(cursor)?;
        out.push(build(x, y, z));
    }

    Ok(out)
}

/// Reads a UV array.
fn read_uvs(cursor: &mut Cursor<'_>, count: usize) -> Result<Vec<TextureCoordinate>> {
    cursor.ensure_count(count, TEXTURE_COORDINATE_BYTES)?;

    let mut out = Vec::with_capacity(count);

    for _ in 0..count {
        out.push(TextureCoordinate::new(cursor.f32()?, cursor.f32()?));
    }

    Ok(out)
}

/// Reads an RGBA colour array.
fn read_colors(cursor: &mut Cursor<'_>, count: usize) -> Result<Vec<Rgba>> {
    cursor.ensure_count(count, COLOR_BYTES)?;

    let mut out = Vec::with_capacity(count);

    for _ in 0..count {
        out.push(Rgba::new(
            cursor.f32()?,
            cursor.f32()?,
            cursor.f32()?,
            cursor.f32()?,
        ));
    }

    Ok(out)
}

/// Reads the 16-bit point list and splits it into triangles; a trailing partial
/// triple is dropped.
fn read_triangles(cursor: &mut Cursor<'_>, vertex_count: usize) -> Result<Vec<u32>> {
    let _count = cursor.u16()?;
    let point_count = cursor.u32()? as usize;
    let has_triangles = cursor.u8()? != 0;
    let mut indices = Vec::new();

    if has_triangles {
        cursor.ensure_count(point_count, POINT_INDEX_BYTES)?;

        let mut points = Vec::with_capacity(point_count);

        for _ in 0..point_count {
            points.push(cursor.u16()?);
        }

        for triangle in points.as_chunks::<3>().0 {
            push_triangle(
                &mut indices,
                vertex_count,
                triangle[0],
                triangle[1],
                triangle[2],
            )?;
        }
    }

    let _shared_groups = cursor.u16()?;

    Ok(indices)
}

/// Reads a strip payload and expands each strip to triangles.
fn read_strips(cursor: &mut Cursor<'_>, vertex_count: usize) -> Result<Vec<u32>> {
    let _count = cursor.u16()?;
    let strip_count = usize::from(cursor.u16()?);
    cursor.ensure_count(strip_count, POINT_INDEX_BYTES)?;

    let mut lengths = Vec::with_capacity(strip_count);

    for _ in 0..strip_count {
        lengths.push(cursor.u16()?);
    }

    let has_points = cursor.u8()? != 0;
    let mut indices = Vec::new();

    for length in lengths {
        if !has_points {
            continue;
        }

        let length = usize::from(length);
        cursor.ensure_count(length, POINT_INDEX_BYTES)?;

        let mut points = Vec::with_capacity(length);

        for _ in 0..length {
            points.push(cursor.u16()?);
        }

        for index in 2..points.len() {
            if index % 2 == 0 {
                push_triangle(
                    &mut indices,
                    vertex_count,
                    points[index - 2],
                    points[index - 1],
                    points[index],
                )?;
            } else {
                push_triangle(
                    &mut indices,
                    vertex_count,
                    points[index - 2],
                    points[index],
                    points[index - 1],
                )?;
            }
        }
    }

    Ok(indices)
}

/// Appends one triangle; degenerate triangles are dropped and out-of-range
/// indices are rejected.
fn push_triangle(
    indices: &mut Vec<u32>,
    vertex_count: usize,
    a: u16,
    b: u16,
    c: u16,
) -> Result<()> {
    for index in [a, b, c] {
        if usize::from(index) >= vertex_count {
            return Err(NifError::InvalidReference {
                index: u32::from(index),
            });
        }
    }

    if a == b || b == c || a == c {
        return Ok(());
    }

    indices.extend([u32::from(a), u32::from(b), u32::from(c)]);

    Ok(())
}
