//! Bounds-checked reads over a NIF byte slice.

use crate::error::{NifError, Result};

/// A cursor over the file bytes.
pub(crate) struct Cursor<'a> {
    /// File bytes.
    bytes: &'a [u8],

    /// Current absolute position.
    position: usize,
}

impl<'a> Cursor<'a> {
    /// Creates a cursor at `position`.
    pub(crate) const fn new(bytes: &'a [u8], position: usize) -> Self {
        Self { bytes, position }
    }

    /// Returns the current absolute position.
    pub(crate) const fn offset(&self) -> usize {
        self.position
    }

    /// Reads one byte.
    pub(crate) fn u8(&mut self) -> Result<u8> {
        Ok(self.take(1)?[0])
    }

    /// Reads a little-endian `u16`.
    pub(crate) fn u16(&mut self) -> Result<u16> {
        let bytes = self.take(2)?;

        Ok(u16::from_le_bytes([bytes[0], bytes[1]]))
    }

    /// Reads a little-endian `u32`.
    pub(crate) fn u32(&mut self) -> Result<u32> {
        let bytes = self.take(4)?;

        Ok(u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
    }

    /// Reads a little-endian `f32`.
    pub(crate) fn f32(&mut self) -> Result<f32> {
        let bytes = self.take(4)?;

        Ok(f32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
    }

    /// Reads `length` bytes.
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

    /// Reads a `u8`-length byte string and returns its bytes and offset.
    pub(crate) fn string_u8(&mut self) -> Result<(&'a [u8], usize)> {
        let offset = self.position;
        let length = usize::from(self.u8()?);

        Ok((self.take(length)?, offset))
    }

    /// Reads a `u32`-length byte string and returns its bytes and offset.
    pub(crate) fn string_u32(&mut self) -> Result<(&'a [u8], usize)> {
        let offset = self.position;
        let length = usize::try_from(self.u32()?).map_err(|_| NifError::UnexpectedEof {
            offset: self.position,
        })?;

        Ok((self.take(length)?, offset))
    }
}
