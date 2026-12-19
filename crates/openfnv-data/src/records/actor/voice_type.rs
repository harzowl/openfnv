//! Voice type records (`VTYP`).

use openfnv_formats_esm::Signature;

use crate::bytes::text;
use crate::error::Result;
use crate::signature::{DNAM, EDID};

/// A decoded `VTYP` record used by actor voice queries.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct VoiceType {
    /// Editor ID from `EDID`.
    pub editor_id: Option<String>,

    /// Whether `DNAM` bit zero allows default dialogue.
    pub allows_default_dialog: bool,

    /// Whether `DNAM` bit one marks a female voice.
    pub is_female: bool,
}

impl VoiceType {
    /// Decodes a `VTYP` subrecord stream.
    pub fn decode<'a>(fields: impl IntoIterator<Item = (Signature, &'a [u8])>) -> Result<Self> {
        let mut voice = Self::default();

        for (signature, data) in fields {
            match signature {
                EDID => voice.editor_id = Some(text(signature, data)?),
                DNAM => {
                    let flags = data.first().copied().unwrap_or(0);
                    voice.allows_default_dialog = flags & 0x01 != 0;
                    voice.is_female = flags & 0x02 != 0;
                }
                _ => {}
            }
        }

        Ok(voice)
    }
}
