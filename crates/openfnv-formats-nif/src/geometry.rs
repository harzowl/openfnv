//! Geometry data parsed from `NiTriShapeData` and `NiTriStripsData` blocks.

use crate::prelude::*;

/// Bit 0: one UV set follows.
const HAS_UV: u16 = 0x0001;

/// Bit 12: tangents and bitangents follow the normals.
const HAS_TANGENTS: u16 = 0x1000;

/// A parsed geometry-data block with strips expanded to triangles.
#[derive(Debug, Clone, PartialEq)]
pub struct GeometryData {
    /// Object-space positions.
    pub positions: Vec<[f32; 3]>,

    /// Authored normals, empty when absent.
    pub normals: Vec<[f32; 3]>,

    /// Authored tangents, empty when absent.
    pub tangents: Vec<[f32; 3]>,

    /// Authored bitangents, empty when absent.
    pub bitangents: Vec<[f32; 3]>,

    /// First UV set, empty when absent.
    pub uvs: Vec<[f32; 2]>,

    /// Vertex colours, empty when absent.
    pub colors: Vec<[f32; 4]>,

    /// Flat triples of vertex indices; strips are expanded and degenerates
    /// dropped.
    pub indices: Vec<u32>,

    /// Bound-sphere centre.
    pub bound_center: [f32; 3],

    /// Radius of the block's bound sphere in NIF units.
    pub bound_radius: f32,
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
            read_vectors(&mut cursor, vertex_count)?
        } else {
            Vec::new()
        };
        let data_flags = cursor.u16()?;
        let has_normals = cursor.u8()? != 0;
        let normals = if has_normals {
            read_vectors(&mut cursor, vertex_count)?
        } else {
            Vec::new()
        };
        let (tangents, bitangents) = if has_normals && data_flags & HAS_TANGENTS != 0 {
            (
                read_vectors(&mut cursor, vertex_count)?,
                read_vectors(&mut cursor, vertex_count)?,
            )
        } else {
            (Vec::new(), Vec::new())
        };
        let bound_center = read_vector(&mut cursor)?;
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
        let _additional_data = cursor.u32()?;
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
        }))
    }
}

/// Reads an array of float tuples.
fn read_arrays<const N: usize>(cursor: &mut Cursor<'_>, count: usize) -> Result<Vec<[f32; N]>> {
    let mut out = Vec::with_capacity(count);

    for _ in 0..count {
        let mut value = [0.0f32; N];

        for part in &mut value {
            *part = cursor.f32()?;
        }

        out.push(value);
    }

    Ok(out)
}

/// Reads a vector array.
fn read_vectors(cursor: &mut Cursor<'_>, count: usize) -> Result<Vec<[f32; 3]>> {
    read_arrays::<3>(cursor, count)
}

/// Reads a UV array.
fn read_uvs(cursor: &mut Cursor<'_>, count: usize) -> Result<Vec<[f32; 2]>> {
    read_arrays::<2>(cursor, count)
}

/// Reads an RGBA colour array.
fn read_colors(cursor: &mut Cursor<'_>, count: usize) -> Result<Vec<[f32; 4]>> {
    read_arrays::<4>(cursor, count)
}

/// Reads the 16-bit point list and splits it into triangles; a trailing partial
/// triple is dropped.
fn read_triangles(cursor: &mut Cursor<'_>, vertex_count: usize) -> Result<Vec<u32>> {
    let _count = cursor.u16()?;
    let point_count = cursor.u32()?;
    let has_triangles = cursor.u8()? != 0;
    let mut indices = Vec::new();

    if has_triangles {
        let mut points = Vec::with_capacity(point_count as usize);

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
    let strip_count = cursor.u16()?;
    let mut lengths = Vec::with_capacity(usize::from(strip_count));

    for _ in 0..strip_count {
        lengths.push(cursor.u16()?);
    }

    let has_points = cursor.u8()? != 0;
    let mut indices = Vec::new();

    for length in lengths {
        if !has_points {
            continue;
        }

        let mut points = Vec::with_capacity(usize::from(length));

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
