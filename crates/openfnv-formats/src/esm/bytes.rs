//! Bounds-checked little-endian reads.

use super::error::{FormatError, Result};
use super::signature::Signature;

/// Reads four bytes as a signature.
pub(crate) fn signature(bytes: &[u8], offset: usize) -> Result<Signature> {
    Ok(Signature::new(array::<4>(bytes, offset)?))
}

/// Reads a little-endian `u16`.
pub(crate) fn u16_le(bytes: &[u8], offset: usize) -> Result<u16> {
    Ok(u16::from_le_bytes(array::<2>(bytes, offset)?))
}

/// Reads a little-endian `u32`.
pub(crate) fn u32_le(bytes: &[u8], offset: usize) -> Result<u32> {
    Ok(u32::from_le_bytes(array::<4>(bytes, offset)?))
}

/// Reads a little-endian `i32`.
pub(crate) fn i32_le(bytes: &[u8], offset: usize) -> Result<i32> {
    Ok(i32::from_le_bytes(array::<4>(bytes, offset)?))
}

/// Reads a little-endian `f32`.
pub(crate) fn f32_le(bytes: &[u8], offset: usize) -> Result<f32> {
    Ok(f32::from_le_bytes(array::<4>(bytes, offset)?))
}

/// Returns a bounds-checked slice.
pub(crate) fn slice(bytes: &[u8], offset: usize, length: usize) -> Result<&[u8]> {
    let end = offset
        .checked_add(length)
        .ok_or(FormatError::UnexpectedEof { offset })?;

    bytes
        .get(offset..end)
        .ok_or(FormatError::UnexpectedEof { offset })
}

/// Reads exactly `N` bytes as an array.
fn array<const N: usize>(bytes: &[u8], offset: usize) -> Result<[u8; N]> {
    slice(bytes, offset, N)?
        .try_into()
        .map_err(|_| FormatError::UnexpectedEof { offset })
}
