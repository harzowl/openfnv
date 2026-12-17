//! Geometry shape blocks.

use crate::prelude::*;

/// Bytes in one inline shape material entry: a name string index and an extra
/// data word.
///
/// The particle-system tail stores the same pair for each inline material.
pub(crate) const MATERIAL_ENTRY_BYTES: usize = 8;

/// A `NiTriShape`, `NiTriStrips` or `BSSegmentedTriShape` block.
#[derive(Debug, Clone, PartialEq)]
pub struct Shape {
    /// Shared object fields.
    pub object: Object,

    /// Geometry-data block reference.
    pub data: Option<u32>,

    /// Skin-instance block reference.
    pub skin: Option<u32>,

    /// Inline material names.
    pub materials: Vec<Option<String>>,

    /// Active material index, kept signed from the stored `u32`.
    pub active_material: i32,

    /// Stored update flag; the reader keeps it without acting on it.
    pub needs_update: bool,
}

impl Nif {
    /// Parses a block as a geometry shape; returns `None` for every other block
    /// type.
    pub fn parse_shape(&self, block: Block) -> Result<Option<Shape>> {
        if !self.block_type(block).is_some_and(is_shape) {
            return Ok(None);
        }

        let (object, mut cursor) = self.read_object_prefix(block)?;
        let data = optional_ref(&mut cursor, self)?;
        let skin = optional_ref(&mut cursor, self)?;
        let material_count = cursor.u32()? as usize;
        cursor.ensure_count(material_count, MATERIAL_ENTRY_BYTES)?;

        let mut materials = Vec::with_capacity(material_count);

        for _ in 0..material_count {
            let name_index = cursor.u32()?;
            let name = if name_index == u32::MAX {
                None
            } else {
                Some(
                    self.strings()
                        .get(name_index as usize)
                        .ok_or(NifError::InvalidString { index: name_index })?
                        .clone(),
                )
            };
            let _extra = cursor.u32()?;
            materials.push(name);
        }

        let active_material = cursor.u32()? as i32;
        let needs_update = cursor.u8()? != 0;

        Ok(Some(Shape {
            object,
            data,
            skin,
            materials,
            active_material,
            needs_update,
        }))
    }
}

/// Returns whether a block type name is a geometry shape.
pub(crate) fn is_shape(type_name: &str) -> bool {
    matches!(
        type_name,
        "NiTriShape" | "NiTriStrips" | "BSSegmentedTriShape"
    )
}
