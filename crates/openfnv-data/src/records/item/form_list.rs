//! FormID list records used to group inventory items.

use openfnv_core::FormId;
use openfnv_formats_esm::Signature;

use crate::{
    bytes::{text, u32_value},
    error::Result,
    signature::{EDID, LNAM},
};

/// An ordered list of form IDs from an `FLST` record.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FormList {
    /// Editor ID from `EDID`.
    pub editor_id: Option<String>,

    /// Entry forms from `LNAM` in file order.
    pub forms: Vec<FormId>,
}

impl FormList {
    /// Decodes an `FLST` subrecord stream.
    pub fn decode<'a>(fields: impl IntoIterator<Item = (Signature, &'a [u8])>) -> Result<Self> {
        let mut list = Self::default();

        for (signature, data) in fields {
            match signature {
                EDID => list.editor_id = Some(text(signature, data)?),
                LNAM => list
                    .forms
                    .push(FormId::from_raw(u32_value(signature, data)?)),
                _ => {}
            }
        }

        Ok(list)
    }

    /// Returns whether a form appears in the list.
    #[must_use]
    pub fn contains(&self, form: FormId) -> bool {
        self.forms.contains(&form)
    }
}
