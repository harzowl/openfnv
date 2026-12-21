//! Fixed-size and text decoding helpers for subrecord payloads.

use openfnv_core::{FormId, Position, Radians};
use openfnv_formats_esm::Signature;

use crate::error::{DataError, Result};
use crate::records::CellGrid;
use crate::rotation::Rotation;
use crate::transform::Transform;

/// Reads a NUL-terminated string, accepting UTF-8 and Windows-1252 bytes.
///
/// A missing terminator is accepted; the whole payload is decoded.
pub(crate) fn text(_signature: Signature, data: &[u8]) -> Result<String> {
    let bytes = until_nul(data);

    if let Ok(value) = std::str::from_utf8(bytes) {
        return Ok(value.to_owned());
    }

    Ok(bytes.iter().map(|byte| windows_1252(*byte)).collect())
}

/// Maps one byte through the Windows-1252 code page.
fn windows_1252(byte: u8) -> char {
    const HIGH: [char; 32] = [
        '\u{20AC}', '\u{0081}', '\u{201A}', '\u{0192}', '\u{201E}', '\u{2026}', '\u{2020}',
        '\u{2021}', '\u{02C6}', '\u{2030}', '\u{0160}', '\u{2039}', '\u{0152}', '\u{008D}',
        '\u{017D}', '\u{008F}', '\u{0090}', '\u{2018}', '\u{2019}', '\u{201C}', '\u{201D}',
        '\u{2022}', '\u{2013}', '\u{2014}', '\u{02DC}', '\u{2122}', '\u{0161}', '\u{203A}',
        '\u{0153}', '\u{009D}', '\u{017E}', '\u{0178}',
    ];

    match byte {
        0x80..=0x9F => HIGH[usize::from(byte - 0x80)],
        _ => char::from(byte),
    }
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
    let bytes = four_bytes(signature, data)?;

    Ok(i32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
}

/// Reads a little-endian `u32` from a payload of exactly four bytes.
pub(crate) fn u32_value(signature: Signature, data: &[u8]) -> Result<u32> {
    let bytes = four_bytes(signature, data)?;

    Ok(u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
}

/// Reads a little-endian `f32` from a payload of exactly four bytes.
pub(crate) fn f32_value(signature: Signature, data: &[u8]) -> Result<f32> {
    let bytes = four_bytes(signature, data)?;

    Ok(f32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
}

/// Reads the two signed grid words from an `XCLC` payload.
///
/// Retail files use eight-byte and twelve-byte forms; the last four bytes of
/// the longer form are not part of the grid.
pub(crate) fn grid(signature: Signature, data: &[u8]) -> Result<CellGrid> {
    if data.len() < 8 {
        return Err(DataError::wrong_size(signature, data.len(), 8));
    }

    let x = i32_value(signature, data.get(..4).unwrap_or_default())?;
    let y = i32_value(signature, data.get(4..8).unwrap_or_default())?;

    Ok(CellGrid { x, y })
}

/// Reads six little-endian floats as a world position and rotation.
pub(crate) fn transform(signature: Signature, data: &[u8]) -> Result<Transform> {
    let values = f32_values(signature, data, 6)?;
    let position = Position::new(
        values.first().copied().unwrap_or_default(),
        values.get(1).copied().unwrap_or_default(),
        values.get(2).copied().unwrap_or_default(),
    );
    let rotation = Rotation::new(
        Radians::new(values.get(3).copied().unwrap_or_default()),
        Radians::new(values.get(4).copied().unwrap_or_default()),
        Radians::new(values.get(5).copied().unwrap_or_default()),
    );

    Ok(Transform::new(position, rotation))
}

/// Reads exactly `count` little-endian floats from a payload.
pub(crate) fn f32_values(signature: Signature, data: &[u8], count: usize) -> Result<Vec<f32>> {
    let expected = count * 4;

    if data.len() != expected {
        return Err(DataError::wrong_size(signature, data.len(), expected));
    }

    let mut values = Vec::with_capacity(count);

    for index in 0..count {
        let start = index * 4;
        let chunk = data
            .get(start..start + 4)
            .ok_or_else(|| DataError::wrong_size(signature, data.len(), expected))?;

        values.push(f32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]));
    }

    Ok(values)
}

/// Reads a list of little-endian form links from a subrecord payload.
pub(crate) fn form_links(signature: Signature, data: &[u8]) -> Result<Vec<FormId>> {
    if !data.len().is_multiple_of(4) {
        return Err(DataError::wrong_size(signature, data.len(), 4));
    }

    Ok(data
        .as_chunks::<4>()
        .0
        .iter()
        .map(|chunk| FormId::from_raw(u32::from_le_bytes(*chunk)))
        .collect())
}

/// Returns the four payload bytes of a four-byte field or its mismatch.
fn four_bytes(signature: Signature, data: &[u8]) -> Result<&[u8]> {
    if data.len() == 4 {
        Ok(data)
    } else {
        Err(DataError::wrong_size(signature, data.len(), 4))
    }
}
