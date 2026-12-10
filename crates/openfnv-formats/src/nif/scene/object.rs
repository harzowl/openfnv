//! Shared `NiObjectNET` and `NiAVObject` prefix parsing.

use super::super::error::Result;
use super::super::math::Transform;
use super::super::reader::Cursor;
use super::super::types::BlockId;

/// The base metadata shared by every named object.
pub(crate) struct ObjectNet {
    /// The fixed-string index for the object name.
    pub(crate) name: Option<u32>,
}

/// The metadata carried by a scene-graph object.
pub(crate) struct AvObject {
    /// The fixed-string index for the object name.
    pub(crate) name: Option<u32>,

    /// The object's local transform.
    pub(crate) transform: Transform,

    /// Attached property references.
    pub(crate) properties: Vec<Option<BlockId>>,
}

/// Reads a name, extra-data list, and controller reference.
pub(crate) fn read_object_net(cursor: &mut Cursor<'_>) -> Result<ObjectNet> {
    let name = cursor.read_string_index()?;
    let extra_count = cursor.read_u32()?;
    cursor.skip(extra_count as usize * 4)?;

    let _controller = cursor.read_ref()?;

    Ok(ObjectNet { name })
}

/// Reads the full `NiAVObject` prefix used by nodes and shapes.
pub(crate) fn read_av_object(cursor: &mut Cursor<'_>, bs_version: u32) -> Result<AvObject> {
    let object = read_object_net(cursor)?;

    // Bethesda streams above 26 widened the flags word from 16 to 32 bits.
    if bs_version > 26 {
        let _flags = cursor.read_u32()?;
    } else {
        let _flags = cursor.read_u16()?;
    }

    let transform = cursor.read_transform()?;
    let property_count = cursor.read_u32()?;
    let mut properties = Vec::new();

    for _ in 0..property_count {
        properties.push(cursor.read_ref()?);
    }

    let _collision_object = cursor.read_ref()?;

    Ok(AvObject {
        name: object.name,
        transform,
        properties,
    })
}
