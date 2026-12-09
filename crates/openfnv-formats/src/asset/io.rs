use std::fs::File;
use std::io::{BufReader, Read};
use std::path::Path;

use crate::asset::error::AssetError;

/// Opens an archive or loose file through a buffered reader.
pub(crate) fn open_reader(path: &Path) -> Result<BufReader<File>, AssetError> {
    File::open(path)
        .map(BufReader::new)
        .map_err(|source| io_error(path, source))
}

/// Wraps an I/O failure with the path that caused it.
pub(crate) fn io_error(path: &Path, source: std::io::Error) -> AssetError {
    AssetError::Io {
        path: path.to_path_buf(),
        source,
    }
}

/// Maps a read failure to a truncation error or an I/O error.
pub(crate) fn read_error(path: &Path, source: std::io::Error, reason: &'static str) -> AssetError {
    if source.kind() == std::io::ErrorKind::UnexpectedEof {
        AssetError::InvalidArchive {
            path: path.to_path_buf(),
            reason,
        }
    } else {
        io_error(path, source)
    }
}

/// Reads exactly `buffer.len()` bytes.
pub(crate) fn read_exact(
    reader: &mut impl Read,
    path: &Path,
    buffer: &mut [u8],
) -> Result<(), AssetError> {
    reader
        .read_exact(buffer)
        .map_err(|source| read_error(path, source, "archive is truncated"))
}

/// Reads exactly `N` bytes.
pub(crate) fn read_array<const N: usize>(
    reader: &mut impl Read,
    path: &Path,
) -> Result<[u8; N], AssetError> {
    let mut bytes = [0u8; N];
    read_exact(reader, path, &mut bytes)?;

    Ok(bytes)
}

/// Reads one byte.
pub(crate) fn read_u8(reader: &mut impl Read, path: &Path) -> Result<u8, AssetError> {
    Ok(read_array::<1>(reader, path)?[0])
}

/// Reads a little-endian `u16`.
pub(crate) fn read_u16(reader: &mut impl Read, path: &Path) -> Result<u16, AssetError> {
    Ok(u16::from_le_bytes(read_array::<2>(reader, path)?))
}

/// Reads a little-endian `u32`.
pub(crate) fn read_u32(reader: &mut impl Read, path: &Path) -> Result<u32, AssetError> {
    Ok(u32::from_le_bytes(read_array::<4>(reader, path)?))
}

/// Reads a little-endian `u64`.
pub(crate) fn read_u64(reader: &mut impl Read, path: &Path) -> Result<u64, AssetError> {
    Ok(u64::from_le_bytes(read_array::<8>(reader, path)?))
}
