//! The game's pipe buffer: values followed by a `|` separator byte.

use crate::error::{Result, SaveError};
use crate::table::RefId;

/// Separator after every value written through the save buffer.
pub const BAR: u8 = b'|';

/// Maximum value a variable-sized value can hold.
const VSVAL_MAX: u32 = (1 << 30) - 1;

/// Builds a pipe buffer: every value is followed by a `|` byte.
#[derive(Debug, Default, Clone)]
pub struct PipeWriter {
    /// Bytes written so far.
    bytes: Vec<u8>,
}

impl PipeWriter {
    /// Creates an empty pipe buffer.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Writes one raw value followed by a separator.
    pub fn bytes(&mut self, value: &[u8]) -> &mut Self {
        self.bytes.extend_from_slice(value);
        self.bytes.push(BAR);
        self
    }

    /// Writes one byte followed by a separator.
    pub fn u8(&mut self, value: u8) -> &mut Self {
        self.bytes(&[value])
    }

    /// Writes a little-endian `u16` followed by a separator.
    pub fn u16(&mut self, value: u16) -> &mut Self {
        self.bytes(&value.to_le_bytes())
    }

    /// Writes a little-endian `u32` followed by a separator.
    pub fn u32(&mut self, value: u32) -> &mut Self {
        self.bytes(&value.to_le_bytes())
    }

    /// Writes a little-endian `i32` followed by a separator.
    pub fn i32(&mut self, value: i32) -> &mut Self {
        self.bytes(&value.to_le_bytes())
    }

    /// Writes a little-endian `f32` followed by a separator.
    pub fn f32(&mut self, value: f32) -> &mut Self {
        self.bytes(&value.to_le_bytes())
    }

    /// Writes a variable-sized value: size in the low two bits, value shifted
    /// left by two, followed by a separator.
    pub fn vsval(&mut self, value: u32) -> &mut Self {
        let value = value.min(VSVAL_MAX);

        if value < 0x40 {
            self.bytes(&[(value << 2) as u8])
        } else if value < 0x4000 {
            let encoded = ((value << 2) | 1) as u16;
            self.bytes(&encoded.to_le_bytes())
        } else {
            let encoded = (value << 2) | 2;
            self.bytes(&encoded.to_le_bytes())
        }
    }

    /// Writes a three-byte reference id, most significant byte first, then a
    /// separator.
    pub fn ref_id(&mut self, id: RefId) -> &mut Self {
        let raw = id.raw();
        self.bytes(&[(raw >> 16) as u8, (raw >> 8) as u8, raw as u8])
    }

    /// Writes a pipe string: `u16 length|`, then characters and `|` when the
    /// length is not zero.
    pub fn wstr(&mut self, value: &str) -> &mut Self {
        let bytes = value.as_bytes();
        self.u16(bytes.len() as u16);

        if !bytes.is_empty() {
            self.bytes.extend_from_slice(bytes);
            self.bytes.push(BAR);
        }

        self
    }

    /// Writes zero-filled values with the supplied sizes, each followed by a
    /// separator.
    pub fn zeros(&mut self, sizes: &[usize]) -> &mut Self {
        for &size in sizes {
            for _ in 0..size {
                self.bytes.push(0);
            }

            self.bytes.push(BAR);
        }

        self
    }

    /// Finishes the buffer and returns its bytes.
    #[must_use]
    pub fn finish(self) -> Vec<u8> {
        self.bytes
    }
}

/// Reads a pipe buffer where every value ends in `|`.
#[derive(Debug, Clone)]
pub struct PipeReader<'a> {
    /// Backing data.
    data: &'a [u8],

    /// Current position in the backing slice.
    position: usize,

    /// File offset of the backing slice for error reporting.
    base: usize,
}

impl<'a> PipeReader<'a> {
    /// Creates a reader with a file offset for diagnostics.
    #[must_use]
    pub fn new(data: &'a [u8], base: usize) -> Self {
        Self {
            data,
            position: 0,
            base,
        }
    }

    /// Returns the number of bytes left.
    #[must_use]
    pub fn remaining(&self) -> usize {
        self.data.len().saturating_sub(self.position)
    }

    /// Builds an error at the current file offset.
    fn error(&self, message: impl Into<String>) -> SaveError {
        SaveError::malformed(self.base + self.position, message)
    }

    /// Reads a raw block followed by a separator.
    pub fn bytes(&mut self, len: usize) -> Result<&'a [u8]> {
        let end = self
            .position
            .checked_add(len)
            .ok_or_else(|| self.error("length overflow"))?;
        let bar = end
            .checked_add(1)
            .ok_or_else(|| self.error("length overflow"))?;

        if bar > self.data.len() {
            return Err(self.error(format!(
                "need {len} bytes and a separator, {} remain",
                self.remaining()
            )));
        }

        if self.data[end] != BAR {
            return Err(SaveError::malformed(
                self.base + end,
                "missing value separator",
            ));
        }

        let value = &self.data[self.position..end];
        self.position = bar;

        Ok(value)
    }

    /// Reads a `u8` and separator.
    pub fn u8(&mut self) -> Result<u8> {
        Ok(self.bytes(1)?[0])
    }

    /// Reads a little-endian `u16` and separator.
    pub fn u16(&mut self) -> Result<u16> {
        let bytes = self.bytes(2)?;
        Ok(u16::from_le_bytes([bytes[0], bytes[1]]))
    }

    /// Reads four bytes and separator as a fixed array.
    fn word(&mut self) -> Result<[u8; 4]> {
        let bytes = self.bytes(4)?;

        Ok([bytes[0], bytes[1], bytes[2], bytes[3]])
    }

    /// Reads a little-endian `u32` and separator.
    pub fn u32(&mut self) -> Result<u32> {
        Ok(u32::from_le_bytes(self.word()?))
    }

    /// Reads a little-endian `i32` and separator.
    pub fn i32(&mut self) -> Result<i32> {
        Ok(i32::from_le_bytes(self.word()?))
    }

    /// Reads a little-endian `f32` and separator.
    pub fn f32(&mut self) -> Result<f32> {
        Ok(f32::from_le_bytes(self.word()?))
    }

    /// Reads a three-byte reference id and separator.
    pub fn ref_id(&mut self) -> Result<RefId> {
        let bytes = self.bytes(3)?;
        let raw = u32::from(bytes[0]) << 16 | u32::from(bytes[1]) << 8 | u32::from(bytes[2]);
        Ok(RefId::from_raw(raw))
    }

    /// Reads a variable-sized value and separator.
    pub fn vsval(&mut self) -> Result<u32> {
        let start = self.position;
        let first = *self
            .data
            .get(start)
            .ok_or_else(|| self.error("missing variable-sized value"))?;
        let size = match first & 3 {
            0 => 1,
            1 => 2,
            2 => 4,
            _ => {
                return Err(SaveError::malformed(
                    self.base + start,
                    "invalid vsval size",
                ));
            }
        };
        let bytes = self.bytes(size)?;
        let mut raw = 0u32;

        for (shift, byte) in bytes.iter().enumerate() {
            raw |= u32::from(*byte) << (shift * 8);
        }

        Ok(raw >> 2)
    }

    /// Reads a pipe string.
    pub fn wstr(&mut self) -> Result<String> {
        let len = self.u16()? as usize;

        if len == 0 {
            return Ok(String::new());
        }

        let bytes = self.bytes(len)?;
        Ok(String::from_utf8_lossy(bytes).into_owned())
    }

    /// Rejects trailing data after the expected fields.
    pub fn finish(&self, section: &str) -> Result<()> {
        if self.remaining() != 0 {
            return Err(self.error(format!("{section} has {} trailing bytes", self.remaining())));
        }

        Ok(())
    }
}
