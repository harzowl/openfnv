//! Static model records shared by object types with a placed model component.

use openfnv_formats_esm::Signature;

use crate::bytes::{text, u32_value};
use crate::error::Result;
use crate::records::world::bounds::ObjectBounds;
use crate::signature::{EDID, MODL, OBND, SCRI};

/// A placed object model; statics, doors, activators, terminals and other
/// model-bearing object records reuse the same fields.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Static {
    /// Editor ID from `EDID`.
    pub editor_id: Option<String>,

    /// Model path from `MODL`.
    pub model: Option<String>,

    /// Attached script form from `SCRI`, when present.
    pub script: Option<openfnv_core::FormId>,

    /// Local object bounds from `OBND`, when present.
    pub bounds: Option<ObjectBounds>,
}

impl Static {
    /// Decodes a `STAT` subrecord stream.
    pub fn decode<'a>(fields: impl IntoIterator<Item = (Signature, &'a [u8])>) -> Result<Self> {
        let mut value = Self::default();

        for (signature, data) in fields {
            match signature {
                EDID => value.editor_id = Some(text(signature, data)?),
                MODL => value.model = Some(text(signature, data)?),
                SCRI => {
                    value.script = Some(openfnv_core::FormId::from_raw(u32_value(signature, data)?))
                }
                OBND => value.bounds = Some(ObjectBounds::decode(signature, data)?),
                _ => {}
            }
        }

        Ok(value)
    }
}
