//! Height, normal and colour grids decoded from `LAND` subrecords.

use super::{
    HEIGHT_SCALE, NORMAL_SCALE, Result, VCLR, VCLR_LENGTH, VHGT, VHGT_BASE, VHGT_LENGTH, VNML,
    VNML_LENGTH, check_size,
};
use crate::records::CellGrid;
use openfnv_core::{ByteRgba, Direction, GameUnits};
use openfnv_formats_esm::Signature;

use crate::bytes::f32_value;

/// The reconstructed height field of one cell.
#[derive(Debug, Clone, PartialEq)]
pub struct HeightGrid {
    /// Row-major samples, south row first.
    samples: Vec<f32>,
}

impl HeightGrid {
    /// Number of samples along one cell edge.
    const SIDE: usize = 33;

    /// Number of samples in one cell height grid.
    const SAMPLE_COUNT: usize = Self::SIDE * Self::SIDE;

    /// Distance between neighbouring samples in world units.
    const SAMPLE_SPACING: f32 = 128.0;

    /// Returns the number of samples along one cell edge.
    #[must_use]
    pub const fn side() -> usize {
        Self::SIDE
    }

    /// Returns the number of samples in one cell height grid.
    #[must_use]
    pub const fn sample_count() -> usize {
        Self::SAMPLE_COUNT
    }

    /// Returns the distance between neighbouring samples.
    #[must_use]
    pub const fn sample_spacing() -> GameUnits {
        GameUnits::new(Self::SAMPLE_SPACING)
    }

    /// Returns the height at a column and row, or `None` when out of range.
    #[must_use]
    pub fn height(&self, column: usize, row: usize) -> Option<f32> {
        sample(&self.samples, column, row)
    }

    /// Row-major samples, exposed for bulk upload.
    #[must_use]
    pub fn samples(&self) -> &[f32] {
        &self.samples
    }

    /// Samples the grid bilinearly at a cell-local point.
    ///
    /// `x` and `y` are world units from the cell's south-west corner, in
    /// `0..=CellGrid::world_size()`. Returns `None` outside the cell.
    #[must_use]
    pub fn sample(&self, x: GameUnits, y: GameUnits) -> Option<f32> {
        let x = x.value();
        let y = y.value();
        let cell_size = CellGrid::world_size().value();

        if !x.is_finite() || !y.is_finite() || x < 0.0 || y < 0.0 {
            return None;
        }

        if x > cell_size || y > cell_size {
            return None;
        }

        let max = (Self::SIDE - 1) as f32;
        let column = (x / Self::SAMPLE_SPACING).clamp(0.0, max);
        let row = (y / Self::SAMPLE_SPACING).clamp(0.0, max);
        let left = column.floor().min(max - 1.0) as usize;
        let lower = row.floor().min(max - 1.0) as usize;
        let tx = column - left as f32;
        let ty = row - lower as f32;
        let south_west = self.height(left, lower)?;
        let south_east = self.height(left + 1, lower)?;
        let north_west = self.height(left, lower + 1)?;
        let north_east = self.height(left + 1, lower + 1)?;
        let south = south_west + (south_east - south_west) * tx;
        let north = north_west + (north_east - north_west) * tx;

        Some(south + (north - south) * ty)
    }

    /// Reconstructs the grid from a `VHGT` payload.
    pub fn decode(data: &[u8]) -> Result<Self> {
        check_size(VHGT, data, VHGT_LENGTH)?;

        let base = f32_value(VHGT, &data[..VHGT_BASE])?;
        let mut samples = vec![0.0; Self::SAMPLE_COUNT];
        let mut previous = base;

        for (index, byte) in data[VHGT_BASE..VHGT_BASE + Self::SAMPLE_COUNT]
            .iter()
            .enumerate()
        {
            let height = previous + f32::from(i8::from_ne_bytes([*byte]));
            samples[index] = height;
            previous = if (index + 1) % Self::SIDE == 0 {
                samples[index + 1 - Self::SIDE]
            } else {
                height
            };
        }

        for sample in &mut samples {
            *sample = (*sample).trunc() * HEIGHT_SCALE;
        }

        Ok(Self { samples })
    }
}

/// The decoded unit normals of one cell.
#[derive(Debug, Clone, PartialEq)]
pub struct NormalGrid {
    /// Row-major samples, south row first.
    samples: Vec<Direction>,
}

impl NormalGrid {
    /// Returns the normal at a column and row, or `None` when out of range.
    #[must_use]
    pub fn normal(&self, column: usize, row: usize) -> Option<Direction> {
        sample(&self.samples, column, row)
    }

    /// Row-major samples; every direction is unit length.
    #[must_use]
    pub fn samples(&self) -> &[Direction] {
        &self.samples
    }

    /// Decodes the signed-byte triples in a `VNML` payload.
    pub fn decode(data: &[u8]) -> Result<Self> {
        check_size(VNML, data, VNML_LENGTH)?;

        let samples = data
            .as_chunks::<3>()
            .0
            .iter()
            .map(|chunk| unit_normal(chunk.as_slice()))
            .collect();

        Ok(Self { samples })
    }
}

/// Decodes one signed-byte normal and normalises it.
fn unit_normal(components: &[u8]) -> Direction {
    let axis = |index: usize| {
        let byte = components.get(index).copied().unwrap_or_default();

        f32::from(i8::from_ne_bytes([byte])) / NORMAL_SCALE
    };
    let normal = Direction::new(axis(0), axis(1), axis(2));
    let length = (normal.x * normal.x + normal.y * normal.y + normal.z * normal.z).sqrt();

    if length <= f32::EPSILON {
        return Direction::z_axis();
    }

    Direction::new(normal.x / length, normal.y / length, normal.z / length)
}

/// The decoded vertex colours of one cell.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ColorGrid {
    /// Row-major opaque colours, south row first.
    samples: Vec<ByteRgba>,
}

impl ColorGrid {
    /// Returns the colour at a column and row, or `None` when out of range.
    #[must_use]
    pub fn color(&self, column: usize, row: usize) -> Option<ByteRgba> {
        sample(&self.samples, column, row)
    }

    /// Row-major opaque RGBA samples.
    #[must_use]
    pub fn samples(&self) -> &[ByteRgba] {
        &self.samples
    }

    /// Decodes the unsigned-byte triples in a `VCLR` payload.
    pub fn decode(data: &[u8]) -> Result<Self> {
        check_size(VCLR, data, VCLR_LENGTH)?;

        Ok(Self {
            samples: triples(VCLR, data, VCLR_LENGTH, |channels| {
                ByteRgba::new(channels[0], channels[1], channels[2], 0xff)
            })?,
        })
    }
}

/// Returns one sample, or `None` outside the cell height-grid bounds.
fn sample<T: Copy>(samples: &[T], column: usize, row: usize) -> Option<T> {
    if column >= HeightGrid::side() || row >= HeightGrid::side() {
        return None;
    }

    samples.get(row * HeightGrid::side() + column).copied()
}

/// Decodes a length-checked stream of three-byte samples.
fn triples<T>(
    signature: Signature,
    data: &[u8],
    expected: usize,
    map: impl Fn(&[u8]) -> T,
) -> Result<Vec<T>> {
    check_size(signature, data, expected)?;

    Ok(data
        .as_chunks::<3>()
        .0
        .iter()
        .map(|chunk| map(chunk.as_slice()))
        .collect())
}
