//! Shared `NiObjectNET` and `NiAVObject` fields.

use crate::prelude::*;
use crate::refs::REFERENCE_BYTES;

/// Raw `NiAVObject` flags word retained for scene interpretation.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ObjectFlags {
    /// Complete flags word including bits the scene reader ignores.
    raw: u32,
}

impl ObjectFlags {
    /// Wraps the complete flags word from the object block, preserving unknown bits.
    #[must_use]
    pub const fn new(raw: u32) -> Self {
        Self { raw }
    }

    /// Returns the complete word so callers can test bits the reader does not decode.
    #[must_use]
    pub const fn raw(self) -> u32 {
        self.raw
    }
}

/// Uniform scale applied to all three axes of a NIF object transform.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TransformScale {
    /// Scalar scale factor.
    value: f32,
}

impl TransformScale {
    /// Identity scale factor applied by unplaced objects.
    pub const IDENTITY: Self = Self::new(1.0);

    /// Builds a uniform scale factor.
    #[must_use]
    pub const fn new(value: f32) -> Self {
        Self { value }
    }

    /// Returns the scalar scale factor.
    #[must_use]
    pub const fn value(self) -> f32 {
        self.value
    }
}

impl Default for TransformScale {
    fn default() -> Self {
        Self::IDENTITY
    }
}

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
    pub flags: ObjectFlags,

    /// Object-space translation.
    pub translation: Offset,

    /// Object-space rotation rows in file order; scene building multiplies
    /// column vectors by these rows directly.
    pub rotation: RotationMatrix,

    /// Uniform scale applied to all three axes.
    pub scale: TransformScale,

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
        let flags = ObjectFlags::new(cursor.u32()?);
        let translation = Components::read(cursor)?;
        let translation = Offset::new(translation.x, translation.y, translation.z);
        let row = |cursor: &mut Cursor<'_>| -> Result<RotationRow> {
            let components = Components::read(cursor)?;

            Ok(RotationRow::new(components.x, components.y, components.z))
        };
        let rotation = RotationMatrix::new(row(cursor)?, row(cursor)?, row(cursor)?);

        let scale = TransformScale::new(cursor.f32()?);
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
