//! Fixed-size and text decoding helpers for subrecord payloads.

use openfnv_formats_esm::Signature;

use crate::error::{DataError, Result};

/// Reads a NUL-terminated UTF-8 string.
///
/// A missing terminator is accepted; the whole payload is decoded.
pub(crate) fn text(signature: Signature, data: &[u8]) -> Result<String> {
    std::str::from_utf8(until_nul(data))
        .map(str::to_owned)
        .map_err(|_| DataError::InvalidText { signature })
}

/// Returns the bytes before the first NUL terminator.
fn until_nul(data: &[u8]) -> &[u8] {
    let end = data
        .iter()
        .position(|byte| *byte == 0)
        .unwrap_or(data.len());

    data.get(..end).unwrap_or(data)
}

/// Reads NUL-terminated text with invalid UTF-8 replaced for diagnostics.
///
/// Source text can carry legacy-encoded comment bytes and is never executed.
pub(crate) fn text_lossy(data: &[u8]) -> String {
    String::from_utf8_lossy(until_nul(data)).into_owned()
}

/// Reads the low byte of a flag word, accepting the one- and four-byte forms.
pub(crate) fn flag(data: &[u8]) -> u8 {
    data.first().copied().unwrap_or(0)
}

/// Reads a little-endian `i32` from a payload of exactly four bytes.
pub(crate) fn i32_value(signature: Signature, data: &[u8]) -> Result<i32> {
    let bytes = fixed::<4>(signature, data)?;

    Ok(i32::from_le_bytes(bytes))
}

/// Reads a little-endian `u32` from a payload of exactly four bytes.
pub(crate) fn u32_value(signature: Signature, data: &[u8]) -> Result<u32> {
    let bytes = fixed::<4>(signature, data)?;

    Ok(u32::from_le_bytes(bytes))
}

/// Reads a little-endian `f32` from a payload of exactly four bytes.
pub(crate) fn f32_value(signature: Signature, data: &[u8]) -> Result<f32> {
    let bytes = fixed::<4>(signature, data)?;

    Ok(f32::from_le_bytes(bytes))
}

/// Reads the two signed grid words from an `XCLC` payload.
///
/// Retail files use eight-byte and twelve-byte forms; the last four bytes of
/// the longer form are not part of the grid.
pub(crate) fn grid(signature: Signature, data: &[u8]) -> Result<(i32, i32)> {
    if data.len() < 8 {
        return Err(DataError::WrongSize {
            signature,
            size: data.len(),
            expected: 8,
        });
    }

    let x = i32_value(signature, data.get(..4).unwrap_or_default())?;
    let y = i32_value(signature, data.get(4..8).unwrap_or_default())?;

    Ok((x, y))
}

/// Reads six little-endian floats: position then rotation.
pub(crate) fn transform(signature: Signature, data: &[u8]) -> Result<[f32; 6]> {
    f32_array(signature, data)
}

/// Reads a fixed-size array of little-endian floats.
pub(crate) fn f32_array<const N: usize>(signature: Signature, data: &[u8]) -> Result<[f32; N]> {
    let expected = N * 4;

    if data.len() != expected {
        return Err(DataError::WrongSize {
            signature,
            size: data.len(),
            expected,
        });
    }

    let mut values = [0.0f32; N];

    for (index, value) in values.iter_mut().enumerate() {
        let start = index * 4;
        let chunk = data.get(start..start + 4).ok_or(DataError::WrongSize {
            signature,
            size: data.len(),
            expected,
        })?;

        *value = f32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]);
    }

    Ok(values)
}

/// Reads exactly `N` bytes or reports the stored length.
fn fixed<const N: usize>(signature: Signature, data: &[u8]) -> Result<[u8; N]> {
    data.try_into().map_err(|_| DataError::WrongSize {
        signature,
        size: data.len(),
        expected: N,
    })
}
