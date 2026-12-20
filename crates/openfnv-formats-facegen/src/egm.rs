//! Parser for FaceGen `FREGM002` shape-morph files.

use openfnv_core::{Offset, Position};

use crate::cursor::{Cursor, invalid, read_count, read_magic, read_scale, read_scaled_offset};
use crate::error::Result;

/// Magic bytes at the start of a FaceGen shape-morph file.
const MAGIC: &[u8; 8] = b"FREGM002";

/// Largest accepted vertex count in one shape-morph file.
const MAX_VERTICES: usize = 1_000_000;

/// Largest accepted mode count in one shape-morph file.
const MAX_MODES: usize = 4096;

/// Bytes in the fixed header before mode records.
const HEADER_BYTES: usize = 64;

/// One shape mode with per-vertex scaled offsets.
#[derive(Debug, Clone, PartialEq)]
pub struct EgmMode {
    /// Scaled displacement added per vertex at weight one.
    offsets: Vec<Offset>,
}

impl EgmMode {
    /// Returns the scaled offsets for one vertex.
    #[must_use]
    pub fn offset(&self, vertex: usize) -> Option<Offset> {
        self.offsets.get(vertex).copied()
    }
}

/// Decoded FaceGen shape-morph file.
#[derive(Debug, Clone, PartialEq)]
pub struct EgmFile {
    /// Vertex count covered by the mode tables.
    vertex_count: usize,

    /// Symmetric shape modes from `FGGS` coordinates.
    symmetric_modes: Vec<EgmMode>,

    /// Asymmetric shape modes from `FGGA` coordinates.
    asymmetric_modes: Vec<EgmMode>,
}

impl EgmFile {
    /// Parses one `FREGM002` file from archive bytes.
    pub fn parse(bytes: &[u8]) -> Result<Self> {
        let mut cursor = Cursor::new(bytes);

        read_magic(&mut cursor, "FREGM002", MAGIC)?;

        let vertex_count = read_count(&mut cursor, "vertex count")?;
        let symmetric_count = read_count(&mut cursor, "symmetric mode count")?;
        let asymmetric_count = read_count(&mut cursor, "asymmetric mode count")?;
        let _basis_key = cursor.u32("basis key")?;
        cursor.skip(HEADER_BYTES - 24, "reserved header")?;

        if vertex_count == 0 || vertex_count > MAX_VERTICES {
            return Err(invalid("vertex count outside supported range"));
        }

        if symmetric_count > MAX_MODES || asymmetric_count > MAX_MODES {
            return Err(invalid("mode count exceeds limit"));
        }

        let mode_bytes = vertex_count
            .checked_mul(6)
            .and_then(|size| size.checked_add(4))
            .ok_or_else(|| invalid("mode size overflow"))?;
        let total_modes = symmetric_count
            .checked_add(asymmetric_count)
            .ok_or_else(|| invalid("mode count overflow"))?;
        let expected = total_modes
            .checked_mul(mode_bytes)
            .and_then(|size| size.checked_add(HEADER_BYTES))
            .ok_or_else(|| invalid("file size overflow"))?;

        if expected != bytes.len() {
            return Err(invalid("file size does not match declared modes"));
        }

        let symmetric_modes = read_modes(&mut cursor, symmetric_count, vertex_count)?;
        let asymmetric_modes = read_modes(&mut cursor, asymmetric_count, vertex_count)?;

        Ok(Self {
            vertex_count,
            symmetric_modes,
            asymmetric_modes,
        })
    }

    /// Returns the vertex count covered by the mode tables.
    #[must_use]
    pub const fn vertex_count(&self) -> usize {
        self.vertex_count
    }

    /// Returns the symmetric shape-mode count.
    #[must_use]
    pub fn symmetric_mode_count(&self) -> usize {
        self.symmetric_modes.len()
    }

    /// Returns the asymmetric shape-mode count.
    #[must_use]
    pub fn asymmetric_mode_count(&self) -> usize {
        self.asymmetric_modes.len()
    }

    /// Applies the weighted shape modes to a base vertex list.
    ///
    /// Mode offsets cover at most [`Self::vertex_count`] vertices; longer base
    /// lists keep their trailing vertices unchanged.
    #[must_use]
    pub fn morphed_positions(
        &self,
        base: &[Position],
        symmetric: &[f32],
        asymmetric: &[f32],
    ) -> Vec<Position> {
        let mut positions = base.to_vec();
        let count = positions.len().min(self.vertex_count);

        apply_modes(&mut positions[..count], &self.symmetric_modes, symmetric);
        apply_modes(&mut positions[..count], &self.asymmetric_modes, asymmetric);

        positions
    }
}

/// Reads one mode table with its per-mode scale and i16 vertex deltas.
fn read_modes(cursor: &mut Cursor<'_>, count: usize, vertex_count: usize) -> Result<Vec<EgmMode>> {
    let mut modes = Vec::with_capacity(count);

    for _ in 0..count {
        let scale = read_scale(cursor)?;
        let mut offsets = Vec::with_capacity(vertex_count);

        for _ in 0..vertex_count {
            offsets.push(read_scaled_offset(cursor, scale)?);
        }

        modes.push(EgmMode { offsets });
    }

    Ok(modes)
}

/// Adds weighted offsets from one mode table to a vertex slice.
fn apply_modes(positions: &mut [Position], modes: &[EgmMode], weights: &[f32]) {
    for (mode, weight) in modes.iter().zip(weights.iter().copied()) {
        if !weight.is_finite() || weight == 0.0 {
            continue;
        }

        for (position, offset) in positions.iter_mut().zip(mode.offsets.iter()) {
            position.x += offset.x * weight;
            position.y += offset.y * weight;
            position.z += offset.z * weight;
        }
    }
}
