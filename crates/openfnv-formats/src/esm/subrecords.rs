//! The subrecord cursor inside one record's data.

use super::bytes::{self, u16_le, u32_le};
use super::error::{FormatError, Result};
use super::signature::Signature;

/// The six bytes of a subrecord header.
const HEADER_LENGTH: usize = 6;

/// The four-byte size carried by an `XXXX` subrecord.
const EXTENDED_SIZE_LENGTH: usize = 4;

/// One subrecord, borrowed from the record data.
#[derive(Debug, Clone, Copy)]
pub(crate) struct RawSubrecord<'a> {
    /// The subrecord signature.
    pub signature: Signature,

    /// The subrecord payload.
    pub data: &'a [u8],

    /// Absolute byte offset of the subrecord header.
    pub offset: usize,
}

/// Walks the subrecord stream of one record.
pub(crate) struct Subrecords<'a> {
    data: &'a [u8],
    position: usize,
    base_offset: usize,
}

impl<'a> Subrecords<'a> {
    /// Creates a cursor over a record's data.
    pub(crate) const fn new(data: &'a [u8], base_offset: usize) -> Self {
        Self {
            data,
            position: 0,
            base_offset,
        }
    }

    /// Reads the next subrecord, resolving an `XXXX` extended size when present.
    pub(crate) fn next(&mut self) -> Result<Option<RawSubrecord<'a>>> {
        if self.position == self.data.len() {
            return Ok(None);
        }

        let header_offset = self.absolute_offset(self.position);
        let header = bytes::slice(self.data, self.position, HEADER_LENGTH).map_err(|_| {
            FormatError::TruncatedSubrecord {
                offset: header_offset,
            }
        })?;
        let signature = Signature::new(
            header
                .get(0..4)
                .and_then(|bytes| bytes.try_into().ok())
                .ok_or(FormatError::TruncatedSubrecord {
                    offset: header_offset,
                })?,
        );
        let declared = u16_le(header, 4)?;
        let data_start = self.position + HEADER_LENGTH;

        if signature == Signature::XXXX {
            return self.extended(header_offset, declared, data_start);
        }

        let data = self.take(data_start, usize::from(declared), header_offset, signature)?;

        Ok(Some(RawSubrecord {
            signature,
            data,
            offset: header_offset,
        }))
    }

    /// Resolves `XXXX` and the subrecord that follows it.
    fn extended(
        &mut self,
        header_offset: usize,
        declared: u16,
        data_start: usize,
    ) -> Result<Option<RawSubrecord<'a>>> {
        if usize::from(declared) != EXTENDED_SIZE_LENGTH {
            return Err(FormatError::InvalidExtendedSize {
                offset: header_offset,
                size: declared,
            });
        }

        let extended_size = u32_le(self.data, data_start)?;
        let target_header = data_start + EXTENDED_SIZE_LENGTH;
        let target_offset = self.absolute_offset(target_header);
        let target_signature = bytes::signature(self.data, target_header)?;
        let target_data = target_header + HEADER_LENGTH;
        let data = self.take(
            target_data,
            usize::try_from(extended_size).map_err(|_| FormatError::UnexpectedEof {
                offset: target_offset,
            })?,
            target_offset,
            target_signature,
        )?;

        Ok(Some(RawSubrecord {
            signature: target_signature,
            data,
            offset: target_offset,
        }))
    }

    /// Advances past a subrecord and returns its payload.
    fn take(
        &mut self,
        data_start: usize,
        length: usize,
        header_offset: usize,
        signature: Signature,
    ) -> Result<&'a [u8]> {
        let end = data_start
            .checked_add(length)
            .ok_or(FormatError::SubrecordOverrun {
                offset: header_offset,
                signature,
            })?;

        let data = self
            .data
            .get(data_start..end)
            .ok_or(FormatError::SubrecordOverrun {
                offset: header_offset,
                signature,
            })?;

        self.position = end;

        Ok(data)
    }

    /// Converts a relative position to an absolute file offset.
    const fn absolute_offset(&self, relative: usize) -> usize {
        self.base_offset + relative
    }
}
