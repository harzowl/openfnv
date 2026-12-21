//! Bounds-checked reads over a NIF byte slice.

use crate::error::{NifError, Result};

/// Minimum bytes one length-prefixed NIF byte string occupies: its `u32`
/// length word.
///
/// Type names, fixed strings and texture paths all use this prefix, so a count
/// of such entries needs at least this many bytes per entry before the table
/// can be allocated.
pub(crate) const LENGTH_PREFIX_BYTES: usize = 4;

/// Length-prefixed string bytes borrowed from a cursor plus the prefix offset.
pub(crate) struct PrefixedBytes<'a> {
    /// String payload following the length prefix, without the prefix itself.
    pub(crate) bytes: &'a [u8],

    /// Absolute file offset of the length word, used for error reporting.
    pub(crate) prefix_offset: usize,
}

/// A cursor over the file bytes.
pub(crate) struct Cursor<'a> {
    /// Input buffer borrowed for the cursor's lifetime.
    bytes: &'a [u8],

    /// Current absolute position.
    position: usize,
}

impl<'a> Cursor<'a> {
    /// Starts at an absolute file position so nested cursors report comparable
    /// offsets.
    const fn new(bytes: &'a [u8], position: usize) -> Self {
        Self { bytes, position }
    }

    /// Starts a cursor at byte offset zero.
    pub(crate) const fn start(bytes: &'a [u8]) -> Self {
        Self::new(bytes, 0)
    }

    /// Starts a cursor at an explicit absolute file offset.
    pub(crate) const fn with_offset(bytes: &'a [u8], position: usize) -> Self {
        Self::new(bytes, position)
    }

    /// Absolute position, used for body offsets and error sites.
    pub(crate) const fn offset(&self) -> usize {
        self.position
    }

    /// Reads one byte; truncation reports the current offset.
    pub(crate) fn u8(&mut self) -> Result<u8> {
        Ok(self.take(1)?[0])
    }

    /// Reads a little-endian `u16`; truncation reports the current offset.
    pub(crate) fn u16(&mut self) -> Result<u16> {
        let bytes = self.take(2)?;

        Ok(u16::from_le_bytes([bytes[0], bytes[1]]))
    }

    /// Reads a little-endian `u32`; truncation reports the current offset.
    pub(crate) fn u32(&mut self) -> Result<u32> {
        let bytes = self.take(4)?;

        Ok(u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
    }

    /// Reads an IEEE little-endian `f32`; truncation reports the current
    /// offset.
    pub(crate) fn f32(&mut self) -> Result<f32> {
        let bytes = self.take(4)?;

        Ok(f32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
    }

    /// Advances past `length` bytes; overflow and short input both become
    /// [`NifError::UnexpectedEof`].
    pub(crate) fn take(&mut self, length: usize) -> Result<&'a [u8]> {
        let offset = self.position;
        let end = offset
            .checked_add(length)
            .ok_or(NifError::UnexpectedEof { offset })?;
        let bytes = self
            .bytes
            .get(offset..end)
            .ok_or(NifError::UnexpectedEof { offset })?;
        self.position = end;

        Ok(bytes)
    }

    /// Checks that `count` entries of `item_bytes` bytes fit in the remaining
    /// input before an on-disk count drives an allocation.
    ///
    /// Multiplication and offset addition are checked. Overflow or a table
    /// longer than the remaining bytes reports [`NifError::UnexpectedEof`] at
    /// the cursor position, matching a truncated read without allocating.
    pub(crate) fn ensure_count(&self, count: usize, item_bytes: usize) -> Result<()> {
        let offset = self.position;
        let length = count
            .checked_mul(item_bytes)
            .ok_or(NifError::UnexpectedEof { offset })?;
        let end = offset
            .checked_add(length)
            .ok_or(NifError::UnexpectedEof { offset })?;

        if end > self.bytes.len() {
            return Err(NifError::UnexpectedEof { offset });
        }

        Ok(())
    }

    /// Advances past `count` fixed-size records after checking their total
    /// length against the remaining input.
    ///
    /// Used for tables whose entries are skipped rather than stored, such as
    /// block references or group sizes.
    pub(crate) fn take_repeated(&mut self, count: usize, item_bytes: usize) -> Result<&'a [u8]> {
        self.ensure_count(count, item_bytes)?;

        let length = count
            .checked_mul(item_bytes)
            .ok_or(NifError::UnexpectedEof {
                offset: self.position,
            })?;

        self.take(length)
    }

    /// Reads a `u8`-length byte string and keeps its prefix offset for errors.
    pub(crate) fn string_u8(&mut self) -> Result<PrefixedBytes<'a>> {
        let prefix_offset = self.position;
        let length = usize::from(self.u8()?);

        Ok(PrefixedBytes {
            bytes: self.take(length)?,
            prefix_offset,
        })
    }

    /// Reads a `u32`-length byte string and keeps its prefix offset for errors.
    pub(crate) fn string_u32(&mut self) -> Result<PrefixedBytes<'a>> {
        let prefix_offset = self.position;
        let length = usize::try_from(self.u32()?).map_err(|_| NifError::UnexpectedEof {
            offset: self.position,
        })?;

        Ok(PrefixedBytes {
            bytes: self.take(length)?,
            prefix_offset,
        })
    }
}
