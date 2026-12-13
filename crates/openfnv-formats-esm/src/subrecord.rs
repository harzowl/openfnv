//! Subrecord headers, payloads and `XXXX` extended sizes.

use crate::bytes::{self, signature, slice};
use crate::error::{EsmError, Result};
use crate::signature::Signature;

/// The six bytes of a subrecord header.
const HEADER_LENGTH: usize = 6;

/// The four-byte size carried by an `XXXX` subrecord.
const EXTENDED_SIZE_LENGTH: usize = 4;

/// One subrecord with an owned payload.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Subrecord {
    /// The subrecord signature.
    signature: Signature,

    /// The subrecord payload.
    data: Vec<u8>,

    /// Absolute offset of the subrecord header.
    offset: usize,
}

impl Subrecord {
    /// Returns the subrecord signature.
    #[must_use]
    pub const fn signature(&self) -> Signature {
        self.signature
    }

    /// Returns the payload.
    #[must_use]
    pub fn data(&self) -> &[u8] {
        &self.data
    }

    /// Returns the absolute offset of the subrecord header.
    #[must_use]
    pub const fn offset(&self) -> usize {
        self.offset
    }
}

/// A cursor over one record's subrecord stream.
pub(crate) struct Subrecords<'a> {
    /// Record data.
    data: &'a [u8],

    /// Current relative position.
    position: usize,

    /// Absolute offset of the record data.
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
    pub(crate) fn next(&mut self) -> Result<Option<Subrecord>> {
        if self.position == self.data.len() {
            return Ok(None);
        }

        let header_offset = self.absolute_offset(self.position);
        let header = slice(self.data, self.position, HEADER_LENGTH).map_err(|_| {
            EsmError::TruncatedSubrecord {
                offset: header_offset,
            }
        })?;
        let signature = signature(header, 0)?;
        let declared = bytes::u16_le(header, 4)?;
        let data_start = self.position + HEADER_LENGTH;

        if signature == Signature::XXXX {
            return self.extended(header_offset, declared, data_start);
        }

        let data = self.take(data_start, usize::from(declared), header_offset, signature)?;

        Ok(Some(Subrecord {
            signature,
            data: data.to_vec(),
            offset: header_offset,
        }))
    }

    /// Resolves `XXXX` and the subrecord that follows it.
    fn extended(
        &mut self,
        header_offset: usize,
        declared: u16,
        data_start: usize,
    ) -> Result<Option<Subrecord>> {
        if usize::from(declared) != EXTENDED_SIZE_LENGTH {
            return Err(EsmError::InvalidExtendedSize {
                offset: header_offset,
                size: declared,
            });
        }

        let extended_size = bytes::u32_le(self.data, data_start)?;
        let target_header = data_start + EXTENDED_SIZE_LENGTH;
        let target_offset = self.absolute_offset(target_header);
        let target_signature = signature(self.data, target_header)?;
        let target_data = target_header + HEADER_LENGTH;
        let length = usize::try_from(extended_size).map_err(|_| EsmError::UnexpectedEof {
            offset: target_offset,
        })?;
        let data = self.take(target_data, length, target_offset, target_signature)?;

        Ok(Some(Subrecord {
            signature: target_signature,
            data: data.to_vec(),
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
            .ok_or(EsmError::SubrecordOverrun {
                offset: header_offset,
                signature,
            })?;
        let data = self
            .data
            .get(data_start..end)
            .ok_or(EsmError::SubrecordOverrun {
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
