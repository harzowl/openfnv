//! Armor addon naming records referenced by item biped model lists.

use openfnv_formats_esm::Signature;

use crate::bytes::{text, u32_value};
use crate::error::Result;
use crate::signature::{BMDT, EDID, FULL, MOD3, MODL};

/// Display naming fields of an `ARMA` armor addon record.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ArmorAddon {
    /// Editor ID from `EDID`.
    pub editor_id: Option<String>,

    /// Display name from `FULL`.
    pub name: Option<String>,

    /// Male biped model path from `MODL`.
    pub biped_model: Option<String>,

    /// Female biped model path from `MOD3`.
    pub female_biped_model: Option<String>,

    /// Biped slot bit mask from `BMDT`.
    pub biped_slots: u32,
}

impl ArmorAddon {
    /// Decodes an `ARMA` subrecord stream.
    pub fn decode<'a>(fields: impl IntoIterator<Item = (Signature, &'a [u8])>) -> Result<Self> {
        let mut addon = Self::default();

        for (subrecord, payload) in fields {
            match subrecord {
                EDID => addon.editor_id = Some(text(subrecord, payload)?),
                FULL => addon.name = Some(text(subrecord, payload)?),
                MODL => addon.biped_model = Some(text(subrecord, payload)?),
                MOD3 => addon.female_biped_model = Some(text(subrecord, payload)?),
                BMDT => addon.biped_slots = u32_value(BMDT, payload.get(..4).unwrap_or_default())?,
                _ => {}
            }
        }

        Ok(addon)
    }
}
