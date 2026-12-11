//! `ALCH` ingestible effects and their conditions.

use super::super::error::Result as FormatResult;
use super::super::signature::Signature;
use super::super::subrecords::RawSubrecord;
use super::fields::FieldSet;
use crate::FormId;

/// How a condition compares its function value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConditionComparison {
    /// Equal to.
    Equal,

    /// Not equal to.
    NotEqual,

    /// Greater than.
    Greater,

    /// Greater than or equal to.
    GreaterOrEqual,

    /// Less than.
    Less,

    /// Less than or equal to.
    LessOrEqual,

    /// A comparison this slice does not decode.
    Unknown,
}

impl ConditionComparison {
    /// Decodes the comparison bits of a `CTDA` type byte.
    const fn from_kind(kind: u8) -> Self {
        match kind & 0xE0 {
            0x00 => Self::Equal,
            0x20 => Self::NotEqual,
            0x40 => Self::Greater,
            0x60 => Self::GreaterOrEqual,
            0x80 => Self::Less,
            0xA0 => Self::LessOrEqual,
            _ => Self::Unknown,
        }
    }
}

/// The right-hand side of a condition comparison.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ConditionValue {
    /// A literal value.
    Literal {
        /// The literal comparison value.
        value: f32,
    },

    /// A global value resolved by the caller.
    Global {
        /// The global record.
        form_id: FormId,
    },
}

/// One `CTDA` condition on an ingestible effect.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Condition {
    /// The comparison operator.
    pub comparison: ConditionComparison,

    /// The value or global to compare against.
    pub value: ConditionValue,

    /// The condition function index.
    pub function: u32,

    /// The first function parameter.
    pub parameter_1: u32,

    /// The second function parameter.
    pub parameter_2: u32,

    /// The run-on target.
    pub run_on: u32,

    /// The reference the condition runs on.
    pub reference: FormId,

    /// Whether this condition ORs with the next one.
    pub or: bool,
}

/// One effect on an `ALCH` record.
#[derive(Debug, Clone, PartialEq)]
pub struct IngestibleEffect {
    /// The base-effect record from `EFID`.
    pub magic_effect: FormId,

    /// Effect magnitude from `EFIT`.
    pub magnitude: u32,

    /// Effect area from `EFIT`.
    pub area: u32,

    /// Effect duration in seconds from `EFIT`.
    pub duration: u32,

    /// Effect type from `EFIT`: self, touch or target.
    pub effect_type: u32,

    /// Actor value from `EFIT`, or `-1` for none.
    pub actor_value: i32,

    /// Conditions that must hold for the effect to apply.
    pub conditions: Vec<Condition>,
}

/// The `ENIT` data and effects of an `ALCH` record.
#[derive(Debug, Clone, PartialEq)]
pub struct Ingestible {
    /// Item value from `ENIT`.
    pub value: i32,

    /// `ENIT` flags, including food and medicine.
    pub flags: u8,

    /// Withdrawal effect from `ENIT`.
    pub withdrawal_effect: Option<FormId>,

    /// Addiction chance from `ENIT`.
    pub addiction_chance: f32,

    /// Consume sound from `ENIT`.
    pub sound: Option<FormId>,

    /// Effects in file order.
    pub effects: Vec<IngestibleEffect>,
}

/// Parses an `ALCH` record's `ENIT` and effect collection.
pub(super) fn ingestible(
    fields: &FieldSet<'_>,
    signature: Signature,
) -> FormatResult<Option<Ingestible>> {
    if signature != Signature::ALCH {
        return Ok(None);
    }

    let mut value = 0;
    let mut flags = 0;
    let mut withdrawal_effect = None;
    let mut addiction_chance = 0.0;
    let mut sound = None;

    if let Some(enit) = fields.first(Signature::ENIT) {
        if enit.data.len() >= 4 {
            value = enit.i32_at(0)?;
        }

        if enit.data.len() >= 5 {
            flags = enit.u8_at(4)?;
        }

        if enit.data.len() >= 12 {
            withdrawal_effect = optional_form_id(enit, 8)?;
        }

        if enit.data.len() >= 16 {
            addiction_chance = enit.f32_at(12)?;
        }

        if enit.data.len() >= 20 {
            sound = optional_form_id(enit, 16)?;
        }
    }

    Ok(Some(Ingestible {
        value,
        flags,
        withdrawal_effect,
        addiction_chance,
        sound,
        effects: effects(fields)?,
    }))
}

/// Collects the repeated `EFID`/`EFIT`/`CTDA` effect groups.
fn effects(fields: &FieldSet<'_>) -> FormatResult<Vec<IngestibleEffect>> {
    let mut effects = Vec::new();
    let mut current: Option<IngestibleEffect> = None;

    for field in fields.iter() {
        apply_effect_field(&mut current, &mut effects, field)?;
    }

    if let Some(effect) = current {
        effects.push(effect);
    }

    Ok(effects)
}

/// Applies one effect-collection field to the current effect.
fn apply_effect_field(
    current: &mut Option<IngestibleEffect>,
    effects: &mut Vec<IngestibleEffect>,
    field: &RawSubrecord<'_>,
) -> FormatResult<()> {
    match field.signature {
        Signature::EFID => {
            if let Some(effect) = current.take() {
                effects.push(effect);
            }

            *current = Some(start_effect(field)?);
        }
        Signature::EFIT => {
            if let Some(effect) = current.as_mut() {
                apply_efit(effect, field)?;
            }
        }
        Signature::CTDA => {
            if let Some(effect) = current.as_mut() {
                effect.conditions.push(condition(field)?);
            }
        }
        _ => {}
    }

    Ok(())
}

/// Starts one effect from its `EFID`.
fn start_effect(field: &RawSubrecord<'_>) -> FormatResult<IngestibleEffect> {
    Ok(IngestibleEffect {
        magic_effect: field.form_id()?,
        magnitude: 0,
        area: 0,
        duration: 0,
        effect_type: 0,
        actor_value: -1,
        conditions: Vec::new(),
    })
}

/// Applies one `EFIT` to an effect.
fn apply_efit(effect: &mut IngestibleEffect, field: &RawSubrecord<'_>) -> FormatResult<()> {
    effect.magnitude = field.u32_at(0)?;
    effect.area = field.u32_at(4)?;
    effect.duration = field.u32_at(8)?;
    effect.effect_type = field.u32_at(12)?;
    effect.actor_value = field.i32_at(16)?;

    Ok(())
}

/// Parses one `CTDA` condition.
fn condition(field: &RawSubrecord<'_>) -> FormatResult<Condition> {
    let kind = field.u8_at(0)?;
    let value = if kind & 0x04 != 0 {
        ConditionValue::Global {
            form_id: field.form_id_at(4)?,
        }
    } else {
        ConditionValue::Literal {
            value: field.f32_at(4)?,
        }
    };

    Ok(Condition {
        comparison: ConditionComparison::from_kind(kind),
        value,
        function: field.u32_at(8)?,
        parameter_1: field.u32_at(12)?,
        parameter_2: field.u32_at(16)?,
        run_on: field.u32_at(20)?,
        reference: field.form_id_at(24)?,
        or: kind & 0x01 != 0,
    })
}

/// Reads a FormID that uses zero for no reference.
fn optional_form_id(field: &RawSubrecord<'_>, offset: usize) -> FormatResult<Option<FormId>> {
    let id = field.form_id_at(offset)?;

    Ok((id.raw() != 0).then_some(id))
}
