//! `ECZN` encounter-zone records.

use crate::FormId;

use super::parse::RecordData;

/// An `ECZN` encounter zone.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EncounterZone {
    /// The file-local FormID.
    pub form_id: FormId,

    /// The editor identifier.
    pub editor_id: Option<super::super::game_string::GameString>,

    /// The owner FormID from `DATA`.
    pub owner: Option<FormId>,

    /// The minimum rank from `DATA`.
    pub rank: i8,

    /// The raw `DATA` flags byte.
    pub flags: u8,
}

impl EncounterZone {
    /// Returns whether the zone vetoes resets.
    #[must_use]
    pub const fn never_resets(&self) -> bool {
        self.flags & 1 != 0
    }
}

impl<'a> RecordData<'a> {
    /// Parses an `ECZN` record.
    pub(super) fn encounter_zone(self) -> super::super::error::Result<EncounterZone> {
        let data = self.fields.first(super::super::signature::Signature::DATA);

        Ok(EncounterZone {
            form_id: self.form_id,
            editor_id: self.editor_id(),
            owner: data.map(|field| field.form_id()).transpose()?,
            rank: data
                .map(|field| field.u8_at(4).map(|value| value as i8))
                .transpose()?
                .unwrap_or(0),
            flags: data.map(|field| field.u8_at(6)).transpose()?.unwrap_or(0),
        })
    }
}
