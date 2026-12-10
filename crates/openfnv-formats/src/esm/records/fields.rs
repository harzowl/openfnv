//! Typed access to a record's subrecord stream.

use crate::FormId;

use super::super::bytes::{f32_le, i32_le, u32_le};
use super::super::error::{FormatError, Result};
use super::super::game_string::GameString;
use super::super::signature::Signature;
use super::super::subrecords::{RawSubrecord, Subrecords};

impl RawSubrecord<'_> {
    /// Returns the field as text.
    pub(crate) fn string(&self) -> GameString {
        GameString::from_bytes(self.data)
    }

    /// Reads a `u8` from the start of the field.
    pub(crate) fn u8(&self) -> Result<u8> {
        let byte = self
            .data
            .first()
            .copied()
            .ok_or_else(|| self.too_short(1))?;

        Ok(byte)
    }

    /// Reads a `u8` at a byte position inside the field.
    pub(crate) fn u8_at(&self, byte_offset: usize) -> Result<u8> {
        let byte = self
            .data
            .get(byte_offset)
            .copied()
            .ok_or_else(|| self.too_short(byte_offset + 1))?;

        Ok(byte)
    }

    /// Reads a little-endian `i16` at a byte position inside the field.
    pub(crate) fn i16_at(&self, byte_offset: usize) -> Result<i16> {
        let slice = self.read(byte_offset, 2)?;
        let array: [u8; 2] = slice
            .try_into()
            .map_err(|_| self.too_short(byte_offset + 2))?;

        Ok(i16::from_le_bytes(array))
    }

    /// Reads a little-endian `u16` at a byte position inside the field.
    pub(crate) fn u16_at(&self, byte_offset: usize) -> Result<u16> {
        let bytes = self
            .data
            .get(byte_offset..byte_offset + 2)
            .ok_or_else(|| self.too_short(byte_offset + 2))?;

        Ok(u16::from_le_bytes([bytes[0], bytes[1]]))
    }

    /// Reads a little-endian `u32` from the start of the field.
    pub(crate) fn u32(&self) -> Result<u32> {
        self.u32_at(0)
    }

    /// Reads a little-endian `u32` at a byte position inside the field.
    pub(crate) fn u32_at(&self, byte_offset: usize) -> Result<u32> {
        u32_le(self.data, byte_offset).map_err(|_| self.too_short(byte_offset + 4))
    }

    /// Reads a little-endian `i32` at a byte position inside the field.
    pub(crate) fn i32_at(&self, byte_offset: usize) -> Result<i32> {
        i32_le(self.data, byte_offset).map_err(|_| self.too_short(byte_offset + 4))
    }

    /// Reads a little-endian `f32` at a byte position inside the field.
    pub(crate) fn f32_at(&self, byte_offset: usize) -> Result<f32> {
        f32_le(self.data, byte_offset).map_err(|_| self.too_short(byte_offset + 4))
    }

    /// Reads a file-local FormID from the start of the field.
    pub(crate) fn form_id(&self) -> Result<FormId> {
        Ok(FormId::from_raw(self.u32()?))
    }

    /// Reads a file-local FormID at a byte position inside the field.
    pub(crate) fn form_id_at(&self, byte_offset: usize) -> Result<FormId> {
        Ok(FormId::from_raw(self.u32_at(byte_offset)?))
    }

    /// Reads four RGBA bytes at a byte position inside the field.
    pub(crate) fn rgba_at(&self, byte_offset: usize) -> Result<[u8; 4]> {
        Ok([
            self.u8_at(byte_offset)?,
            self.u8_at(byte_offset + 1)?,
            self.u8_at(byte_offset + 2)?,
            self.u8_at(byte_offset + 3)?,
        ])
    }

    /// Returns a bounds-checked byte slice from the field.
    fn read(&self, byte_offset: usize, length: usize) -> Result<&[u8]> {
        let end = byte_offset
            .checked_add(length)
            .ok_or_else(|| self.too_short(byte_offset + length))?;
        let slice = self
            .data
            .get(byte_offset..end)
            .ok_or_else(|| self.too_short(end))?;

        Ok(slice)
    }

    /// Builds the error for a field that is too short.
    fn too_short(&self, expected: usize) -> FormatError {
        FormatError::FieldTooShort {
            offset: self.offset,
            signature: self.signature,
            expected,
            actual: self.data.len(),
        }
    }
}

/// All fields in one record, in file order.
pub(crate) struct FieldSet<'a> {
    fields: Vec<RawSubrecord<'a>>,
}

impl<'a> FieldSet<'a> {
    /// Parses every subrecord, keeping unknown signatures.
    pub(crate) fn parse(data: &'a [u8], base_offset: usize) -> Result<Self> {
        let mut cursor = Subrecords::new(data, base_offset);
        let mut fields = Vec::new();

        while let Some(raw) = cursor.next()? {
            fields.push(raw);
        }

        Ok(Self { fields })
    }

    /// Returns the first field with a signature.
    pub(crate) fn first(&self, signature: Signature) -> Option<&RawSubrecord<'a>> {
        self.fields
            .iter()
            .find(|field| field.signature == signature)
    }

    /// Iterates over every field with a signature.
    pub(crate) fn all<'b>(
        &'b self,
        signature: Signature,
    ) -> impl Iterator<Item = &'b RawSubrecord<'a>> + 'b {
        self.fields
            .iter()
            .filter(move |field| field.signature == signature)
    }

    /// Iterates over all fields in file order.
    pub(crate) fn iter(&self) -> impl Iterator<Item = &RawSubrecord<'a>> {
        self.fields.iter()
    }

    /// Returns the text of the first matching field.
    pub(crate) fn string(&self, signature: Signature) -> Option<GameString> {
        self.first(signature).map(RawSubrecord::string)
    }

    /// Returns the `u8` from the first matching field.
    pub(crate) fn u8(&self, signature: Signature) -> Result<Option<u8>> {
        self.first(signature).map(RawSubrecord::u8).transpose()
    }

    /// Returns the `u32` from the first matching field.
    pub(crate) fn u32(&self, signature: Signature) -> Result<Option<u32>> {
        self.first(signature).map(RawSubrecord::u32).transpose()
    }

    /// Returns the FormID from the first matching field.
    pub(crate) fn form_id(&self, signature: Signature) -> Result<Option<FormId>> {
        self.first(signature).map(RawSubrecord::form_id).transpose()
    }
}
