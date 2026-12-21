//! Static model records shared by statics, doors and activators.

use crate::bytes::{text, uni32_value};
use crate::error::Result;
use crate::signature::{EDID, MODL, SCRI};

/// A `STAT` model reference; doors and activators reuse the same fields.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Static {
    /// Editor ID from `EDID`.
    pub editor_id: Option<String>,

    /// Model path from `MODL`.
    pub model: Option<String>,

    /// Attached script form from `SCRI`, when present.
    pub script: Option<openfnv_core::FormId>,
}

impl Static {
    /// Decodes a `STAT` subrecord stream.
    pub fn decode<'a>(fields: impl IntoIterator<Item = crate::RecordField<'a>>) -> Result<Self> {
        let mut value = Self::default();

        for crate::RecordField { signature, data } in fields {
            match signature {
                EDID => value.editor_id = Some(text(signature, data)?),
                MODL => value.model = Some(text(signature, data)?),
                SCRI => {
                    value.script = Some(openfnv_core::FormId::from_raw(uni32_value(
                        signature, data,
                    )?))
                }
                _ => {}
            }
        }

        Ok(value)
    }
}
