//! Bounded little-endian reader for KF block bodies.

use crate::error::{KfError, Result};

/// Cursor over one block body with explicit bounds errors.
pub(crate) struct Reader<'a> {
    /// Borrowed bytes of one block body.
    bytes: &'a [u8],

    /// Bytes consumed from the start of `bytes`.
    position: usize,

    /// Block type used in error messages.
    block: &'static str,
}

impl<'a> Reader<'a> {
    /// Starts a cursor at the first byte of one named block body.
    pub(crate) const fn new(bytes: &'a [u8], block: &'static str) -> Self {
        Self {
            bytes,
            position: 0,
            block,
        }
    }

    /// Byte position of the next read within the block body.
    pub(crate) const fn offset(&self) -> usize {
        self.position
    }

    /// Count of bytes left after the current position.
    pub(crate) const fn remaining(&self) -> usize {
        self.bytes.len().saturating_sub(self.position)
    }

    /// Reads one unsigned byte.
    pub(crate) fn u8(&mut self) -> Result<u8> {
        Ok(self.array::<1>()?[0])
    }

    /// Reads a little-endian `u16`.
    pub(crate) fn u16(&mut self) -> Result<u16> {
        Ok(u16::from_le_bytes(self.array()?))
    }

    /// Reads a little-endian `u32`.
    pub(crate) fn u32(&mut self) -> Result<u32> {
        Ok(u32::from_le_bytes(self.array()?))
    }

    /// Reads a little-endian `i16`.
    pub(crate) fn i16(&mut self) -> Result<i16> {
        Ok(i16::from_le_bytes(self.array()?))
    }

    /// Reads a little-endian `i32`.
    pub(crate) fn i32(&mut self) -> Result<i32> {
        Ok(i32::from_le_bytes(self.array()?))
    }

    /// Reads a little-endian `f32`.
    pub(crate) fn f32(&mut self) -> Result<f32> {
        Ok(f32::from_le_bytes(self.array()?))
    }

    /// Reads three floats as an offset vector.
    pub(crate) fn vec3(&mut self) -> Result<[f32; 3]> {
        let x = self.f32()?;
        let y = self.f32()?;
        let z = self.f32()?;

        Ok([x, y, z])
    }

    /// Reads four floats as a NIF `w, x, y, z` quaternion.
    pub(crate) fn quat(&mut self) -> Result<[f32; 4]> {
        let w = self.f32()?;
        let x = self.f32()?;
        let y = self.f32()?;
        let z = self.f32()?;

        Ok([w, x, y, z])
    }

    /// Borrows the next `count` bytes.
    pub(crate) fn take(&mut self, count: usize) -> Result<&'a [u8]> {
        let start = self.position;
        let end = start.checked_add(count).ok_or(KfError::UnexpectedEof {
            block: self.block,
            offset: start,
        })?;
        let slice = self.bytes.get(start..end).ok_or(KfError::UnexpectedEof {
            block: self.block,
            offset: start,
        })?;

        self.position = end;

        Ok(slice)
    }

    /// Advances by `count` bytes.
    pub(crate) fn skip(&mut self, count: usize) -> Result<()> {
        self.take(count).map(|_| ())
    }

    /// Reads a fixed-size little-endian byte array.
    fn array<const N: usize>(&mut self) -> Result<[u8; N]> {
        let bytes = self.take(N)?;
        let mut value = [0u8; N];

        value.copy_from_slice(bytes);

        Ok(value)
    }
}
