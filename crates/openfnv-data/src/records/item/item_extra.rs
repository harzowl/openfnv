//! Shared decoding for container and leveled-list `COED` extra data.

use openfnv_core::FormId;
use openfnv_formats_esm::Signature;

use crate::bytes::{f32_value, uni32_value};
use crate::error::{DataError, Result};

/// Decoded `COED` owner, secondary word and condition fraction.
pub(crate) struct ItemExtra {
    /// Owner form from the first word, or `None` when the word is zero.
    pub(crate) owner: Option<FormId>,

    /// Raw second word, either a global form or required faction rank.
    pub(crate) extra: u32,

    /// Condition fraction from the third word.
    pub(crate) condition: f32,
}

impl ItemExtra {
    /// Writes the decoded owner, secondary word and condition into an entry.
    pub(crate) fn apply(
        self,
        owner: &mut Option<FormId>,
        extra: &mut u32,
        condition: &mut Option<f32>,
    ) {
        *owner = self.owner;
        *extra = self.extra;
        *condition = Some(self.condition);
    }
}

impl ItemExtra {
    /// Decodes one `COED` owner, secondary word and condition fraction.
    pub(crate) fn decode(signature: Signature, data: &[u8]) -> Result<Self> {
        if data.len() < 12 {
            return Err(DataError::wrong_size(signature, data.len(), 12));
        }

        let owner = uni32_value(signature, data.get(..4).unwrap_or_default())?;
        let extra = uni32_value(signature, data.get(4..8).unwrap_or_default())?;
        let condition = f32_value(signature, data.get(8..12).unwrap_or_default())?;

        Ok(Self {
            owner: (owner != 0).then(|| FormId::from_raw(owner)),
            extra,
            condition,
        })
    }
}
