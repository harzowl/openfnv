//! Weapon and creature records used by combat.

use super::super::error::Result as FormatResult;
use super::super::game_string::GameString;
use super::super::signature::Signature;
use super::super::subrecords::RawSubrecord;
use super::parse::RecordData;
use super::types::ObjectBounds;
use crate::FormId;

/// A `WEAP` record's combat fields.
#[derive(Debug, Clone, PartialEq)]
pub struct Weapon {
    /// The file-local FormID.
    pub form_id: FormId,

    /// The editor identifier from `EDID`.
    pub editor_id: Option<GameString>,

    /// The display name from `FULL`, when present.
    pub full_name: Option<GameString>,

    /// The world model path from `MODL`.
    pub model: Option<GameString>,

    /// The `OBND` object bounds.
    pub object_bounds: Option<ObjectBounds>,

    /// Unit weight from `DATA`, in pounds.
    pub weight: Option<f32>,

    /// Maximum item health from `DATA`.
    pub health: i32,

    /// Base damage per shot from `DATA`.
    pub base_damage: i16,

    /// Magazine capacity from `DATA`.
    pub clip_size: u8,

    /// Ammo base from `NAM0`.
    pub ammo: Option<FormId>,

    /// Skill actor value from `DNAM`.
    pub skill: Option<i32>,

    /// Minimum effective range from `DNAM`, in game units.
    pub min_range: Option<f32>,

    /// Maximum effective range from `DNAM`, in game units.
    pub max_range: Option<f32>,
}

/// A `CREA` record's combat fields.
#[derive(Debug, Clone, PartialEq)]
pub struct Creature {
    /// The model path from `MODL`.
    pub model: Option<GameString>,

    /// The display name from `FULL`.
    pub full_name: Option<GameString>,

    /// Additional creature model paths from `NIFZ`.
    pub models: Vec<GameString>,

    /// The file-local FormID.
    pub form_id: FormId,

    /// The editor identifier.
    pub editor_id: Option<GameString>,

    /// The `OBND` object bounds.
    pub object_bounds: Option<ObjectBounds>,

    /// Base health from `DATA`.
    pub health: i16,

    /// Unarmed damage from `DATA`.
    pub damage: i16,

    /// Attack reach from `RNAM`, in game units.
    pub attack_reach: Option<u8>,

    /// Speed multiplier from `ACBS`; the documented default is 100.
    pub speed_multiplier: Option<u16>,

    /// Base scale from `BNAM`.
    pub base_scale: Option<f32>,
}

impl RecordData<'_> {
    /// Parses a `WEAP` record.
    pub(super) fn weapon(self) -> FormatResult<Weapon> {
        let data = self.fields.first(Signature::DATA);
        let health = data
            .filter(|field| field.data.len() >= 8)
            .map(|field| field.i32_at(4))
            .transpose()?
            .unwrap_or(0);
        let base_damage = data
            .filter(|field| field.data.len() >= 14)
            .map(|field| field.i16_at(12))
            .transpose()?
            .unwrap_or(0);
        let dnam = self.fields.first(Signature::DNAM);
        let min_range = dnam
            .filter(|field| field.data.len() >= 48)
            .map(|field| field.f32_at(44))
            .transpose()?;
        let max_range = dnam
            .filter(|field| field.data.len() >= 52)
            .map(|field| field.f32_at(48))
            .transpose()?;

        let weight = data
            .filter(|field| field.data.len() >= 12)
            .map(|field| field.f32_at(8))
            .transpose()?;
        let clip_size = data
            .filter(|field| field.data.len() >= 15)
            .map(|field| field.u8_at(14))
            .transpose()?
            .unwrap_or(0);
        let skill = dnam
            .filter(|field| field.data.len() >= 108)
            .map(|field| field.i32_at(104))
            .transpose()?;
        let ammo = self.fields.form_id(Signature::NAM0)?;

        Ok(Weapon {
            health,
            base_damage,
            clip_size,
            ammo,
            skill,
            min_range,
            max_range,
            form_id: self.form_id,
            editor_id: self.editor_id(),
            full_name: self.fields.string(Signature::FULL),
            model: self.model(),
            weight,
            object_bounds: self.object_bounds(Signature::OBND)?,
        })
    }

    /// Parses a `CREA` record.
    pub(super) fn creature(self) -> FormatResult<Creature> {
        let data = self.fields.first(Signature::DATA);
        let health = data
            .filter(|field| field.data.len() >= 6)
            .map(|field| field.i16_at(4))
            .transpose()?
            .unwrap_or(0);
        let damage = data
            .filter(|field| field.data.len() >= 10)
            .map(|field| field.i16_at(8))
            .transpose()?
            .unwrap_or(0);
        let speed_multiplier = self
            .fields
            .first(Signature::ACBS)
            .filter(|field| field.data.len() >= 16)
            .map(|field| field.u16_at(14))
            .transpose()?;
        let attack_reach = self.fields.u8(Signature::RNAM)?;
        let base_scale = self
            .fields
            .first(Signature::BNAM)
            .map(|field| field.f32_at(0))
            .transpose()?;

        Ok(Creature {
            form_id: self.form_id,
            editor_id: self.fields.string(Signature::EDID),
            full_name: self.fields.string(Signature::FULL),
            model: self.fields.string(Signature::MODL),
            models: self.fields.all(Signature::NIFZ).map(model_path).collect(),
            object_bounds: self.object_bounds(Signature::OBND)?,
            health,
            damage,
            attack_reach,
            speed_multiplier,
            base_scale,
        })
    }
}

/// Reads a `NIFZ` model path and drops its trailing null padding.
fn model_path(field: &RawSubrecord<'_>) -> GameString {
    let end = field
        .data
        .iter()
        .rposition(|byte| *byte != 0)
        .map_or(0, |index| index + 1);

    GameString::from_bytes(&field.data[..end])
}
