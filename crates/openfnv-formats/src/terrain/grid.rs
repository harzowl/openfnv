//! Height, normal, and colour grids decoded from `LAND` subrecords.

use crate::esm::{Signature, Vector3};

use super::error::{Result, TerrainError};

/// The number of samples along one edge of the cell grid.
pub const GRID_SIDE: usize = 33;

/// The number of samples in the cell grid.
pub const SAMPLE_COUNT: usize = GRID_SIDE * GRID_SIDE;

/// The distance between two neighbouring samples, in world units.
pub const SAMPLE_SPACING: f32 = 128.0;

/// The width of one exterior cell, in world units.
pub const CELL_SIZE: f32 = 4096.0;

/// Half a cell, used to express quadrants relative to the cell centre.
pub const CELL_HALF_SIZE: f32 = CELL_SIZE / 2.0;

/// The length of a `VHGT` subrecord.
pub const VHGT_LENGTH: usize = VHGT_BASE_LENGTH + SAMPLE_COUNT + VHGT_PADDING_LENGTH;

/// The length of a `VNML` subrecord.
pub const VNML_LENGTH: usize = SAMPLE_COUNT * NORMAL_COMPONENT_LENGTH;

/// The length of a `VCLR` subrecord.
pub const VCLR_LENGTH: usize = SAMPLE_COUNT * COLOR_COMPONENT_LENGTH;

/// The four-byte float at the start of `VHGT`.
const VHGT_BASE_LENGTH: usize = 4;

/// The three unused bytes at the end of `VHGT`.
const VHGT_PADDING_LENGTH: usize = 3;

/// The number of signed bytes in one normal.
const NORMAL_COMPONENT_LENGTH: usize = 3;

/// The number of unsigned bytes in one colour.
const COLOR_COMPONENT_LENGTH: usize = 3;

/// The divisor that maps a signed normal byte to -1..1.
const NORMAL_SCALE: f32 = 127.0;

/// The divisor that maps an unsigned colour byte to 0..1.
const COLOR_SCALE: f32 = 255.0;

/// Height deltas and the base are stored in units of eight world units.
const HEIGHT_SCALE: f32 = 8.0;

/// Vertex colours are opaque.
const FULL_ALPHA: f32 = 1.0;

/// A straight-up normal used when a cell has none.
pub const UP_NORMAL: Vector3 = Vector3 {
    x: 0.0,
    y: 0.0,
    z: 1.0,
};

/// A row and column in the 33x33 cell grid.
///
/// Row 0 is the south edge and column 0 is the west edge.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GridPoint {
    /// The row, increasing north.
    pub row: usize,

    /// The column, increasing east.
    pub column: usize,
}

impl GridPoint {
    /// Builds a grid point from its row and column.
    #[must_use]
    pub const fn new(row: usize, column: usize) -> Self {
        Self { row, column }
    }

    /// Converts the point to a flat sample index, or `None` when out of range.
    fn sample_index(self) -> Option<usize> {
        if self.row >= GRID_SIDE || self.column >= GRID_SIDE {
            return None;
        }

        self.row
            .checked_mul(GRID_SIDE)
            .and_then(|offset| offset.checked_add(self.column))
    }
}

/// The reconstructed 33x33 height field of one exterior cell.
#[derive(Debug, Clone, PartialEq)]
pub struct HeightGrid {
    samples: Vec<f32>,
}

impl HeightGrid {
    /// Returns the height at a grid point, or `None` when out of range.
    #[must_use]
    pub fn height(&self, point: GridPoint) -> Option<f32> {
        sample(&self.samples, point).copied()
    }

    /// Returns the flat sample array in row-major order.
    #[must_use]
    pub fn samples(&self) -> &[f32] {
        &self.samples
    }

    /// Builds a level grid at one height.
    ///
    /// A cell without a `LAND` heightmap still draws at the worldspace's
    /// default land height, so the fallback is a full 33x33 level patch.
    #[must_use]
    pub fn flat(height: f32) -> Self {
        Self {
            samples: vec![height; SAMPLE_COUNT],
        }
    }

    /// Reconstructs the grid from a `VHGT` payload.
    pub(crate) fn parse(data: &[u8]) -> Result<Self> {
        check_size(Signature::VHGT, data, VHGT_LENGTH)?;

        let base = f32::from_le_bytes([data[0], data[1], data[2], data[3]]);
        let deltas = &data[VHGT_BASE_LENGTH..VHGT_BASE_LENGTH + SAMPLE_COUNT];
        let samples = accumulate_heights(base, deltas);

        Ok(Self { samples })
    }
}

/// Reconstructs heights with the format's row-and-column cumulative rule.
///
/// Each sample is the previous sample plus its signed delta. Within a row the
/// previous sample is the one to the left; at the start of a row it is the
/// first sample of the row above, so the west column accumulates vertically.
/// The reconstructed value is truncated to a whole unit before scaling by 8.
fn accumulate_heights(base: f32, deltas: &[u8]) -> Vec<f32> {
    let mut heights = [0.0f32; SAMPLE_COUNT];
    let mut previous = base;

    for (index, byte) in deltas.iter().enumerate() {
        let delta = i8::from_ne_bytes([*byte]);
        heights[index] = previous + f32::from(delta);

        previous = if (index + 1) % GRID_SIDE == 0 {
            // End of a row: the next row starts from this row's west sample.
            heights[index + 1 - GRID_SIDE]
        } else {
            heights[index]
        };
    }

    for height in &mut heights {
        *height = height.trunc() * HEIGHT_SCALE;
    }

    heights.to_vec()
}

/// The decoded unit normals of one exterior cell.
#[derive(Debug, Clone, PartialEq)]
pub struct NormalGrid {
    samples: Vec<Vector3>,
}

impl NormalGrid {
    /// Returns the normal at a grid point, or `None` when out of range.
    #[must_use]
    pub fn normal(&self, point: GridPoint) -> Option<Vector3> {
        sample(&self.samples, point).copied()
    }

    /// Returns the flat sample array in row-major order.
    #[must_use]
    pub fn samples(&self) -> &[Vector3] {
        &self.samples
    }

    /// Decodes the signed-byte triples in a `VNML` payload.
    pub(crate) fn parse(data: &[u8]) -> Result<Self> {
        check_size(Signature::VNML, data, VNML_LENGTH)?;

        let samples = data
            .chunks_exact(NORMAL_COMPONENT_LENGTH)
            .map(normal)
            .collect();

        Ok(Self { samples })
    }
}

/// Decodes one signed-byte normal triple and normalises it.
fn normal(components: &[u8]) -> Vector3 {
    let x = signed_component(components[0]);
    let y = signed_component(components[1]);
    let z = signed_component(components[2]);
    let length = (x * x + y * y + z * z).sqrt();

    if length <= f32::EPSILON {
        return UP_NORMAL;
    }

    Vector3 {
        x: x / length,
        y: y / length,
        z: z / length,
    }
}

/// Maps a signed byte to the -1..1 normal range.
fn signed_component(byte: u8) -> f32 {
    f32::from(i8::from_ne_bytes([byte])) / NORMAL_SCALE
}

/// An opaque vertex colour with linear 0..1 channels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TerrainColor {
    /// The red channel.
    pub red: f32,

    /// The green channel.
    pub green: f32,

    /// The blue channel.
    pub blue: f32,

    /// The alpha channel.
    pub alpha: f32,
}

impl TerrainColor {
    /// White, used when a cell has no colour data.
    pub const WHITE: Self = Self {
        red: 1.0,
        green: 1.0,
        blue: 1.0,
        alpha: FULL_ALPHA,
    };
}

/// The decoded vertex colours of one exterior cell.
#[derive(Debug, Clone, PartialEq)]
pub struct ColorGrid {
    samples: Vec<TerrainColor>,
}

impl ColorGrid {
    /// Returns the colour at a grid point, or `None` when out of range.
    #[must_use]
    pub fn color(&self, point: GridPoint) -> Option<TerrainColor> {
        sample(&self.samples, point).copied()
    }

    /// Returns the flat sample array in row-major order.
    #[must_use]
    pub fn samples(&self) -> &[TerrainColor] {
        &self.samples
    }

    /// Decodes the unsigned-byte triples in a `VCLR` payload.
    pub(crate) fn parse(data: &[u8]) -> Result<Self> {
        check_size(Signature::VCLR, data, VCLR_LENGTH)?;

        let samples = data
            .chunks_exact(COLOR_COMPONENT_LENGTH)
            .map(color)
            .collect();

        Ok(Self { samples })
    }
}

/// Decodes one unsigned-byte colour triple.
fn color(components: &[u8]) -> TerrainColor {
    TerrainColor {
        red: f32::from(components[0]) / COLOR_SCALE,
        green: f32::from(components[1]) / COLOR_SCALE,
        blue: f32::from(components[2]) / COLOR_SCALE,
        alpha: FULL_ALPHA,
    }
}

/// Returns the sample at a grid point, or `None` when out of range.
fn sample<T>(samples: &[T], point: GridPoint) -> Option<&T> {
    let index = point.sample_index()?;

    samples.get(index)
}

/// Rejects a fixed-size payload with the wrong length.
fn check_size(signature: Signature, data: &[u8], expected: usize) -> Result<()> {
    if data.len() == expected {
        return Ok(());
    }

    Err(TerrainError::BadSubrecordSize {
        signature,
        expected,
        actual: data.len(),
    })
}
