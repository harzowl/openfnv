//! AI package records (`PACK`): type, location target, conditions and idles.

use openfnv_core::FormId;
use openfnv_formats_esm::Signature;

use crate::{
    bytes::{text, u32_value},
    error::{DataError, Result},
    records::dialogue::DialogueCondition,
    signature::{CTDA, EDID, FULL, IDLA, IDLC, IDLF, IDLT, PKDD, PKDT, PLDT, PSDT, PTDT},
};

/// Bytes in the package header `PKDT` payload.
const PKDT_BYTES: usize = 12;

/// Bytes in the package location `PLDT` payload.
const PLDT_BYTES: usize = 12;

/// Where a package sends its actor.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct PackageLocation {
    /// Location type word from `PLDT`.
    pub location_type: u32,

    /// Location reference or value from `PLDT`.
    pub value: u32,

    /// Location radius from `PLDT`; zero when the record leaves it unset.
    pub radius: i32,
}

impl PackageLocation {
    /// Decodes one twelve-byte `PLDT` payload.
    pub fn decode(data: &[u8]) -> Result<Self> {
        if data.len() < 8 {
            return Err(DataError::WrongSize {
                signature: PLDT,
                size: data.len(),
                expected: PLDT_BYTES,
            });
        }

        let radius = if data.len() >= 12 {
            i32::from_le_bytes([data[8], data[9], data[10], data[11]])
        } else {
            0
        };

        Ok(Self {
            location_type: u32_value(PLDT, &data[..4])?,
            value: u32_value(PLDT, &data[4..8])?,
            radius,
        })
    }

    /// Returns the reference targeted by a reference-typed location.
    #[must_use]
    pub const fn reference(self) -> Option<FormId> {
        if self.location_type == 0 && self.value != 0 {
            Some(FormId::from_raw(self.value))
        } else {
            None
        }
    }
}

/// A decoded `PACK` record for AI package selection and movement.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Package {
    /// Editor ID from `EDID`.
    pub editor_id: Option<String>,

    /// Display name from `FULL`.
    pub name: Option<String>,

    /// Header flags word from `PKDT`.
    pub flags: u32,

    /// Package type byte from `PKDT`.
    pub kind: u8,

    /// Unused header byte from `PKDT` byte 5.
    pub header_unused: u8,

    /// Fallout behaviour flags from `PKDT` bytes 6..8.
    pub behavior_flags: u16,

    /// Raw type-specific flags word from `PKDT` bytes 8..10.
    pub type_flags: u16,

    /// Trailing unused header words from `PKDT` bytes 10..12.
    pub header_tail: u16,

    /// Primary package location from `PLDT`.
    pub location: PackageLocation,

    /// Conditions from `CTDA` subrecords.
    pub conditions: Vec<DialogueCondition>,

    /// Raw schedule payload bytes from `PSDT`, when present.
    pub schedule: Option<Vec<u8>>,

    /// Raw target payload bytes from `PTDT`, when present.
    pub target_data: Option<Vec<u8>>,

    /// Raw procedure data from `PKDD`, when present.
    pub procedure_data: Option<Vec<u8>>,

    /// Idle flags byte from `IDLF`.
    pub idle_flags: Option<u8>,

    /// Idle count byte from `IDLC`.
    pub idle_count: Option<u8>,

    /// Idle timer word from `IDLT`.
    pub idle_timer: Option<u32>,

    /// Idle animation forms from `IDLA`.
    pub idles: Vec<FormId>,
}

impl Package {
    /// Decodes a `PACK` subrecord stream.
    pub fn decode<'a>(fields: impl IntoIterator<Item = (Signature, &'a [u8])>) -> Result<Self> {
        let mut package = Self::default();

        for (signature, data) in fields {
            package.apply(signature, data)?;
        }

        Ok(package)
    }

    /// Applies one package subrecord.
    fn apply(&mut self, signature: Signature, data: &[u8]) -> Result<()> {
        if signature == EDID || signature == FULL {
            let value = Some(text(signature, data)?);

            if signature == EDID {
                self.editor_id = value;
            } else {
                self.name = value;
            }

            return Ok(());
        }

        match signature {
            PKDT => self.apply_header(data)?,
            PLDT => self.location = PackageLocation::decode(data)?,
            CTDA => self.conditions.push(DialogueCondition::decode(data)?),
            PSDT => self.schedule = Some(data.to_vec()),
            PTDT => self.target_data = Some(data.to_vec()),
            PKDD => self.procedure_data = Some(data.to_vec()),
            IDLF => self.idle_flags = Some(data.first().copied().unwrap_or(0)),
            IDLC => self.idle_count = Some(data.first().copied().unwrap_or(0)),
            IDLT => self.idle_timer = Some(u32_value(signature, data)?),
            IDLA => self.apply_idles(data)?,
            _ => {}
        }

        Ok(())
    }

    /// Reads the fixed `PKDT` header.
    fn apply_header(&mut self, data: &[u8]) -> Result<()> {
        if data.len() < 5 {
            return Err(DataError::WrongSize {
                signature: PKDT,
                size: data.len(),
                expected: PKDT_BYTES,
            });
        }

        self.flags = u32_value(PKDT, &data[..4])?;
        self.kind = data[4];
        self.header_unused = data.get(5).copied().unwrap_or(0);

        if data.len() >= 8 {
            self.behavior_flags = u16::from_le_bytes([data[6], data[7]]);
        }

        if data.len() >= 10 {
            self.type_flags = u16::from_le_bytes([data[8], data[9]]);
        }

        if data.len() >= 12 {
            self.header_tail = u16::from_le_bytes([data[10], data[11]]);
        }

        Ok(())
    }

    /// Appends every form link in one `IDLA` payload.
    fn apply_idles(&mut self, data: &[u8]) -> Result<()> {
        if !data.len().is_multiple_of(4) {
            return Err(DataError::WrongSize {
                signature: IDLA,
                size: data.len(),
                expected: 4,
            });
        }

        for chunk in data.as_chunks::<4>().0 {
            let raw = u32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]);

            if raw != 0 {
                self.idles.push(FormId::from_raw(raw));
            }
        }

        Ok(())
    }
}
