//! Named record-field pairs passed to typed record decoders.

use openfnv_formats_esm::{Signature, Subrecord};

/// One decoded record field: its four-character signature and payload bytes.
///
/// Decoders accept any ordered stream of these fields, preserving file order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RecordField<'a> {
    /// Four-character subrecord signature such as `EDID` or `DATA`.
    pub signature: Signature,

    /// Payload bytes after the subrecord header and optional `XXXX` size.
    pub data: &'a [u8],
}

impl<'a> RecordField<'a> {
    /// Pairs one subrecord signature with its borrowed payload bytes.
    #[must_use]
    pub const fn new(signature: Signature, data: &'a [u8]) -> Self {
        Self { signature, data }
    }

    /// Borrows the signature and payload range of one parsed subrecord.
    #[must_use]
    pub fn from_subrecord(subrecord: &'a Subrecord) -> Self {
        Self {
            signature: subrecord.signature(),
            data: subrecord.data(),
        }
    }
}

impl<'a> From<&'a Subrecord> for RecordField<'a> {
    fn from(subrecord: &'a Subrecord) -> Self {
        Self::from_subrecord(subrecord)
    }
}

/// One record field whose payload is owned by a decoder accumulator.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct OwnedRecordField {
    /// Four-character subrecord signature such as `SCHR` or `SCDA`.
    pub(crate) signature: Signature,

    /// Copied payload bytes retained until the grouped field run is decoded.
    pub(crate) data: Vec<u8>,
}

impl OwnedRecordField {
    /// Copies one borrowed record field into an owned accumulator entry.
    pub(crate) fn new(field: RecordField<'_>) -> Self {
        Self {
            signature: field.signature,
            data: field.data.to_vec(),
        }
    }

    /// Borrows this owned field as a decoder input.
    pub(crate) fn as_field(&self) -> RecordField<'_> {
        RecordField::new(self.signature, self.data.as_slice())
    }
}
