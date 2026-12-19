//! Object and trigger primitive bounds shared by world records.

use openfnv_core::{Extents, Position};
use openfnv_formats_esm::Signature;

use crate::bytes::f32_value;
use crate::error::{DataError, Result};

/// Axis-aligned local bounds decoded from a base object's `OBND` subrecord.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ObjectBounds {
    /// Minimum corner in local space.
    pub min: Position,

    /// Maximum corner in local space.
    pub max: Position,
}

impl ObjectBounds {
    /// Decodes six little-endian signed 16-bit extents from `OBND`.
    pub(crate) fn decode(signature: Signature, data: &[u8]) -> Result<Self> {
        if data.len() < 12 {
            return Err(DataError::WrongSize {
                signature,
                size: data.len(),
                expected: 12,
            });
        }

        let word = |offset: usize| i16::from_le_bytes([data[offset], data[offset + 1]]) as f32;

        Ok(Self {
            min: Position::new(word(0), word(2), word(4)),
            max: Position::new(word(6), word(8), word(10)),
        })
    }

    /// Returns the bounds centre offset from the object origin.
    #[must_use]
    pub fn center(&self) -> Position {
        Position::new(
            (self.min.x + self.max.x) * 0.5,
            (self.min.y + self.max.y) * 0.5,
            (self.min.z + self.max.z) * 0.5,
        )
    }

    /// Returns the positive half extents around [`Self::center`].
    #[must_use]
    pub fn half_extents(&self) -> Extents {
        Extents::new(
            (self.max.x - self.min.x).abs() * 0.5,
            (self.max.y - self.min.y).abs() * 0.5,
            (self.max.z - self.min.z).abs() * 0.5,
        )
    }
}

/// Collision primitive shape stored in a reference's `XPRM` subrecord.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PrimitiveKind {
    /// No primitive shape.
    None,

    /// Axis-aligned box primitive.
    Box,

    /// Sphere primitive.
    Sphere,

    /// Portal box primitive.
    PortalBox,

    /// Unrecognised primitive type word.
    Unknown,
}

/// Placed-reference primitive bounds decoded from `XPRM`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ReferencePrimitive {
    /// Primitive shape type word.
    pub kind: PrimitiveKind,

    /// Half extents of the primitive box or sphere radius in local space.
    pub half_extents: Extents,
}

impl ReferencePrimitive {
    /// Decodes the 32-byte `XPRM` primitive layout used by transformed triggers.
    pub(crate) fn decode(signature: Signature, data: &[u8]) -> Result<Self> {
        if data.len() < 32 {
            return Err(DataError::WrongSize {
                signature,
                size: data.len(),
                expected: 32,
            });
        }

        let kind = match u32::from_le_bytes([data[28], data[29], data[30], data[31]]) {
            0 => PrimitiveKind::None,
            1 => PrimitiveKind::Box,
            2 => PrimitiveKind::Sphere,
            3 => PrimitiveKind::PortalBox,
            _ => PrimitiveKind::Unknown,
        };

        Ok(Self {
            kind,
            half_extents: Extents::new(
                f32_value(signature, &data[0..4])?,
                f32_value(signature, &data[4..8])?,
                f32_value(signature, &data[8..12])?,
            ),
        })
    }
}
