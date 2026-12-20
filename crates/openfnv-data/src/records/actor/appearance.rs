//! Hair style, eye colour and FaceGen coordinate records used by character appearance.

use openfnv_formats_esm::Signature;

use crate::bytes::{f32_list, flag, text};
use crate::error::Result;
use crate::signature::{DATA, EDID, FGGA, FGGS, FGTS, FULL, ICON, MODL};

/// FaceGen shape and texture coordinate arrays stored by race and actor records.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FaceGenValues {
    /// Symmetric shape coordinates from `FGGS`.
    pub symmetric_shape: Vec<f32>,

    /// Asymmetric shape coordinates from `FGGA`.
    pub asymmetric_shape: Vec<f32>,

    /// Symmetric texture coordinates from `FGTS`.
    pub symmetric_texture: Vec<f32>,
}

impl FaceGenValues {
    /// Applies one `FGGS`, `FGGA` or `FGTS` subrecord, returning whether it matched.
    pub(crate) fn apply_field(&mut self, signature: Signature, data: &[u8]) -> Result<bool> {
        let target = match signature {
            FGGS => &mut self.symmetric_shape,
            FGGA => &mut self.asymmetric_shape,
            FGTS => &mut self.symmetric_texture,
            _ => return Ok(false),
        };
        *target = f32_list(signature, data)?;

        Ok(true)
    }

    /// Returns the element-wise sum of two coordinate sets.
    #[must_use]
    pub fn combined(&self, other: &Self) -> Self {
        Self {
            symmetric_shape: sum_vectors(&self.symmetric_shape, &other.symmetric_shape),
            asymmetric_shape: sum_vectors(&self.asymmetric_shape, &other.asymmetric_shape),
            symmetric_texture: sum_vectors(&self.symmetric_texture, &other.symmetric_texture),
        }
    }
}

/// Sums two coordinate lists, extending the shorter one with zeroes.
fn sum_vectors(left: &[f32], right: &[f32]) -> Vec<f32> {
    let length = left.len().max(right.len());
    let mut values = Vec::with_capacity(length);

    for index in 0..length {
        values.push(
            left.get(index).copied().unwrap_or(0.0) + right.get(index).copied().unwrap_or(0.0),
        );
    }

    values
}

/// A decoded `HAIR` record.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Hair {
    /// Editor ID from `EDID`.
    pub editor_id: Option<String>,

    /// Display name from `FULL`.
    pub name: Option<String>,

    /// Hair mesh model path from `MODL`.
    pub model: Option<String>,

    /// Preview icon path from `ICON`.
    pub icon: Option<String>,

    /// First byte of the `DATA` payload, kept unmodified.
    pub flags: u8,
}

impl Hair {
    /// Decodes a `HAIR` subrecord stream.
    pub fn decode<'a>(fields: impl IntoIterator<Item = (Signature, &'a [u8])>) -> Result<Self> {
        let mut hair = Self::default();

        for (signature, data) in fields {
            match signature {
                EDID => hair.editor_id = Some(text(signature, data)?),
                FULL => hair.name = Some(text(signature, data)?),
                MODL => hair.model = Some(text(signature, data)?),
                ICON => hair.icon = Some(text(signature, data)?),
                DATA => hair.flags = flag(data),
                _ => {}
            }
        }

        Ok(hair)
    }
}

/// A decoded `EYES` record.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Eyes {
    /// Editor ID from `EDID`.
    pub editor_id: Option<String>,

    /// Display name from `FULL`.
    pub name: Option<String>,

    /// Eye texture path from `ICON`.
    pub texture: Option<String>,

    /// First byte of the `DATA` payload, kept unmodified.
    pub flags: u8,
}

impl Eyes {
    /// Decodes an `EYES` subrecord stream.
    pub fn decode<'a>(fields: impl IntoIterator<Item = (Signature, &'a [u8])>) -> Result<Self> {
        let mut eyes = Self::default();

        for (signature, data) in fields {
            match signature {
                EDID => eyes.editor_id = Some(text(signature, data)?),
                FULL => eyes.name = Some(text(signature, data)?),
                ICON => eyes.texture = Some(text(signature, data)?),
                DATA => eyes.flags = flag(data),
                _ => {}
            }
        }

        Ok(eyes)
    }
}
