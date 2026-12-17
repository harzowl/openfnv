//! Inflation of compressed record data.

use std::borrow::Cow;
use std::io::Read;

use flate2::read::ZlibDecoder;

use crate::error::{EsmError, Result};
use crate::record::bytes::u32_le;

/// Four bytes of uncompressed size precede the zlib stream.
const SIZE_PREFIX: usize = 4;

/// Largest declared uncompressed record size the reader will inflate.
///
/// A compressed record stores its output length in a four-byte prefix before
/// the zlib stream. The reader rejects a declaration above 64 MiB with
/// [`EsmError::DecompressedSizeMismatch`] before creating the decoder, so a
/// tiny compressed record cannot cause an unbounded output allocation.
pub(crate) const MAX_DECOMPRESSED_SIZE: usize = 64 * 1024 * 1024;

/// Decodes a record's stored data, inflating it when the compressed flag is set.
///
/// The compressed form is a `u32` declared size followed by a zlib stream. The
/// declared size counts the decompressed subrecord stream, not the stream
/// itself, and the four-byte prefix is included in the record's data size.
pub(crate) fn record_data<'a>(
    data: &'a [u8],
    compressed: bool,
    record_offset: usize,
) -> Result<Cow<'a, [u8]>> {
    if !compressed {
        return Ok(Cow::Borrowed(data));
    }

    if data.len() < SIZE_PREFIX {
        return Err(EsmError::UnexpectedEof {
            offset: record_offset,
        });
    }

    let declared = u32_le(data, 0)?;
    let limit = usize::try_from(declared).map_err(|_| EsmError::DecompressedSizeMismatch {
        offset: record_offset,
        expected: declared,
        actual: 0,
    })?;

    if limit > MAX_DECOMPRESSED_SIZE {
        return Err(EsmError::DecompressedSizeMismatch {
            offset: record_offset,
            expected: declared,
            actual: limit,
        });
    }

    inflate(&data[SIZE_PREFIX..], limit, declared, record_offset)
}

/// Inflates one zlib stream and checks it against the declared size.
fn inflate(
    payload: &[u8],
    declared: usize,
    declared_raw: u32,
    record_offset: usize,
) -> Result<Cow<'static, [u8]>> {
    let mut output = Vec::new();
    let limit = u64::try_from(declared.saturating_add(1)).unwrap_or(u64::MAX);

    ZlibDecoder::new(payload)
        .take(limit)
        .read_to_end(&mut output)
        .map_err(|source| EsmError::Decompression {
            offset: record_offset,
            source,
        })?;

    if output.len() != declared {
        return Err(EsmError::DecompressedSizeMismatch {
            offset: record_offset,
            expected: declared_raw,
            actual: output.len(),
        });
    }

    Ok(Cow::Owned(output))
}
