//! Armor addon naming records referenced by item biped model lists.

use crate::bytes::text;
use crate::error::Result;
use crate::signature::{EDID, FULL};

/// Display naming fields of an `ARMA` armor addon record.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ArmorAddon {
    /// Editor ID from `EDID`.
    pub editor_id: Option<String>,

    /// Display name from `FULL`.
    pub name: Option<String>,
}

impl ArmorAddon {
    /// Decodes an `ARMA` subrecord stream.
    pub fn decode<'a>(fields: impl IntoIterator<Item = crate::RecordField<'a>>) -> Result<Self> {
        let mut addon = Self::default();

        for crate::RecordField {
            signature: subrecord,
            data: payload,
        } in fields
        {
            match subrecord {
                EDID => addon.editor_id = Some(text(subrecord, payload)?),
                FULL => addon.name = Some(text(subrecord, payload)?),
                _ => {}
            }
        }

        Ok(addon)
    }
}
