//! Landscape textures and texture sets.

use openfnv_core::FormId;
use openfnv_formats_esm::Signature;

use crate::bytes::{text, u32_value};
use crate::error::Result;
use crate::signature::{EDID, TNAM, TX00, TX01};

/// An `LTEX` record: editor ID and optional texture set.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LandTexture {
    /// Editor ID from `EDID`.
    pub editor_id: Option<String>,

    /// The texture set from `TNAM`.
    pub texture_set: Option<FormId>,
}

impl LandTexture {
    /// Decodes an `LTEX` subrecord stream.
    pub fn decode<'a>(
        subrecords: impl IntoIterator<Item = crate::RecordField<'a>>,
    ) -> Result<Self> {
        decode_into(subrecords, Self::default(), |value, signature, payload| {
            match signature {
                EDID => value.editor_id = Some(text(signature, payload)?),
                TNAM => value.texture_set = Some(FormId::from_raw(u32_value(signature, payload)?)),
                _ => {}
            }

            Ok(())
        })
    }
}

/// A `TXST` record: editor ID plus diffuse and normal texture paths.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TextureSet {
    /// Editor ID from `EDID`.
    pub editor_id: Option<String>,

    /// Diffuse texture path from `TX00`.
    pub diffuse: Option<String>,

    /// Normal texture path from `TX01`.
    pub normal: Option<String>,
}

impl TextureSet {
    /// Decodes a `TXST` subrecord stream.
    pub fn decode<'a, I>(subrecords: I) -> Result<Self>
    where
        I: IntoIterator<Item = crate::RecordField<'a>>,
    {
        decode_into(subrecords, Self::default(), |set, signature, data| {
            match signature {
                EDID => set.editor_id = Some(text(signature, data)?),
                TX00 => set.diffuse = Some(text(signature, data)?),
                TX01 => set.normal = Some(text(signature, data)?),
                _ => {}
            }

            Ok(())
        })
    }
}

/// Applies every subrecord to a fresh value.
fn decode_into<'a, T>(
    subrecords: impl IntoIterator<Item = crate::RecordField<'a>>,
    mut value: T,
    mut apply: impl FnMut(&mut T, Signature, &'a [u8]) -> Result<()>,
) -> Result<T> {
    for crate::RecordField {
        signature,
        data: payload,
    } in subrecords
    {
        apply(&mut value, signature, payload)?;
    }

    Ok(value)
}
