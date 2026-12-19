//! Armor addon naming records referenced by item biped model lists.

use openfnv_formats_esm::Signature;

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
    pub fn decode<'a>(fields: impl IntoIterator<Item = (Signature, &'a [u8])>) -> Result<Self> {
        let mut addon = Self::default();

        for (subrecord, payload) in fields {
            match subrecord {
                EDID => addon.editor_id = Some(text(subrecord, payload)?),
                FULL => addon.name = Some(text(subrecord, payload)?),
                _ => {}
            }
        }

        Ok(addon)
    }
}
