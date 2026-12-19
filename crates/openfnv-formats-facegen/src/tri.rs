//! Parser for the FaceGen FRTRI003 triangle and morph format.

use std::collections::BTreeMap;

use openfnv_core::{Offset, Position};

use crate::error::{FaceGenError, Result};

/// Magic bytes at the start of a FaceGen triangle file.
const MAGIC: &[u8; 8] = b"FRTRI003";

/// Largest accepted vertex count in one triangle file.
const MAX_VERTICES: usize = 1_000_000;

/// Largest accepted morph count in one triangle file.
const MAX_MORPHS: usize = 4096;

/// Decoded FaceGen triangle file with scaled differential morph deltas.
#[derive(Debug, Clone, PartialEq)]
pub struct TriFile {
    /// Number of base mesh vertices described by the file.
    vertex_count: usize,

    /// Base vertex positions in FaceGen model space.
    vertices: Vec<Position>,

    /// Differential morphs keyed by lower-case label; values are scaled deltas.
    morphs: BTreeMap<String, Vec<Offset>>,
}

impl TriFile {
    /// Parses one FRTRI003 triangle file from archive bytes.
    pub fn parse(bytes: &[u8]) -> Result<Self> {
        let mut cursor = Cursor::new(bytes);
        let header = read_header(&mut cursor)?;
        let vertices = read_base_vertices(&mut cursor, header.vertices)?;

        cursor.skip(header.extra_vertices.saturating_mul(12), "morph targets")?;
        cursor.skip(header.triangles.saturating_mul(12), "triangles")?;
        cursor.skip(header.quads.saturating_mul(16), "quads")?;
        skip_labels(&mut cursor, &header)?;
        skip_texture_coordinates(&mut cursor, &header)?;

        let morphs = read_differential_morphs(&mut cursor, &header)?;

        skip_stat_morphs(&mut cursor, &header)?;

        if cursor.remaining() != 0 {
            return Err(FaceGenError::InvalidData {
                detail: format!("{} trailing bytes after last morph", cursor.remaining()),
            });
        }

        Ok(Self {
            vertex_count: header.vertices,
            vertices,
            morphs,
        })
    }

    /// Returns the base vertex count these morph deltas address.
    #[must_use]
    pub const fn vertex_count(&self) -> usize {
        self.vertex_count
    }

    /// Returns one base vertex position in FaceGen model space.
    #[must_use]
    pub fn vertex(&self, index: usize) -> Option<Position> {
        self.vertices.get(index).copied()
    }

    /// Iterates lower-case differential morph labels in sorted order.
    pub fn morph_labels(&self) -> impl Iterator<Item = &str> {
        self.morphs.keys().map(String::as_str)
    }

    /// Returns scaled per-vertex deltas for one morph label, ignoring ASCII case.
    #[must_use]
    pub fn morph(&self, label: &str) -> Option<&[Offset]> {
        self.morphs
            .get(&label.to_ascii_lowercase())
            .map(Vec::as_slice)
    }
}

/// Parsed fixed header fields that drive section sizes.
struct Header {
    /// Number of base mesh vertices.
    vertices: usize,

    /// Number of triangle faces skipped before the morph table.
    triangles: usize,

    /// Number of quad faces skipped before the morph table.
    quads: usize,

    /// Number of labelled vertices.
    vertex_labels: usize,

    /// Number of labelled surface points.
    surface_labels: usize,

    /// Number of texture coordinates when per-facet, or zero when per-vertex.
    texture_points: usize,

    /// Extension flag bits from the header.
    extension: i32,

    /// Number of differential morph records carrying per-vertex deltas.
    differential_morphs: usize,

    /// Number of statistical morph records carrying target indices.
    statistical_morphs: usize,

    /// Number of combined statistical target vertices.
    extra_vertices: usize,
}

/// Reads and validates the 64-byte FRTRI003 header.
fn read_header(cursor: &mut Cursor<'_>) -> Result<Header> {
    let magic = cursor.take(8, "magic")?;

    if magic != MAGIC {
        return Err(FaceGenError::BadMagic {
            expected: "FRTRI003",
            found: printable(magic),
        });
    }

    let vertices = count(cursor, "vertices", MAX_VERTICES)?;
    let triangles = non_negative(cursor, "triangles")?;
    let quads = non_negative(cursor, "quads")?;
    let vertex_labels = non_negative(cursor, "vertex labels")?;
    let surface_labels = non_negative(cursor, "surface labels")?;
    let texture_points = non_negative(cursor, "texture points")?;
    let extension = cursor.i32("extension")?;
    let differential_morphs = count(cursor, "differential morphs", MAX_MORPHS)?;
    let statistical_morphs = count(cursor, "statistical morphs", MAX_MORPHS)?;
    let extra_vertices = non_negative(cursor, "morph targets")?;

    cursor.skip(16, "reserved header")?;

    if vertices == 0 {
        return Err(FaceGenError::InvalidData {
            detail: "vertex count must be positive".to_string(),
        });
    }

    let total_vertices = vertices
        .checked_add(extra_vertices)
        .ok_or_else(|| invalid("vertex and morph target count overflow"))?;

    if total_vertices > MAX_VERTICES {
        return Err(invalid("combined vertex count exceeds limit"));
    }

    Ok(Header {
        vertices,
        triangles,
        quads,
        vertex_labels,
        surface_labels,
        texture_points,
        extension,
        differential_morphs,
        statistical_morphs,
        extra_vertices,
    })
}

/// Reads all base vertex positions from the combined vertex list.
fn read_base_vertices(cursor: &mut Cursor<'_>, count: usize) -> Result<Vec<Position>> {
    let mut vertices = Vec::with_capacity(count);

    for _ in 0..count {
        let x = cursor.f32("vertex")?;
        let y = cursor.f32("vertex")?;
        let z = cursor.f32("vertex")?;

        vertices.push(Position::new(x, y, z));
    }

    Ok(vertices)
}

/// Skips vertex and surface point labels according to the header counts.
fn skip_labels(cursor: &mut Cursor<'_>, header: &Header) -> Result<()> {
    for _ in 0..header.vertex_labels {
        cursor.skip(4, "vertex label index")?;

        let _ = cursor.label("vertex label")?;
    }

    let wide = header.extension & 0x02 != 0;

    for _ in 0..header.surface_labels {
        cursor.skip(16, "surface point position")?;

        let length = cursor.i32("surface label length")?;

        if length < 0 {
            return Err(invalid("negative surface label length"));
        }

        let bytes = length as usize * if wide { 2 } else { 1 };

        cursor.skip(bytes, "surface label text")?;
    }

    Ok(())
}

/// Skips per-vertex or per-facet texture coordinates and their corner indices.
fn skip_texture_coordinates(cursor: &mut Cursor<'_>, header: &Header) -> Result<()> {
    if header.extension & 0x01 == 0 {
        return Ok(());
    }

    if header.texture_points == 0 {
        return cursor.skip(header.vertices.saturating_mul(8), "vertex uvs");
    }

    cursor.skip(header.texture_points.saturating_mul(8), "face uvs")?;
    cursor.skip(header.triangles.saturating_mul(12), "triangle uv indices")?;

    cursor.skip(header.quads.saturating_mul(16), "quad uv indices")
}

/// Reads and scales every differential morph into per-vertex offsets.
fn read_differential_morphs(
    cursor: &mut Cursor<'_>,
    header: &Header,
) -> Result<BTreeMap<String, Vec<Offset>>> {
    let mut morphs = BTreeMap::new();
    let delta_bytes = header
        .vertices
        .checked_mul(6)
        .ok_or_else(|| invalid("morph delta table overflow"))?;

    for _ in 0..header.differential_morphs {
        let label = cursor.label("differential morph")?;
        let scale = cursor.f32("morph scale")?;

        if !scale.is_finite() {
            return Err(invalid("non-finite morph scale"));
        }

        cursor.ensure(delta_bytes, "morph deltas")?;

        let mut deltas = Vec::with_capacity(header.vertices);

        for _ in 0..header.vertices {
            let x = cursor.i16("morph delta")?;
            let y = cursor.i16("morph delta")?;
            let z = cursor.i16("morph delta")?;

            deltas.push(Offset {
                x: f32::from(x) * scale,
                y: f32::from(y) * scale,
                z: f32::from(z) * scale,
            });
        }

        morphs.insert(label.to_ascii_lowercase(), deltas);
    }

    Ok(morphs)
}

/// Skips statistical morph vertex lists while checking their declared counts.
fn skip_stat_morphs(cursor: &mut Cursor<'_>, header: &Header) -> Result<()> {
    let mut total = 0usize;

    for _ in 0..header.statistical_morphs {
        let _label = cursor.label("statistical morph")?;
        let count = non_negative(cursor, "statistical vertex count")?;

        total = total
            .checked_add(count)
            .ok_or_else(|| invalid("statistical vertex count overflow"))?;

        if total > header.extra_vertices {
            return Err(invalid("statistical morphs exceed target count"));
        }

        cursor.skip(
            count
                .checked_mul(4)
                .ok_or_else(|| invalid("statistical index table overflow"))?,
            "statistical vertex indices",
        )?;
    }

    if total != header.extra_vertices {
        return Err(invalid("statistical morphs do not cover all targets"));
    }

    Ok(())
}

/// Reads one positive count bounded by `limit`.
fn count(cursor: &mut Cursor<'_>, field: &'static str, limit: usize) -> Result<usize> {
    let value = non_negative(cursor, field)?;

    if value > limit {
        return Err(invalid("declared count exceeds implementation limit"));
    }

    Ok(value)
}

/// Reads one non-negative `i32` count.
fn non_negative(cursor: &mut Cursor<'_>, field: &'static str) -> Result<usize> {
    let value = cursor.i32(field)?;

    usize::try_from(value).map_err(|_| invalid("negative count in header"))
}

/// Builds a generic invalid-data error.
fn invalid(detail: &str) -> FaceGenError {
    FaceGenError::InvalidData {
        detail: detail.to_string(),
    }
}

/// Formats magic bytes for an error message.
fn printable(bytes: &[u8]) -> String {
    bytes
        .iter()
        .map(|byte| {
            if byte.is_ascii_graphic() || *byte == b' ' {
                char::from(*byte)
            } else {
                '?'
            }
        })
        .collect()
}

/// Bounds-checked little-endian reader over the complete file.
struct Cursor<'a> {
    /// Complete file bytes being decoded.
    bytes: &'a [u8],

    /// Number of bytes consumed so far.
    position: usize,
}

impl<'a> Cursor<'a> {
    /// Starts a reader at byte zero of the file.
    const fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, position: 0 }
    }

    /// Returns unread byte count.
    const fn remaining(&self) -> usize {
        self.bytes.len().saturating_sub(self.position)
    }

    /// Reads a little-endian `i16`.
    fn i16(&mut self, field: &'static str) -> Result<i16> {
        let value = self.array::<2>(field)?;

        Ok(i16::from_le_bytes(value))
    }

    /// Reads a little-endian `i32`.
    fn i32(&mut self, field: &'static str) -> Result<i32> {
        let value = self.array::<4>(field)?;

        Ok(i32::from_le_bytes(value))
    }

    /// Reads a little-endian `f32`.
    fn f32(&mut self, field: &'static str) -> Result<f32> {
        let value = self.array::<4>(field)?;

        Ok(f32::from_le_bytes(value))
    }

    /// Reads a length-prefixed label and strips its trailing terminator.
    fn label(&mut self, field: &'static str) -> Result<String> {
        let length = self.i32(field)?;

        if length < 0 {
            return Err(invalid("negative string length"));
        }

        let bytes = self.take(length as usize, field)?;
        let bytes = bytes.strip_suffix(&[0]).unwrap_or(bytes);

        Ok(String::from_utf8_lossy(bytes).into_owned())
    }

    /// Borrows the next `length` bytes.
    fn take(&mut self, length: usize, field: &'static str) -> Result<&'a [u8]> {
        let end = self
            .position
            .checked_add(length)
            .ok_or_else(|| self.truncated(field))?;

        let bytes = self
            .bytes
            .get(self.position..end)
            .ok_or_else(|| self.truncated(field))?;

        self.position = end;

        Ok(bytes)
    }

    /// Advances by `length` bytes.
    fn skip(&mut self, length: usize, field: &'static str) -> Result<()> {
        self.take(length, field).map(|_| ())
    }

    /// Verifies that `length` bytes remain before a table allocation or read.
    fn ensure(&self, length: usize, field: &'static str) -> Result<()> {
        if length > self.remaining() {
            return Err(self.truncated(field));
        }

        Ok(())
    }

    /// Reads one fixed-size byte array.
    fn array<const N: usize>(&mut self, field: &'static str) -> Result<[u8; N]> {
        let bytes = self.take(N, field)?;
        let mut value = [0u8; N];

        value.copy_from_slice(bytes);

        Ok(value)
    }

    /// Builds an end-of-file error at the current offset.
    const fn truncated(&self, field: &'static str) -> FaceGenError {
        FaceGenError::Truncated {
            offset: self.position,
            field,
        }
    }
}
