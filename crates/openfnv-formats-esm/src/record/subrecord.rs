//! Subrecord headers, payloads and `XXXX` extended sizes.

use std::ops::Range;
use std::sync::Arc;

use crate::error::{EsmError, Result};
use crate::record::bytes::{self, slice};
use crate::record::offset::ByteIndex;
use crate::record::signature::Signature;

/// The six bytes of a subrecord header.
const HEADER_LENGTH: usize = 6;

/// The four-byte size carried by an `XXXX` subrecord.
const EXTENDED_SIZE_LENGTH: usize = 4;

/// Shared backing bytes and payload span of one owned subrecord.
#[derive(Debug, Clone, PartialEq, Eq)]
struct SubrecordSpan {
    /// Shared backing bytes shared by every subrecord of one record.
    bytes: Arc<[u8]>,

    /// Payload byte range in `bytes`, with the six-byte header removed.
    range: Range<usize>,

    /// Absolute offset of the subrecord header.
    offset: usize,
}

impl SubrecordSpan {
    /// Builds one shared payload span from a parsed subrecord view.
    fn from_ref(bytes: &Arc<[u8]>, slice_start: usize, value: &SubrecordRef<'_>) -> Self {
        let start = slice_start + value.position.start;

        Self {
            bytes: Arc::clone(bytes),
            range: start..start + value.data.len(),
            offset: value.position.offset,
        }
    }

    /// Returns the slice covering the subrecord payload in the shared record buffer.
    fn data(&self) -> &[u8] {
        &self.bytes[self.range.start..self.range.end]
    }

    /// Returns the absolute offset of the subrecord header.
    const fn offset(&self) -> usize {
        self.offset
    }
}

/// One subrecord whose payload is a range in shared record bytes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Subrecord {
    /// Four-character type such as `EDID` or `DATA`.
    signature: Signature,

    /// Shared backing bytes and payload span.
    span: SubrecordSpan,
}

impl Subrecord {
    /// Builds one shared payload range from a parsed subrecord view.
    pub(crate) fn from_ref(
        bytes: &Arc<[u8]>,
        slice_start: usize,
        value: &SubrecordRef<'_>,
    ) -> Self {
        Self {
            signature: value.signature,
            span: SubrecordSpan::from_ref(bytes, slice_start, value),
        }
    }

    /// The type of this payload; an `XXXX` prefix is not reported separately.
    #[must_use]
    pub const fn signature(&self) -> Signature {
        self.signature
    }

    /// Payload bytes; an `XXXX` size word is consumed by the cursor, not
    /// included here.
    #[must_use]
    pub fn data(&self) -> &[u8] {
        self.span.data()
    }

    /// Absolute offset of the subrecord header, used in error messages.
    #[must_use]
    pub const fn offset(&self) -> usize {
        self.span.offset()
    }
}

/// Relative cursor start and absolute file offset of a borrowed subrecord.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct SubrecordOrigin {
    /// Relative start of the payload in the cursor slice.
    start: usize,

    /// Absolute offset of the subrecord header.
    offset: usize,
}

/// One borrowed subrecord view produced by [`Subrecords`].
pub(crate) struct SubrecordRef<'a> {
    /// Four-character type such as `EDID` or `DATA`.
    signature: Signature,

    /// Borrowed payload bytes.
    data: &'a [u8],

    /// Relative and absolute position of the subrecord.
    position: SubrecordOrigin,
}

impl SubrecordRef<'_> {
    /// The type of this payload; an `XXXX` prefix is not reported separately.
    pub(crate) const fn signature(&self) -> Signature {
        self.signature
    }

    /// Payload bytes; an `XXXX` size word is consumed by the cursor, not
    /// included here.
    pub(crate) fn data(&self) -> &[u8] {
        self.data
    }

    /// Absolute offset of the subrecord header, used in error messages.
    pub(crate) const fn offset(&self) -> usize {
        self.position.offset
    }
}

/// A cursor over one record's subrecord stream.
pub(crate) struct Subrecords<'a> {
    /// Remaining record bytes after the subrecord header.
    data: &'a [u8],

    /// Current relative position.
    position: usize,

    /// Absolute offset of the record data.
    base_offset: usize,
}

impl<'a> Subrecords<'a> {
    /// `base_offset` is the record's data offset, so errors can report file
    /// offsets.
    pub(crate) const fn new(data: &'a [u8], base_offset: usize) -> Self {
        Self {
            data,
            position: 0,
            base_offset,
        }
    }

    /// Collects every remaining subrecord as an owned range into `bytes`.
    ///
    /// `bytes` is the shared backing payload and `slice_start` is the offset
    /// of this cursor's data inside it, so each returned subrecord points into
    /// the shared buffer instead of copying its payload.
    pub(crate) fn collect_shared(
        &mut self,
        bytes: &Arc<[u8]>,
        slice_start: usize,
    ) -> Result<Vec<Subrecord>> {
        let mut out = Vec::new();

        while let Some(subrecord) = self.next()? {
            out.push(Subrecord::from_ref(bytes, slice_start, &subrecord));
        }

        Ok(out)
    }

    /// Reads the next subrecord, resolving an `XXXX` extended size when present.
    pub(crate) fn next(&mut self) -> Result<Option<SubrecordRef<'a>>> {
        if self.position == self.data.len() {
            return Ok(None);
        }

        let header_offset = self.absolute_offset(self.position);
        let header = slice(self.data, self.position, HEADER_LENGTH).map_err(|_| {
            EsmError::TruncatedSubrecord {
                offset: header_offset,
            }
        })?;
        let signature = Signature::read(header, 0)?;
        let declared = bytes::u16_le(header, 4)?;
        let data_start = self.position + HEADER_LENGTH;

        if signature == Signature::XXXX {
            return self.extended(header_offset, declared, data_start);
        }

        let data = self.take(data_start, usize::from(declared), header_offset, signature)?;

        Ok(Some(SubrecordRef {
            signature,
            data,
            position: SubrecordOrigin {
                start: data_start,
                offset: header_offset,
            },
        }))
    }

    /// Resolves `XXXX` and the subrecord that follows it.
    fn extended(
        &mut self,
        header_offset: usize,
        declared: u16,
        data_start: usize,
    ) -> Result<Option<SubrecordRef<'a>>> {
        if usize::from(declared) != EXTENDED_SIZE_LENGTH {
            return Err(EsmError::InvalidExtendedSize {
                offset: header_offset,
                size: declared,
            });
        }

        let extended_size = bytes::u32_le(self.data, data_start)?;
        let target_header = data_start + EXTENDED_SIZE_LENGTH;
        let target_offset = self.absolute_offset(target_header);
        let target_signature = Signature::read(self.data, target_header)?;
        let target_data = target_header + HEADER_LENGTH;
        let length = usize::try_from(extended_size).map_err(|_| EsmError::UnexpectedEof {
            offset: target_offset,
        })?;
        let data = self.take(target_data, length, target_offset, target_signature)?;

        Ok(Some(SubrecordRef {
            signature: target_signature,
            data,
            position: SubrecordOrigin {
                start: target_data,
                offset: target_offset,
            },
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
                offset: ByteIndex::new(header_offset),
                signature,
            })?;
        let data = self
            .data
            .get(data_start..end)
            .ok_or(EsmError::SubrecordOverrun {
                offset: ByteIndex::new(header_offset),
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
