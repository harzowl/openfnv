//! Shared `NiObjectNET` and `NiAVObject` fields.

use crate::prelude::*;
use crate::refs::REFERENCE_BYTES;

/// Fields shared by nodes and shapes, in file order.
#[derive(Debug, Clone, PartialEq)]
pub struct Object {
    /// Object name from the string table; `u32::MAX` stores no name.
    pub name: Option<String>,

    /// Block indices of attached extra data.
    ///
    /// The scene reader visits these in order to find `NiStringExtraData` and
    /// `BSBound` blocks; unknown extra types are skipped.
    pub extra_data: Vec<u32>,

    /// Block index of the first controller in the object's chain.
    ///
    /// `None` when the controller reference is null.
    pub controller: Option<u32>,

    /// Flags copied from `NiAVObject`; scene extraction interprets the bits.
    pub flags: u32,

    /// Object-space translation.
    pub translation: Offset,

    /// Object-space rotation rows in file order; scene building multiplies
    /// column vectors by these rows directly.
    pub rotation: RotationMatrix,

    /// Uniform scale applied to all three axes.
    pub scale: f32,

    /// Block indices of attached property blocks.
    ///
    /// Texture, material and shader properties are resolved through these
    /// references in file order.
    pub properties: Vec<u32>,

    /// Collision-object block reference.
    pub collision: Option<u32>,
}

/// Shared object fields and the cursor positioned after the prefix.
pub(crate) struct ObjectPrefix<'a> {
    /// Decoded `NiObjectNET` and `NiAVObject` fields in file order.
    pub(crate) object: Object,

    /// Cursor left at the first block-specific field after the prefix.
    pub(crate) cursor: Cursor<'a>,
}

impl Nif {
    /// Reads the shared object prefix and returns the cursor after it.
    pub(crate) fn read_object_prefix<'a>(&'a self, block: Block) -> Result<ObjectPrefix<'a>> {
        let mut cursor = Cursor::start(self.block_body(block));
        let object = Object::read(&mut cursor, self)?;

        Ok(ObjectPrefix { object, cursor })
    }
}

impl Object {
    /// Reads `NiObjectNET` then `NiAVObject`; `u32::MAX` is the null string index.
    pub(crate) fn read(cursor: &mut Cursor<'_>, nif: &Nif) -> Result<Self> {
        let name_index = cursor.u32()?;
        let name = if name_index == u32::MAX {
            None
        } else {
            Some(
                nif.strings()
                    .get(name_index as usize)
                    .ok_or(NifError::InvalidString { index: name_index })?
                    .clone(),
            )
        };
        let extra_count = cursor.u32()? as usize;
        cursor.ensure_count(extra_count, REFERENCE_BYTES)?;

        let mut extra_data = Vec::with_capacity(extra_count);

        for _ in 0..extra_count {
            extra_data.push(required_ref(cursor, nif)?);
        }

        let controller = optional_ref(cursor, nif)?;
        let flags = cursor.u32()?;
        let translation = Components::read(cursor)?;
        let translation = Offset::new(translation.x, translation.y, translation.z);
        let row = |cursor: &mut Cursor<'_>| -> Result<RotationRow> {
            let components = Components::read(cursor)?;

            Ok(RotationRow::new(components.x, components.y, components.z))
        };
        let rotation = RotationMatrix::new(row(cursor)?, row(cursor)?, row(cursor)?);

        let scale = cursor.f32()?;
        let property_count = cursor.u32()? as usize;
        cursor.ensure_count(property_count, REFERENCE_BYTES)?;

        let mut properties = Vec::with_capacity(property_count);

        for _ in 0..property_count {
            properties.push(required_ref(cursor, nif)?);
        }

        let collision = optional_ref(cursor, nif)?;

        Ok(Self {
            name,
            extra_data,
            controller,
            flags,
            translation,
            rotation,
            scale,
            properties,
            collision,
        })
    }
}
