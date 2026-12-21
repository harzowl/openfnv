//! Landscape heights, normals, colours and texture layers.

use std::ops::{Deref, DerefMut};

use openfnv_core::FormId;
use openfnv_formats_esm::Signature;

mod grid;

use crate::bytes::uni32_value;
use crate::error::{DataError, Result};
use crate::signature::{ATXT, BTXT, DATA, VTXT};

pub(super) use crate::signature::{VCLR, VHGT, VNML};

pub use grid::{ColorGrid, HeightGrid, NormalGrid};

/// The height unit stored by the format.
pub(super) const HEIGHT_SCALE: f32 = 8.0;

/// The divisor that maps a signed byte to the `-1..1` normal range.
pub(super) const NORMAL_SCALE: f32 = 127.0;

/// The offset of the first height delta in `VHGT`.
pub(super) const VHGT_BASE: usize = 4;

/// The stored length of `VHGT`.
pub(super) const VHGT_LENGTH: usize = VHGT_BASE + HeightGrid::sample_count() + 3;

/// The stored length of `VNML`.
pub(super) const VNML_LENGTH: usize = HeightGrid::sample_count() * 3;

/// The stored length of `VCLR`.
pub(super) const VCLR_LENGTH: usize = HeightGrid::sample_count() * 3;

/// The stored length of one `VTXT` entry.
const VTXT_ENTRY: usize = 8;

/// The offset of the layer number in an eight-byte `ATXT`.
const ATXT_LAYER: usize = 6;

/// The highest alpha layer the original engine addresses.
const MAX_ALPHA_LAYER: u16 = 5;

/// Opacity threshold above which a stored alpha weight is treated as a percentage.
const PERCENT_WEIGHT_THRESHOLD: f32 = 1.0;

/// Divisor applied to percentage-encoded alpha weights on load.
const PERCENT_WEIGHT_DIVISOR: f32 = 100.0;

/// The presence bits in the `LAND` data field.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct LandscapeFlags {
    /// The raw presence word.
    raw: u32,
}

impl LandscapeFlags {
    /// The height and normal presence bit.
    const HEIGHTS: u32 = 0x0001;

    /// The vertex-colour presence bit.
    const COLORS: u32 = 0x0002;

    /// The texture-layer presence bit.
    const TEXTURES: u32 = 0x0004;

    /// No bits are masked; unknown bits are preserved.
    #[must_use]
    pub const fn from_raw(raw: u32) -> Self {
        Self { raw }
    }

    /// Returns the raw presence word from `DATA`.
    ///
    /// Unknown bits are preserved so a decode and re-encode round trip does not
    /// drop flags this reader does not interpret.
    #[must_use]
    pub const fn raw(self) -> u32 {
        self.raw
    }

    /// True when `VHGT` and `VNML` are expected in the record.
    #[must_use]
    pub const fn has_heights(self) -> bool {
        self.raw & Self::HEIGHTS != 0
    }

    /// True when `VCLR` is expected in the record.
    #[must_use]
    pub const fn has_colors(self) -> bool {
        self.raw & Self::COLORS != 0
    }

    /// True when `BTXT` or `ATXT` layers are expected.
    #[must_use]
    pub const fn has_textures(self) -> bool {
        self.raw & Self::TEXTURES != 0
    }
}

/// One quarter of a cell's terrain, ordered south to north and west to east.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Quadrant {
    /// South-west, raw index zero.
    BottomLeft,

    /// South-east, raw index one.
    BottomRight,

    /// North-west, raw index two.
    TopLeft,

    /// North-east, raw index three.
    TopRight,
}

impl Quadrant {
    /// Number of samples along one quadrant edge.
    const SAMPLE_SIDE: usize = 17;

    /// Number of samples in one quadrant sample grid.
    const SAMPLE_COUNT: usize = Self::SAMPLE_SIDE * Self::SAMPLE_SIDE;

    /// Every quadrant, south row first and west column first.
    pub const ALL: [Self; 4] = [
        Self::BottomLeft,
        Self::BottomRight,
        Self::TopLeft,
        Self::TopRight,
    ];

    /// Decodes the raw quadrant byte.
    pub const fn from_raw(raw: u8) -> Result<Self> {
        match raw {
            0 => Ok(Self::BottomLeft),
            1 => Ok(Self::BottomRight),
            2 => Ok(Self::TopLeft),
            3 => Ok(Self::TopRight),
            quadrant => Err(DataError::InvalidQuadrant { quadrant }),
        }
    }

    /// File order index, also the `BTXT`/`ATXT` quadrant byte.
    #[must_use]
    pub const fn index(self) -> u8 {
        match self {
            Self::BottomLeft => 0,
            Self::BottomRight => 1,
            Self::TopLeft => 2,
            Self::TopRight => 3,
        }
    }

    /// Returns the north-south quadrant row.
    #[must_use]
    pub const fn row(self) -> usize {
        (self.index() / 2) as usize
    }

    /// Returns the west-east quadrant column.
    #[must_use]
    pub const fn column(self) -> usize {
        (self.index() % 2) as usize
    }

    /// Returns the number of samples along one quadrant edge.
    #[must_use]
    pub const fn sample_side() -> usize {
        Self::SAMPLE_SIDE
    }

    /// Returns the number of samples in one quadrant sample grid.
    #[must_use]
    pub const fn sample_count() -> usize {
        Self::SAMPLE_COUNT
    }

    /// Returns the first cell-grid sample of this quadrant.
    #[must_use]
    pub const fn start(self) -> QuadrantStart {
        QuadrantStart {
            column: self.column() * (Self::SAMPLE_SIDE - 1),
            row: self.row() * (Self::SAMPLE_SIDE - 1),
        }
    }
}

/// First cell-grid sample offset of one terrain quadrant.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct QuadrantStart {
    /// Sample column on the 33 by 33 cell grid.
    pub column: usize,

    /// Sample row on the 33 by 33 cell grid.
    pub row: usize,
}

/// One `BTXT` base texture.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BaseLayer {
    /// `LTEX` form that supplies this layer's texture set.
    pub texture: FormId,

    /// The quadrant the texture covers.
    pub quadrant: Quadrant,
}

/// One sparse `VTXT` weight.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VertexWeight {
    /// The vertex index in the quadrant's 17 by 17 grid.
    pub vertex: u16,

    /// Blend weight for this layer as stored in `BTXT`/`ATXT`.
    pub opacity: f32,
}

/// Layer index and sparse painted weights of one alpha terrain layer.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AlphaLayerCoverage {
    /// The layer number within the quadrant.
    pub layer: i16,

    /// Sparse weights, one per painted vertex.
    pub weights: Vec<VertexWeight>,
}

/// One `ATXT` alpha texture and its weights.
#[derive(Debug, Clone, PartialEq)]
pub struct AlphaLayer {
    /// `LTEX` form that supplies this layer's texture set.
    pub texture: FormId,

    /// The quadrant the texture covers.
    pub quadrant: Quadrant,

    /// Layer index and painted vertex weights.
    pub coverage: AlphaLayerCoverage,
}

impl Deref for AlphaLayer {
    type Target = AlphaLayerCoverage;

    fn deref(&self) -> &Self::Target {
        &self.coverage
    }
}

impl DerefMut for AlphaLayer {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.coverage
    }
}

/// A decoded `LAND` record.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Landscape {
    /// Presence bits from `DATA`.
    pub flags: LandscapeFlags,

    /// Reconstructed heights from `VHGT`.
    pub heights: Option<HeightGrid>,

    /// Vertex normals from `VNML`.
    pub normals: Option<NormalGrid>,

    /// Vertex colours from `VCLR`.
    pub colors: Option<ColorGrid>,

    /// Base textures from `BTXT`.
    pub base_layers: Vec<BaseLayer>,

    /// Alpha textures and weights from `ATXT` and `VTXT`.
    pub alpha_layers: Vec<AlphaLayer>,
}

impl Landscape {
    /// Decodes a `LAND` subrecord stream.
    pub fn decode<'a>(
        subrecords: impl IntoIterator<Item = crate::RecordField<'a>>,
    ) -> Result<Self> {
        let mut landscape = Self::default();

        for crate::RecordField { signature, data } in subrecords {
            landscape.apply(signature, data)?;
        }

        Ok(landscape)
    }

    /// Applies one subrecord; unknown signatures are ignored.
    fn apply(&mut self, signature: Signature, data: &[u8]) -> Result<()> {
        match signature {
            DATA => self.flags = LandscapeFlags::from_raw(uni32_value(signature, data)?),
            VHGT => self.heights = Some(HeightGrid::decode(data)?),
            VNML => self.normals = Some(NormalGrid::decode(data)?),
            VCLR => self.colors = Some(ColorGrid::decode(data)?),
            BTXT => self.base_layers.push(base_layer(data)?),
            ATXT => self.alpha_layers.push(alpha_layer(data)?),
            VTXT => append_weights(self.alpha_layers.last_mut(), data)?,
            _ => {}
        }

        Ok(())
    }
}

/// Decodes one eight-byte `BTXT`.
fn base_layer(data: &[u8]) -> Result<BaseLayer> {
    check_size(BTXT, data, 8)?;

    Ok(BaseLayer {
        texture: FormId::from_raw(uni32_value(BTXT, &data[..4])?),
        quadrant: Quadrant::from_raw(data[4])?,
    })
}

/// Decodes one eight-byte `ATXT`, clamping oversized layer numbers.
fn alpha_layer(data: &[u8]) -> Result<AlphaLayer> {
    check_size(ATXT, data, 8)?;

    let layer = u16::from_le_bytes([data[ATXT_LAYER], data[ATXT_LAYER + 1]]).min(MAX_ALPHA_LAYER);
    let layer = i16::try_from(layer).unwrap_or_default();

    Ok(AlphaLayer {
        texture: FormId::from_raw(uni32_value(ATXT, &data[..4])?),
        quadrant: Quadrant::from_raw(data[4])?,
        coverage: AlphaLayerCoverage {
            layer,
            weights: Vec::new(),
        },
    })
}

/// Appends the weights of a `VTXT` to the alpha layer it follows.
fn append_weights(layer: Option<&mut AlphaLayer>, data: &[u8]) -> Result<()> {
    let Some(layer) = layer else {
        return Ok(());
    };

    if !data.len().is_multiple_of(VTXT_ENTRY) {
        return Err(DataError::wrong_size(VTXT, data.len(), VTXT_ENTRY));
    }

    for entry in data.as_chunks::<VTXT_ENTRY>().0 {
        let vertex = u16::from_le_bytes([entry[0], entry[1]]);

        if usize::from(vertex) >= Quadrant::sample_count() {
            return Err(DataError::InvalidWeight { vertex });
        }

        let mut opacity = f32::from_le_bytes([entry[4], entry[5], entry[6], entry[7]]);

        if opacity > PERCENT_WEIGHT_THRESHOLD {
            opacity /= PERCENT_WEIGHT_DIVISOR;
        }

        layer
            .coverage
            .weights
            .push(VertexWeight { vertex, opacity });
    }

    Ok(())
}

/// Checks a subrecord length exactly.
pub(super) fn check_size(signature: Signature, data: &[u8], expected: usize) -> Result<()> {
    if data.len() == expected {
        Ok(())
    } else {
        Err(DataError::wrong_size(signature, data.len(), expected))
    }
}
