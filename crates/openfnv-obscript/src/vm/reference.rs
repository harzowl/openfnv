//! Conversion between script reference operands and form IDs.

use openfnv_core::FormId;
use openfnv_data::{Script, ScriptReference};

use super::locals::Locals;
use crate::error::ScriptError;

/// Resolves one-based referenced-object table index to its form ID.
pub(crate) fn resolve(script: &Script, locals: &Locals, index: u16) -> Result<FormId, ScriptError> {
    if index == 0 {
        return Err(ScriptError::MissingReference);
    }

    let entry = script
        .references
        .get(usize::from(index) - 1)
        .ok_or(ScriptError::MissingReference)?;

    match entry {
        ScriptReference::Form { form } => Ok(*form),
        ScriptReference::Variable { variable_id } => {
            let form = decode_form(locals.get(*variable_id));

            if form.raw() == 0 {
                Err(ScriptError::MissingReference)
            } else {
                Ok(form)
            }
        }
    }
}

/// Encodes a form ID into the low 32 bits of a double, as scripts store refs.
pub(crate) fn encode_form(form: FormId) -> f64 {
    f64::from_bits(u64::from(form.raw()))
}

/// Reads a form ID from the low 32 bits of a stored double value.
pub(crate) fn decode_form(value: f64) -> FormId {
    FormId::from_raw(value.to_bits() as u32)
}
