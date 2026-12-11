//! Parser for model-bearing base records without a richer consumer.

use super::super::error::Result;
use super::super::signature::Signature;
use super::parse::RecordData;
use super::types::{ModelRecord, item_weight};

impl RecordData<'_> {
    /// Parses a model-bearing base record that has no richer consumer yet.
    pub(super) fn model_record(self, signature: Signature) -> Result<ModelRecord> {
        Ok(ModelRecord {
            signature,
            form_id: self.form_id,
            flags: self.flags,
            editor_id: self.editor_id(),
            full_name: self.fields.string(Signature::FULL),
            model: self.model(),
            object_bounds: self.object_bounds(Signature::OBND)?,
            weight: item_weight(&self.fields, signature)?,
        })
    }
}
