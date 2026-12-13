//! Height, normal and colour grids decoded from `LAND` subrecords.

use super::{
    GRID_SIDE, HEIGHT_SCALE, NORMAL_SCALE, Result, SAMPLE_COUNT, VCLR, VCLR_LENGTH, VHGT,
    VHGT_BASE, VHGT_LENGTH, VNML, VNML_LENGTH, check_size,
};
use openfnv_formats_esm::Signature;

use crate::bytes::f32_value;

/// The reconstructed height field of one cell.
#[derive(Debug, Clone, PartialEq)]
pub struct HeightGrid {
    /// Row-major samples, south row first.
    samples: Vec<f32>,
}

impl HeightGrid {
    /// Returns the height at a column and row, or `None` when out of range.
    #[must_use]
    pub fn height(&self, column: usize, row: usize) -> Option<f32> {
        sample(&self.samples, column, row)
    }

    /// Returns the row-major samples.
    #[must_use]
    pub fn samples(&self) -> &[f32] {
        &self.samples
    }

    /// Reconstructs the grid from a `VHGT` payload.
    pub fn decode(data: &[u8]) -> Result<Self> {
        check_size(VHGT, data, VHGT_LENGTH)?;

        let base = f32_value(VHGT, &data[..VHGT_BASE])?;
        let mut samples = vec![0.0; SAMPLE_COUNT];
        let mut previous = base;

        for (index, byte) in data[VHGT_BASE..VHGT_BASE + SAMPLE_COUNT].iter().enumerate() {
            let height = previous + f32::from(i8::from_ne_bytes([*byte]));
            samples[index] = height;
            previous = if (index + 1) % GRID_SIDE == 0 {
                samples[index + 1 - GRID_SIDE]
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
    samples: Vec<[f32; 3]>,
}

impl NormalGrid {
    /// Returns the normal at a column and row, or `None` when out of range.
    #[must_use]
    pub fn normal(&self, column: usize, row: usize) -> Option<[f32; 3]> {
        sample(&self.samples, column, row)
    }

    /// Returns the row-major samples.
    #[must_use]
    pub fn samples(&self) -> &[[f32; 3]] {
        &self.samples
    }

    /// Decodes the signed-byte triples in a `VNML` payload.
    pub fn decode(data: &[u8]) -> Result<Self> {
        check_size(VNML, data, VNML_LENGTH)?;

        let samples = data.as_chunks::<3>().0.iter().map(unit_normal).collect();

        Ok(Self { samples })
    }
}

/// Decodes one signed-byte normal and normalises it.
fn unit_normal(components: &[u8; 3]) -> [f32; 3] {
    let axis = |byte: u8| f32::from(i8::from_ne_bytes([byte])) / NORMAL_SCALE;
    let normal = [
        axis(components[0]),
        axis(components[1]),
        axis(components[2]),
    ];
    let length = (normal[0] * normal[0] + normal[1] * normal[1] + normal[2] * normal[2]).sqrt();

    if length <= f32::EPSILON {
        return [0.0, 0.0, 1.0];
    }

    [normal[0] / length, normal[1] / length, normal[2] / length]
}

/// The decoded vertex colours of one cell.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ColorGrid {
    /// Row-major opaque colours, south row first.
    samples: Vec<[u8; 4]>,
}

impl ColorGrid {
    /// Returns the colour at a column and row, or `None` when out of range.
    #[must_use]
    pub fn color(&self, column: usize, row: usize) -> Option<[u8; 4]> {
        sample(&self.samples, column, row)
    }

    /// Returns the row-major samples.
    #[must_use]
    pub fn samples(&self) -> &[[u8; 4]] {
        &self.samples
    }

    /// Decodes the unsigned-byte triples in a `VCLR` payload.
    pub fn decode(data: &[u8]) -> Result<Self> {
        check_size(VCLR, data, VCLR_LENGTH)?;

        Ok(Self {
            samples: triples(VCLR, data, VCLR_LENGTH, |channels| {
                [channels[0], channels[1], channels[2], 0xff]
            })?,
        })
    }
}

/// Returns one sample by column and row.
fn sample<T: Copy>(samples: &[T], column: usize, row: usize) -> Option<T> {
    if column >= GRID_SIDE || row >= GRID_SIDE {
        return None;
    }

    samples.get(row * GRID_SIDE + column).copied()
}

/// Decodes a length-checked stream of three-byte samples.
fn triples<T>(
    signature: Signature,
    data: &[u8],
    expected: usize,
    map: impl Fn(&[u8; 3]) -> T,
) -> Result<Vec<T>> {
    check_size(signature, data, expected)?;

    Ok(data.as_chunks::<3>().0.iter().map(map).collect())
}
