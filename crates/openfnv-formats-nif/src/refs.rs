//! Block-reference helpers shared by the typed block modules.

use crate::prelude::*;

/// Reads and discards the `NiObjectNET` prefix.
pub(crate) fn read_object_net(cursor: &mut Cursor<'_>, nif: &Nif) -> Result<()> {
    let _name = cursor.u32()?;
    let extra_count = cursor.u32()?;

    for _ in 0..extra_count {
        let _ = required_ref(cursor, nif)?;
    }

    let _ = optional_ref(cursor, nif)?;

    Ok(())
}

/// Reads three little-endian floats as named components.
pub(crate) fn read_components(cursor: &mut Cursor<'_>) -> Result<(f32, f32, f32)> {
    Ok((cursor.f32()?, cursor.f32()?, cursor.f32()?))
}

/// Reads a block reference; `u32::MAX` and out-of-range indices are rejected.
pub(crate) fn required_ref(cursor: &mut Cursor<'_>, nif: &Nif) -> Result<u32> {
    let index = cursor.u32()?;

    if index as usize >= nif.blocks().len() {
        return Err(NifError::InvalidReference { index });
    }

    Ok(index)
}

/// Reads a block reference; `u32::MAX` becomes `None`, any other out-of-range
/// index is an error.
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
