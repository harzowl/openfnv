//! zlib inflation for compressed record data.

use std::borrow::Cow;
use std::io::Read;

use flate2::read::{DeflateDecoder, ZlibDecoder};

use super::bytes::u32_le;
use super::error::{FormatError, Result};

/// Four bytes of uncompressed size precede the zlib stream.
const SIZE_PREFIX: usize = 4;

/// The two-byte header that a raw deflate stream omits.
const ZLIB_HEADER_LENGTH: usize = 2;

/// The largest record the reader will inflate.
const MAX_DECOMPRESSED_SIZE: usize = 64 * 1024 * 1024;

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
        return Err(FormatError::UnexpectedEof {
            offset: record_offset,
        });
    }

    let declared = u32_le(data, 0)?;
    let limit = usize::try_from(declared).map_err(|_| FormatError::DecompressedSizeTooLarge {
        offset: record_offset,
        size: declared,
        limit: MAX_DECOMPRESSED_SIZE,
    })?;

    if limit > MAX_DECOMPRESSED_SIZE {
        return Err(FormatError::DecompressedSizeTooLarge {
            offset: record_offset,
            size: declared,
            limit: MAX_DECOMPRESSED_SIZE,
        });
    }

    inflate(&data[SIZE_PREFIX..], limit, declared, record_offset)
}

/// Inflates a zlib stream and requires it to fill the declared size.
fn inflate(
    payload: &[u8],
    declared: usize,
    declared_raw: u32,
    record_offset: usize,
) -> Result<Cow<'static, [u8]>> {
    match attempt(payload, declared, true) {
        Ok(output) => Ok(Cow::Owned(output)),
        Err(Failure::Decompression { source }) => {
            accept_bad_adler(payload, declared, record_offset, source)
        }
        Err(Failure::SizeMismatch { actual }) => Err(FormatError::DecompressedSizeMismatch {
            offset: record_offset,
            expected: declared_raw,
            actual,
        }),
    }
}

/// Retries without the zlib wrapper so a checksum-only failure still loads.
///
/// Shipped data contains streams with a damaged Adler-32 trailer. The original
/// engine accepts them; a strict decoder rejects them. If the same deflate
/// payload decodes to the declared size, the data is intact and only the
/// trailer is wrong.
fn accept_bad_adler(
    payload: &[u8],
    declared: usize,
    record_offset: usize,
    source: std::io::Error,
) -> Result<Cow<'static, [u8]>> {
    match attempt(payload, declared, false) {
        Ok(output) => {
            tracing::debug!(
                offset = record_offset,
                "accepting record with a bad zlib Adler-32 checksum"
            );
            Ok(Cow::Owned(output))
        }
        Err(_) => Err(FormatError::BadCompression {
            offset: record_offset,
            source,
        }),
    }
}

/// Runs one inflate pass with or without the zlib wrapper.
fn attempt(
    payload: &[u8],
    declared: usize,
    zlib_wrapper: bool,
) -> std::result::Result<Vec<u8>, Failure> {
    let body = if zlib_wrapper {
        payload
    } else {
        payload.get(ZLIB_HEADER_LENGTH..).unwrap_or_default()
    };

    // Ask for one byte more than declared so extra output is visible.
    let limit = declared.saturating_add(1);
    let limit = u64::try_from(limit).unwrap_or(u64::MAX);
    let mut output = Vec::new();

    if zlib_wrapper {
        read_limited(ZlibDecoder::new(body), limit, &mut output)?;
    } else {
        read_limited(DeflateDecoder::new(body), limit, &mut output)?;
    }

    if output.len() == declared {
        Ok(output)
    } else {
        Err(Failure::SizeMismatch {
            actual: output.len(),
        })
    }
}

/// Reads at most `limit` decompressed bytes.
fn read_limited(
    reader: impl Read,
    limit: u64,
    output: &mut Vec<u8>,
) -> std::result::Result<(), Failure> {
    reader
        .take(limit)
        .read_to_end(output)
        .map_err(|source| Failure::Decompression { source })?;

    Ok(())
}

/// Why one inflate pass did not produce the declared size.
enum Failure {
    /// The stream is corrupt or truncated.
    Decompression {
        /// The underlying decoder error.
        source: std::io::Error,
    },

    /// The stream is valid but produced the wrong number of bytes.
    SizeMismatch {
        /// The number of bytes produced.
        actual: usize,
    },
}
