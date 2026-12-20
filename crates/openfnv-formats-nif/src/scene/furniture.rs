//! Furniture placement markers stored in `BSFurnitureMarker` extra data.

use openfnv_core::Position;

use crate::prelude::*;
use crate::scene::is_node;

/// One furniture marker in model space.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FurnitureMarker {
    /// Marker translation in model space.
    pub position: Position,

    /// Marker heading in radians.
    pub heading: f32,

    /// Marker kind or index byte from the file.
    pub kind: u8,
}

/// Bytes occupied by one serialized furniture marker record.
const MARKER_BYTES: usize = 16;

impl Nif {
    /// Returns every furniture marker attached to a scene node's extra data.
    pub fn furniture_markers(&self) -> Result<Vec<FurnitureMarker>> {
        let mut markers = Vec::new();

        for index in 0..self.blocks().len() {
            let Some(block) = self.blocks().get(index).copied() else {
                continue;
            };
            let Some(type_name) = self.block_type(block) else {
                continue;
            };

            if !is_node(type_name) {
                continue;
            }

            let Some(node) = self.parse_node(block)? else {
                continue;
            };

            for extra_index in &node.object.extra_data {
                let Some(extra) = self.blocks().get(*extra_index as usize).copied() else {
                    continue;
                };

                if self.block_type(extra) != Some("BSFurnitureMarker") {
                    continue;
                }

                parse_furniture_marker_block(self.block_body(extra), &mut markers)?;
            }
        }

        Ok(markers)
    }
}

/// Parses one `BSFurnitureMarker` extra-data block body.
fn parse_furniture_marker_block(body: &[u8], out: &mut Vec<FurnitureMarker>) -> Result<()> {
    let mut cursor = Cursor::new(body, 0);
    let _name = cursor.u32()?;
    let count = cursor.u32()? as usize;
    cursor.ensure_count(count, MARKER_BYTES)?;

    for _ in 0..count {
        let x = cursor.f32()?;
        let y = cursor.f32()?;
        let z = cursor.f32()?;
        let heading_raw = cursor.u16()?;
        let kind = cursor.u8()?;
        let _reserved = cursor.u8()?;
        let heading = if heading_raw & 0x8000 != 0 {
            f32::from(heading_raw as i16) / 1000.0
        } else {
            f32::from(heading_raw) / 1000.0
        };

        out.push(FurnitureMarker {
            position: Position::new(x, y, z),
            heading,
            kind,
        });
    }

    Ok(())
}
