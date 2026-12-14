//! Primitive byte readers shared by the archive parser.

use std::io::Read;
use std::path::Path;

use crate::error::{BsaError, invalid};

/// Largest name table accepted from one archive.
const MAX_NAME_TABLE_BYTES: usize = 64 * 1024 * 1024;

/// Reads a fixed-size field; a short archive reports it as an I/O error.
pub(crate) fn read_array<const N: usize>(
    reader: &mut impl Read,
    path: &Path,
) -> Result<[u8; N], BsaError> {
    let mut bytes = [0u8; N];
    fill(reader, path, &mut bytes)?;
    Ok(bytes)
}

/// Reads one byte; folder-name and embedded-name lengths use this form.
pub(crate) fn read_u8(reader: &mut impl Read, path: &Path) -> Result<u8, BsaError> {
    Ok(read_array::<1>(reader, path)?[0])
}

/// Reads a little-endian `u16`.
pub(crate) fn read_u16(reader: &mut impl Read, path: &Path) -> Result<u16, BsaError> {
    Ok(u16::from_le_bytes(read_array::<2>(reader, path)?))
}

/// Reads a little-endian `u32`.
pub(crate) fn read_u32(reader: &mut impl Read, path: &Path) -> Result<u32, BsaError> {
    Ok(u32::from_le_bytes(read_array::<4>(reader, path)?))
}

/// Reads a little-endian `u64`.
pub(crate) fn read_u64(reader: &mut impl Read, path: &Path) -> Result<u64, BsaError> {
    Ok(u64::from_le_bytes(read_array::<8>(reader, path)?))
}

/// Reads a length-prefixed table, rejecting more than 64 MiB before
/// allocating.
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
fn fill(reader: &mut impl Read, path: &Path, bytes: &mut [u8]) -> Result<(), BsaError> {
    reader.read_exact(bytes).map_err(|source| BsaError::Io {
        path: path.to_path_buf(),
        source,
    })
}
