//! Block-reference helpers shared by the typed block modules.

use crate::prelude::*;

/// Reads one vec3.
pub(crate) fn read_vector(cursor: &mut Cursor<'_>) -> Result<[f32; 3]> {
    Ok([cursor.f32()?, cursor.f32()?, cursor.f32()?])
}

/// Reads a required block reference.
pub(crate) fn required_ref(cursor: &mut Cursor<'_>, nif: &Nif) -> Result<u32> {
    let index = cursor.u32()?;

    if index as usize >= nif.blocks().len() {
        return Err(NifError::InvalidReference { index });
    }

    Ok(index)
}

/// Reads a nullable block reference.
pub(crate) fn optional_ref(cursor: &mut Cursor<'_>, nif: &Nif) -> Result<Option<u32>> {
    let index = cursor.u32()?;

    if index == u32::MAX {
        return Ok(None);
    }

    if index as usize >= nif.blocks().len() {
        return Err(NifError::InvalidReference { index });
    }

    Ok(Some(index))
}
