//! `NPC_` actor bases.

use super::super::error::Result as FormatResult;
use super::super::game_string::GameString as NpcString;
use super::super::signature::Signature;
use super::parse::RecordData;
use super::types::ObjectBounds;
use crate::FormId;

/// One `NPC_` record's base stats.
#[derive(Debug, Clone, PartialEq)]
pub struct Npc {
    /// The file-local FormID.
    pub form_id: FormId,

    /// The actor's editor identifier.
    pub editor_id: Option<NpcString>,

    /// The actor's display name from `FULL`.
    pub full_name: Option<NpcString>,

    /// The actor's model path from `MODL`.
    pub model: Option<NpcString>,

    /// The actor's `OBND` bounds.
    pub object_bounds: Option<ObjectBounds>,

    /// Base health from `DATA`.
    pub health: i32,

    /// SPECIAL values from `DATA`.
    pub special: [u8; 7],

    /// Skill values from `DNAM`.
    pub skills: [u8; 14],
}

impl RecordData<'_> {
    /// Parses an `NPC_` record.
    pub(super) fn npc(self) -> FormatResult<Npc> {
        let mut health = 0;
        let mut special = [0; 7];

        if let Some(data) = self.fields.first(Signature::DATA) {
            if data.data.len() >= 4 {
                health = data.i32_at(0)?;
            }

            for (index, value) in special.iter_mut().enumerate() {
                if let Some(byte) = data.data.get(4 + index) {
                    *value = *byte;
                }
            }
        }

        let mut skills = [0; 14];

        if let Some(dnam) = self.fields.first(Signature::DNAM) {
            for (index, value) in skills.iter_mut().enumerate() {
                if let Some(byte) = dnam.data.get(index) {
                    *value = *byte;
                }
            }
        }

        Ok(Npc {
            form_id: self.form_id,
            editor_id: self.fields.string(Signature::EDID),
            full_name: self.fields.string(Signature::FULL),
            model: self.model(),
            object_bounds: self.object_bounds(Signature::OBND)?,
            health,
            special,
            skills,
        })
    }
}
