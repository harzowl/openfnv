//! Primitive byte readers shared by the archive parser.

use std::io::Read;
use std::path::Path;

use crate::error::{BsaError, invalid};

/// Largest name table accepted from one archive.
///
/// The header's file-name byte count is validated against the archive length
/// before this read, and the fixed 64 MiB cap rejects a table declared larger
/// than any supported retail name list before allocating its buffer.
const MAX_NAME_TABLE_BYTES: usize = 64 * 1024 * 1024;

/// Reads one byte; folder-name and embedded-name lengths use this form.
pub(crate) fn read_u8(reader: &mut impl Read, path: &Path) -> Result<u8, BsaError> {
    let mut bytes = [0u8; 1];
    fill(reader, path, &mut bytes)?;

    Ok(bytes[0])
}

/// Reads a little-endian `u16`.
pub(crate) fn read_u16(reader: &mut impl Read, path: &Path) -> Result<u16, BsaError> {
    let mut bytes = [0u8; 2];
    fill(reader, path, &mut bytes)?;

    Ok(u16::from_le_bytes(bytes))
}

/// Reads a little-endian `u32`.
pub(crate) fn read_u32(reader: &mut impl Read, path: &Path) -> Result<u32, BsaError> {
    let mut bytes = [0u8; 4];
    fill(reader, path, &mut bytes)?;

    Ok(u32::from_le_bytes(bytes))
}

/// Reads a little-endian `u64`.
pub(crate) fn read_u64(reader: &mut impl Read, path: &Path) -> Result<u64, BsaError> {
    let mut bytes = [0u8; 8];
    fill(reader, path, &mut bytes)?;

    Ok(u64::from_le_bytes(bytes))
}

/// Reads a length-prefixed table, rejecting more than 64 MiB before
/// allocating.
///
/// Folder names use a one-byte prefix and never reach this path; only the
/// archive-wide file-name table reads its complete byte count here.
pub(crate) fn read_bytes(
    reader: &mut impl Read,
    path: &Path,
    length: u32,
) -> Result<Vec<u8>, BsaError> {
    let length = length as usize;

    if length > MAX_NAME_TABLE_BYTES {
        return Err(invalid(path, "name table is too large"));
    }

    let mut bytes = vec![0u8; length];
    fill(reader, path, &mut bytes)?;

    Ok(bytes)
}

/// Fills a buffer exactly or reports the archive path.
pub(crate) fn fill(reader: &mut impl Read, path: &Path, bytes: &mut [u8]) -> Result<(), BsaError> {
    reader.read_exact(bytes).map_err(|source| BsaError::Io {
        path: path.to_path_buf(),
        source,
    })
}
