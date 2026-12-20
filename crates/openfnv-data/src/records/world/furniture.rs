//! Furniture base records (`FURN`): model, bounds, marker flags and script.

use openfnv_core::FormId;
use openfnv_formats_esm::Signature;

use crate::signature::{EDID, FULL, MNAM, MODL, OBND, SCRI};
use crate::{bytes, error::Result, records::world::bounds::ObjectBounds};

/// Decoded `FURN` furniture base record.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Furniture {
    /// Editor ID from `EDID`.
    pub editor_id: Option<String>,

    /// Display name from `FULL`.
    pub name: Option<String>,

    /// Model path from `MODL`.
    pub model: Option<String>,

    /// Local object bounds from `OBND`, when present.
    pub bounds: Option<ObjectBounds>,

    /// Raw furniture marker flags from `MNAM`.
    pub marker_flags: Vec<u8>,

    /// Attached script form from `SCRI`, when present.
    pub script: Option<FormId>,
}

impl Furniture {
    /// Decodes a `FURN` subrecord stream.
    pub fn decode<'a>(subrecords: impl IntoIterator<Item = (Signature, &'a [u8])>) -> Result<Self> {
        let mut value = Self::default();

        for (field, payload) in subrecords {
            match field {
                EDID => value.editor_id = Some(bytes::text(field, payload)?),
                FULL => value.name = Some(bytes::text(field, payload)?),
                MODL => value.model = Some(bytes::text(field, payload)?),
                OBND => value.bounds = Some(ObjectBounds::decode(field, payload)?),
                MNAM => value.marker_flags = payload.to_vec(),
                SCRI => {
                    value.script = Some(FormId::from_raw(bytes::u32_value(field, payload)?));
                }
                _ => {}
            }
        }

        Ok(value)
    }
}
