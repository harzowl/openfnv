//! Shared decoding for container and leveled-list `COED` extra data.

use openfnv_core::FormId;
use openfnv_formats_esm::Signature;

use crate::bytes::{f32_value, u32_value};
use crate::error::{DataError, Result};

/// Decodes one `COED` owner, secondary word and condition fraction.
pub(crate) fn decode(signature: Signature, data: &[u8]) -> Result<(Option<FormId>, u32, f32)> {
    if data.len() < 12 {
        return Err(DataError::WrongSize {
            signature,
            size: data.len(),
            expected: 12,
        });
    }

    let owner = u32_value(signature, data.get(..4).unwrap_or_default())?;
    let extra = u32_value(signature, data.get(4..8).unwrap_or_default())?;
    let condition = f32_value(signature, data.get(8..12).unwrap_or_default())?;

    Ok((
        (owner != 0).then(|| FormId::from_raw(owner)),
        extra,
        condition,
    ))
}
