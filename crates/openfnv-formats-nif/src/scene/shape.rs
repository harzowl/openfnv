//! Geometry shape blocks.

use crate::prelude::*;

/// Bytes in one inline shape material entry: a name string index and an extra
/// data word.
///
/// The particle-system tail stores the same pair for each inline material.
pub(crate) const MATERIAL_ENTRY_BYTES: usize = 8;

/// One segment of a `BSSegmentedTriShape`: a run of its triangles the game
/// can show or hide on its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Segment {
    /// Segment flags byte stored alongside the triangle run.
    pub flags: u8,

    /// First triangle in the shape's triangle list.
    pub first_triangle: u32,

    /// Number of triangles in this segment.
    pub triangles: u32,
}

/// Active material selection and stored update flag for one shape.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ShapeMaterialState {
    /// Active material index, kept signed from the stored `u32`.
    pub active_material: i32,

    /// Stored update flag; the reader keeps it without acting on it.
    pub needs_update: bool,
}

/// A `NiTriShape`, `NiTriStrips` or `BSSegmentedTriShape` block.
#[derive(Debug, Clone, PartialEq)]
pub struct Shape {
    /// Shared object fields.
    pub object: Object,

    /// Block index of the shape's geometry data, or `None` when absent.
    pub data: Option<u32>,

    /// Skin-instance block reference.
    pub skin: Option<u32>,

    /// Inline material names.
    pub materials: Vec<Option<String>>,

    /// Active material index and stored update flag.
    pub state: ShapeMaterialState,
}

impl Nif {
    /// Parses a block as a geometry shape; returns `None` for every other block
    /// type.
    pub fn parse_shape(&self, block: Block) -> Result<Option<Shape>> {
        if !self.block_kind(block).is_some_and(BlockKind::is_shape) {
            return Ok(None);
        }

        let prefix = self.read_object_prefix(block)?;
        let object = prefix.object;
        let mut cursor = prefix.cursor;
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

        let state = ShapeMaterialState {
            active_material: cursor.u32()? as i32,
            needs_update: cursor.u8()? != 0,
        };

        Ok(Some(Shape {
            object,
            data,
            skin,
            materials,
            state,
        }))
    }

    /// Returns the segments of a `BSSegmentedTriShape` block.
    ///
    /// The segment table follows the ordinary shape fields at the end of the
    /// block. Its entries store the starting vertex index, the triangle count
    /// and a flags byte, with each start following on from the previous run.
    /// Returns an empty list for other blocks or a table that does not add up.
    #[must_use]
    pub fn segments(&self, block: Block) -> Vec<Segment> {
        if self.block_kind(block) != Some(BlockKind::SegmentedTriShape) {
            return Vec::new();
        }

        let bytes = self.block_body(block);
        let max_segments = bytes.len() / 9;

        for count in 1..=max_segments {
            let Some(at) = bytes.len().checked_sub(9 * count + 4) else {
                break;
            };
            let stored =
                u32::from_le_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]]);

            if stored as usize != count {
                continue;
            }

            let mut out = Vec::with_capacity(count);
            let mut next = 0u32;
            let mut valid = true;

            for index in 0..count {
                let entry = at + 4 + index * 9;
                let flags = bytes[entry];
                let start = u32::from_le_bytes([
                    bytes[entry + 1],
                    bytes[entry + 2],
                    bytes[entry + 3],
                    bytes[entry + 4],
                ]);
                let triangles = u32::from_le_bytes([
                    bytes[entry + 5],
                    bytes[entry + 6],
                    bytes[entry + 7],
                    bytes[entry + 8],
                ]);

                if triangles == 0 {
                    out.push(Segment {
                        flags,
                        first_triangle: next / 3,
                        triangles: 0,
                    });
                    continue;
                }

                if start != next {
                    valid = false;
                    break;
                }

                next = start.saturating_add(triangles.saturating_mul(3));
                out.push(Segment {
                    flags,
                    first_triangle: start / 3,
                    triangles,
                });
            }

            if valid {
                return out;
            }
        }

        Vec::new()
    }
}
