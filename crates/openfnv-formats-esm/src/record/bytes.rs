//! Bounds-checked little-endian readers for plugin bytes.

use std::path::Path;

use crate::error::{EsmError, Result};
use crate::record::signature::Signature;

/// Reads a little-endian `u16`; a short buffer reports the offset as EOF.
pub(crate) fn u16_le(bytes: &[u8], offset: usize) -> Result<u16> {
    let raw = slice(bytes, offset, 2)?;

    Ok(u16::from_le_bytes([raw[0], raw[1]]))
}

/// Reads a little-endian `u32`; a short buffer reports the offset as EOF.
pub(crate) fn u32_le(bytes: &[u8], offset: usize) -> Result<u32> {
    let raw = slice(bytes, offset, 4)?;

    Ok(u32::from_le_bytes([raw[0], raw[1], raw[2], raw[3]]))
}

/// Reads a little-endian `u64`; a short buffer reports the offset as EOF.
pub(crate) fn u64_le(bytes: &[u8], offset: usize) -> Result<u64> {
    let raw = slice(bytes, offset, 8)?;

    Ok(u64::from_le_bytes([
        raw[0], raw[1], raw[2], raw[3], raw[4], raw[5], raw[6], raw[7],
    ]))
}

/// Reads a little-endian `f32`; the bits are copied without conversion.
pub(crate) fn f32_le(bytes: &[u8], offset: usize) -> Result<f32> {
    let raw = slice(bytes, offset, 4)?;

    Ok(f32::from_le_bytes([raw[0], raw[1], raw[2], raw[3]]))
}

/// Reads the four-byte signature at `offset`; comparison is byte-exact.
pub(crate) fn signature(bytes: &[u8], offset: usize) -> Result<Signature> {
    let raw = slice(bytes, offset, 4)?;

    Ok(Signature::new([raw[0], raw[1], raw[2], raw[3]]))
}

/// Checked range; overflow and short buffers both become
/// [`EsmError::UnexpectedEof`].
pub(crate) fn slice(bytes: &[u8], offset: usize, length: usize) -> Result<&[u8]> {
    let end = offset
        .checked_add(length)
        .ok_or(EsmError::UnexpectedEof { offset })?;

    bytes
        .get(offset..end)
        .ok_or(EsmError::UnexpectedEof { offset })
}

/// Reads a NUL-terminated string and returns it with the bytes consumed.
///
/// Invalid UTF-8 is replaced rather than rejected.
pub(crate) fn cstring(bytes: &[u8], offset: usize) -> Result<(String, usize)> {
    let remaining = bytes
        .get(offset..)
        .ok_or(EsmError::UnexpectedEof { offset })?;
    let length = remaining
        .iter()
        .position(|byte| *byte == 0)
        .ok_or(EsmError::MissingNul { offset })?;
    let raw = remaining
        .get(..length)
        .ok_or(EsmError::UnexpectedEof { offset })?;
    let text = String::from_utf8_lossy(raw).into_owned();

    Ok((text, length + 1))
}

/// Whole-file read; the plugin indexes records from memory.
pub(crate) fn read_file(path: &Path) -> Result<Vec<u8>> {
    std::fs::read(path).map_err(|source| EsmError::Io {
        path: path.to_path_buf(),
        source,
    })
}
