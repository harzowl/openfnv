//! Parser for model-bearing base records without a richer consumer.

use super::super::error::Result;
use super::super::error::Result as FormatResult;
use super::super::signature::Signature;
use super::fields::FieldSet;
use super::ingestible::ingestible;
use super::parse::RecordData;
use super::types::{ModelRecord, item_weight};

/// Returns an armor base's damage threshold and resistance.
pub(super) fn armor_stats(
    fields: &FieldSet<'_>,
    signature: Signature,
) -> FormatResult<(Option<f32>, Option<f32>)> {
    if signature != Signature::ARMO {
        return Ok((None, None));
    }

    let Some(dnam) = fields.first(Signature::DNAM) else {
        return Ok((None, None));
    };

    if dnam.data.len() < 8 {
        return Ok((None, None));
    }

    let resistance = f32::from(dnam.i16_at(0)?) / 100.0;

    Ok((Some(dnam.f32_at(4)?), Some(resistance)))
}

impl RecordData<'_> {
    /// Parses a model-bearing base record that has no richer consumer yet.
    pub(super) fn model_record(self, signature: Signature) -> Result<ModelRecord> {
        let (damage_threshold, damage_resistance) = armor_stats(&self.fields, signature)?;

        Ok(ModelRecord {
            signature,
            form_id: self.form_id,
            flags: self.flags,
            editor_id: self.editor_id(),
            full_name: self.fields.string(Signature::FULL),
            model: self.model(),
            object_bounds: self.object_bounds(Signature::OBND)?,
            weight: item_weight(&self.fields, signature)?,
            damage_threshold,
            damage_resistance,
            ingestible: ingestible(&self.fields, signature)?,
            abbreviation: self.fields.string(Signature::QNAM),
            ammo_effects: if signature == Signature::AMMO {
                self.fields
                    .all(Signature::RCIL)
                    .filter_map(|field| field.form_id().ok())
                    .collect()
            } else {
                Vec::new()
            },
        })
    }
}
