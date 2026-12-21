//! Hair style and eye colour records used by character appearance.

use crate::bytes::{flag, text};
use crate::error::Result;
use crate::signature::{DATA, EDID, FULL, ICON, MODL};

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
    pub fn decode<'a>(fields: impl IntoIterator<Item = crate::RecordField<'a>>) -> Result<Self> {
        let mut hair = Self::default();

        for crate::RecordField { signature, data } in fields {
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
    pub fn decode<'a>(fields: impl IntoIterator<Item = crate::RecordField<'a>>) -> Result<Self> {
        let mut eyes = Self::default();

        for crate::RecordField { signature, data } in fields {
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
