//! `MGEF` magic effects.

use crate::FormId;

use super::super::{error::Result as FormatResult, game_string::GameString, signature::Signature};
use super::parse::RecordData;

/// A magic effect's `DATA` fields needed by aid items.
#[derive(Debug, Clone, PartialEq)]
pub struct MagicEffect {
    /// The effect's file-local FormID.
    pub form_id: FormId,

    /// The effect's editor identifier.
    pub editor_id: Option<GameString>,

    /// The effect's display name from `FULL`.
    pub full_name: Option<GameString>,

    /// The `DATA` flags.
    pub flags: u32,

    /// The effect archetype from `DATA`.
    pub archetype: u32,

    /// The actor value from `DATA`, or `-1` for none.
    pub actor_value: i32,
}

impl RecordData<'_> {
    /// Parses an `MGEF` record.
    pub(super) fn magic_effect(self) -> FormatResult<MagicEffect> {
        let data = self.fields.first(Signature::DATA);
        let flags = data
            .filter(|field| field.data.len() >= 4)
            .map(|field| field.u32_at(0))
            .transpose()?
            .unwrap_or(0);
        let archetype = data
            .filter(|field| field.data.len() >= 68)
            .map(|field| field.u32_at(64))
            .transpose()?
            .unwrap_or(0);
        let actor_value = data
            .filter(|field| field.data.len() >= 72)
            .map(|field| field.i32_at(68))
            .transpose()?
            .unwrap_or(-1);

        Ok(MagicEffect {
            form_id: self.form_id,
            editor_id: self.editor_id(),
            full_name: self.fields.string(Signature::FULL),
            flags,
            archetype,
            actor_value,
        })
    }
}
