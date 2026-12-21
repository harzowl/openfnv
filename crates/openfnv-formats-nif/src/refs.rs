//! Block-reference helpers shared by the typed block modules.

use crate::prelude::*;

/// Bytes in one NIF block reference: a `u32` block index or `u32::MAX` null.
pub(crate) const REFERENCE_BYTES: usize = 4;

/// Reads and discards the `NiObjectNET` prefix.
pub(crate) fn read_object_net(cursor: &mut Cursor<'_>, nif: &Nif) -> Result<()> {
    let _name = cursor.u32()?;
    let extra_count = cursor.u32()? as usize;
    cursor.ensure_count(extra_count, REFERENCE_BYTES)?;

    for _ in 0..extra_count {
        let _ = required_ref(cursor, nif)?;
    }

    let _ = optional_ref(cursor, nif)?;

    Ok(())
}

/// Three little-endian floats read from one cursor position.
pub(crate) struct Components {
    /// X axis component read first from the cursor.
    pub(crate) x: f32,

    /// Y axis component read after X.
    pub(crate) y: f32,

    /// Z axis component read after Y.
    pub(crate) z: f32,
}

impl Components {
    /// Reads three little-endian floats as named components.
    pub(crate) fn read(cursor: &mut Cursor<'_>) -> Result<Self> {
        Ok(Self {
            x: cursor.f32()?,
            y: cursor.f32()?,
            z: cursor.f32()?,
        })
    }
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
