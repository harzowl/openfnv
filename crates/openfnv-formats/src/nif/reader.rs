//! Bounds-checked little-endian reads with absolute error offsets.

use super::error::{NifError, Result};
use super::math::{Color, Matrix3, Transform, Vector2, Vector3};
use super::types::{BlockId, NULL_BLOCK_RAW};

/// A cursor over a slice that reports offsets relative to the whole file.
pub(crate) struct Cursor<'a> {
    bytes: &'a [u8],
    position: usize,
    base: usize,
}

impl<'a> Cursor<'a> {
    /// Creates a cursor over `bytes`, whose first byte is at `base`.
    pub(crate) const fn new(bytes: &'a [u8], base: usize) -> Self {
        Self {
            bytes,
            position: 0,
            base,
        }
    }

    /// Returns the absolute offset of the next byte.
    pub(crate) const fn position(&self) -> usize {
        self.base + self.position
    }

    /// Reads one byte.
    pub(crate) fn read_u8(&mut self) -> Result<u8> {
        let bytes = self.read_bytes(1)?;

        Ok(bytes[0])
    }

    /// Reads a little-endian `u16`.
    pub(crate) fn read_u16(&mut self) -> Result<u16> {
        Ok(u16::from_le_bytes(self.read_array::<2>()?))
    }

    /// Reads a little-endian `u32`.
    pub(crate) fn read_u32(&mut self) -> Result<u32> {
        Ok(u32::from_le_bytes(self.read_array::<4>()?))
    }

    /// Reads a little-endian `i32`.
    pub(crate) fn read_i32(&mut self) -> Result<i32> {
        Ok(i32::from_le_bytes(self.read_array::<4>()?))
    }

    /// Reads a little-endian `f32`.
    pub(crate) fn read_f32(&mut self) -> Result<f32> {
        Ok(f32::from_le_bytes(self.read_array::<4>()?))
    }

    /// Reads a two-component vector.
    pub(crate) fn read_vector2(&mut self) -> Result<Vector2> {
        Ok(Vector2 {
            x: self.read_f32()?,
            y: self.read_f32()?,
        })
    }

    /// Reads a three-component vector.
    pub(crate) fn read_vector3(&mut self) -> Result<Vector3> {
        Ok(Vector3 {
            x: self.read_f32()?,
            y: self.read_f32()?,
            z: self.read_f32()?,
        })
    }

    /// Reads an RGBA colour.
    pub(crate) fn read_color(&mut self) -> Result<Color> {
        Ok(Color {
            red: self.read_f32()?,
            green: self.read_f32()?,
            blue: self.read_f32()?,
            alpha: self.read_f32()?,
        })
    }

    /// Reads the nine floats of a rotation matrix in file order.
    pub(crate) fn read_matrix3(&mut self) -> Result<Matrix3> {
        let mut values = [0.0; 9];

        for value in &mut values {
            *value = self.read_f32()?;
        }

        Ok(Matrix3::from_file(values))
    }

    /// Reads a translation, rotation, and scale.
    pub(crate) fn read_transform(&mut self) -> Result<Transform> {
        Ok(Transform {
            translation: self.read_vector3()?,
            rotation: self.read_matrix3()?,
            scale: self.read_f32()?,
        })
    }

    /// Reads a block reference, mapping the null sentinel to `None`.
    pub(crate) fn read_ref(&mut self) -> Result<Option<BlockId>> {
        let raw = self.read_u32()?;

        if raw == NULL_BLOCK_RAW {
            Ok(None)
        } else {
            Ok(Some(BlockId::from_raw(raw)))
        }
    }

    /// Reads a fixed-string table index, mapping the null sentinel to `None`.
    pub(crate) fn read_string_index(&mut self) -> Result<Option<u32>> {
        let raw = self.read_u32()?;

        if raw == NULL_BLOCK_RAW {
            Ok(None)
        } else {
            Ok(Some(raw))
        }
    }

    /// Reads a `u32` length followed by that many string bytes.
    pub(crate) fn read_sized_string(&mut self) -> Result<String> {
        let length = self.read_u32()?;
        let bytes = self.read_bytes(length as usize)?;

        Ok(text(bytes))
    }

    /// Reads a `u8` length followed by that many string bytes.
    pub(crate) fn read_short_string(&mut self) -> Result<String> {
        let length = usize::from(self.read_u8()?);
        let bytes = self.read_bytes(length)?;

        Ok(text(bytes))
    }

    /// Reads a line ending in `\n`, excluding the newline.
    pub(crate) fn read_line(&mut self) -> Result<String> {
        let start = self.position();
        let Some(length) = self.bytes[self.position..]
            .iter()
            .position(|byte| *byte == b'\n')
        else {
            return Err(NifError::UnexpectedEof { offset: start });
        };

        let bytes = self.read_bytes(length)?;
        self.position += 1;

        Ok(text(bytes).trim_end_matches('\r').to_string())
    }

    /// Advances by `length` bytes.
    pub(crate) fn skip(&mut self, length: usize) -> Result<()> {
        self.read_bytes(length).map(|_| ())
    }

    /// Returns a bounds-checked slice and advances past it.
    fn read_bytes(&mut self, length: usize) -> Result<&'a [u8]> {
        let offset = self.position();
        let end = self
            .position
            .checked_add(length)
            .ok_or(NifError::UnexpectedEof { offset })?;
        let bytes = self
            .bytes
            .get(self.position..end)
            .ok_or(NifError::UnexpectedEof { offset })?;
        self.position = end;

        Ok(bytes)
    }

    /// Reads exactly `N` bytes as an array.
    fn read_array<const N: usize>(&mut self) -> Result<[u8; N]> {
        let offset = self.position();
        let bytes = self.read_bytes(N)?;
        let array: [u8; N] = bytes
            .try_into()
            .map_err(|_| NifError::UnexpectedEof { offset })?;

        Ok(array)
    }
}

/// Converts string bytes to text and drops the trailing NUL.
fn text(bytes: &[u8]) -> String {
    let text = String::from_utf8_lossy(bytes);

    text.trim_end_matches('\0').to_string()
}
