//! Shared bounded reader and validation helpers for FaceGen binary files.

use openfnv_core::Offset;

use crate::error::{FaceGenError, Result};

/// Builds a generic invalid-data error.
pub(crate) fn invalid(detail: impl Into<String>) -> FaceGenError {
    FaceGenError::InvalidData {
        detail: detail.into(),
    }
}

/// Formats magic bytes for an error message.
pub(crate) fn printable(bytes: &[u8]) -> String {
    bytes
        .iter()
        .map(|byte| {
            if byte.is_ascii_graphic() || *byte == b' ' {
                char::from(*byte)
            } else {
                '?'
            }
        })
        .collect()
}

/// Bounds-checked little-endian reader over the complete file.
pub(crate) struct Cursor<'a> {
    /// Complete file bytes being decoded.
    bytes: &'a [u8],

    /// Number of bytes consumed so far.
    position: usize,
}

impl<'a> Cursor<'a> {
    /// Starts a reader at byte zero of the file.
    pub(crate) const fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, position: 0 }
    }

    /// Returns unread byte count.
    pub(crate) const fn remaining(&self) -> usize {
        self.bytes.len().saturating_sub(self.position)
    }

    /// Reads a little-endian `i16`.
    pub(crate) fn i16(&mut self, field: &'static str) -> Result<i16> {
        let value = self.array::<2>(field)?;

        Ok(i16::from_le_bytes(value))
    }

    /// Reads a little-endian `i32`.
    pub(crate) fn i32(&mut self, field: &'static str) -> Result<i32> {
        let value = self.array::<4>(field)?;

        Ok(i32::from_le_bytes(value))
    }

    /// Reads a little-endian `u32`.
    pub(crate) fn u32(&mut self, field: &'static str) -> Result<u32> {
        let value = self.array::<4>(field)?;

        Ok(u32::from_le_bytes(value))
    }

    /// Reads a little-endian `f32`.
    pub(crate) fn f32(&mut self, field: &'static str) -> Result<f32> {
        let value = self.array::<4>(field)?;

        Ok(f32::from_le_bytes(value))
    }

    /// Reads a length-prefixed label and strips its trailing terminator.
    pub(crate) fn label(&mut self, field: &'static str) -> Result<String> {
        let length = self.i32(field)?;

        if length < 0 {
            return Err(invalid("negative string length"));
        }

        let bytes = self.take(length as usize, field)?;
        let bytes = bytes.strip_suffix(&[0]).unwrap_or(bytes);

        Ok(String::from_utf8_lossy(bytes).into_owned())
    }

    /// Borrows the next `length` bytes.
    pub(crate) fn take(&mut self, length: usize, field: &'static str) -> Result<&'a [u8]> {
        let end = self
            .position
            .checked_add(length)
            .ok_or_else(|| self.truncated(field))?;

        let bytes = self
            .bytes
            .get(self.position..end)
            .ok_or_else(|| self.truncated(field))?;

        self.position = end;

        Ok(bytes)
    }

    /// Advances by `length` bytes.
    pub(crate) fn skip(&mut self, length: usize, field: &'static str) -> Result<()> {
        self.take(length, field).map(|_| ())
    }

    /// Verifies that `length` bytes remain before a table allocation or read.
    pub(crate) fn ensure(&self, length: usize, field: &'static str) -> Result<()> {
        if length > self.remaining() {
            return Err(self.truncated(field));
        }

        Ok(())
    }

    /// Reads one fixed-size byte array.
    pub(crate) fn array<const N: usize>(&mut self, field: &'static str) -> Result<[u8; N]> {
        let bytes = self.take(N, field)?;
        let mut value = [0u8; N];

        value.copy_from_slice(bytes);

        Ok(value)
    }

    /// Builds an end-of-file error at the current offset.
    const fn truncated(&self, field: &'static str) -> FaceGenError {
        FaceGenError::Truncated {
            offset: self.position,
            field,
        }
    }
}

/// Verifies the fixed eight-byte magic at the start of a FaceGen file.
pub(crate) fn read_magic(
    cursor: &mut Cursor<'_>,
    expected: &'static str,
    magic: &[u8; 8],
) -> Result<()> {
    let found = cursor.take(8, "magic")?;

    if found == magic {
        return Ok(());
    }

    Err(FaceGenError::BadMagic {
        expected,
        found: printable(found),
    })
}

/// Reads a non-negative element count stored as a `u32`.
pub(crate) fn read_count(cursor: &mut Cursor<'_>, field: &'static str) -> Result<usize> {
    usize::try_from(cursor.u32(field)?).map_err(|_| invalid("element count overflow"))
}

/// Reads one non-finite-checked mode scale from the current position.
pub(crate) fn read_scale(cursor: &mut Cursor<'_>) -> Result<f32> {
    let scale = cursor.f32("mode scale")?;

    if !scale.is_finite() {
        return Err(invalid("non-finite mode scale"));
    }

    Ok(scale)
}

/// Reads three signed-short deltas and multiplies them by one mode scale.
pub(crate) fn read_scaled_offset(cursor: &mut Cursor<'_>, scale: f32) -> Result<Offset> {
    let x = cursor.i16("morph delta")?;
    let y = cursor.i16("morph delta")?;
    let z = cursor.i16("morph delta")?;

    Ok(Offset {
        x: f32::from(x) * scale,
        y: f32::from(y) * scale,
        z: f32::from(z) * scale,
    })
}
