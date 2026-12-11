//! `AMEF` ammunition effects.

use crate::FormId;

use super::super::error::Result as FormatResult;
use super::super::game_string::GameString as AmmoString;
use super::super::signature::Signature;
use super::parse::RecordData;

/// One ammunition effect's parsed fields.
#[derive(Debug, Clone, PartialEq)]
pub struct AmmoEffect {
    /// The effect's FormID.
    pub form_id: FormId,

    /// The effect's editor ID.
    pub editor_id: Option<AmmoString>,

    /// The effect's display name.
    pub full_name: Option<AmmoString>,

    /// The effect type.
    pub effect_type: u32,

    /// The operation.
    pub operation: u32,

    /// The effect value.
    pub value: f32,
}

impl RecordData<'_> {
    /// Parses an `AMEF` record.
    pub(super) fn ammo_effect(self) -> FormatResult<AmmoEffect> {
        let mut effect_type = 0;
        let mut operation = 0;
        let mut value = 0.0;

        if let Some(data) = self.fields.first(Signature::DATA) {
            if data.data.len() >= 4 {
                effect_type = data.u32_at(0)?;
            }

            if data.data.len() >= 8 {
                operation = data.u32_at(4)?;
            }

            if data.data.len() >= 12 {
                value = data.f32_at(8)?;
            }
        }

        Ok(AmmoEffect {
            form_id: self.form_id,
            editor_id: self.editor_id(),
            full_name: self.fields.string(Signature::FULL),
            effect_type,
            operation,
            value,
        })
    }
}
