//! Typed scene-graph nodes parsed from NIF blocks.

use crate::cursor::Cursor;
use crate::error::{NifError, Result};
use crate::nif::{Block, Nif};

/// A parsed scene-graph node.
#[derive(Debug, Clone, PartialEq)]
pub struct Node {
    /// Node name from the string table.
    pub name: Option<String>,

    /// Extra-data block references.
    pub extra_data: Vec<u32>,

    /// Controller block reference.
    pub controller: Option<u32>,

    /// Raw `NiAVObject` flags.
    pub flags: u32,

    /// Object-space translation.
    pub translation: [f32; 3],

    /// Object-space rotation, row-major.
    pub rotation: [[f32; 3]; 3],

    /// Uniform scale.
    pub scale: f32,

    /// Property block references.
    pub properties: Vec<u32>,

    /// Collision-object block reference.
    pub collision: Option<u32>,

    /// Child node references.
    pub children: Vec<u32>,

    /// Effect block references.
    pub effects: Vec<u32>,
}

impl Nif {
    /// Parses a block as a scene node.
    ///
    /// Returns `None` when the block is not a node type. Block and string
    /// references are validated against the file tables.
    pub fn parse_node(&self, block: Block) -> Result<Option<Node>> {
        let Some(type_name) = self.block_type(block) else {
            return Ok(None);
        };

        if !is_node(type_name) {
            return Ok(None);
        }

        let mut cursor = Cursor::new(self.block_body(block), 0);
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
        let extra_count = cursor.u32()?;
        let mut extra_data = Vec::with_capacity(extra_count as usize);

        for _ in 0..extra_count {
            extra_data.push(required_ref(&mut cursor, self)?);
        }

        let controller = optional_ref(&mut cursor, self)?;
        let flags = cursor.u32()?;
        let translation = [cursor.f32()?, cursor.f32()?, cursor.f32()?];
        let mut rotation = [[0.0f32; 3]; 3];

        for row in &mut rotation {
            for value in row {
                *value = cursor.f32()?;
            }
        }

        let scale = cursor.f32()?;
        let property_count = cursor.u32()?;
        let mut properties = Vec::with_capacity(property_count as usize);

        for _ in 0..property_count {
            properties.push(required_ref(&mut cursor, self)?);
        }

        let collision = optional_ref(&mut cursor, self)?;
        let child_count = cursor.u32()?;
        let mut children = Vec::with_capacity(child_count as usize);

        for _ in 0..child_count {
            children.push(required_ref(&mut cursor, self)?);
        }

        let effect_count = cursor.u32()?;
        let mut effects = Vec::with_capacity(effect_count as usize);

        for _ in 0..effect_count {
            effects.push(required_ref(&mut cursor, self)?);
        }

        Ok(Some(Node {
            name,
            extra_data,
            controller,
            flags,
            translation,
            rotation,
            scale,
            properties,
            collision,
            children,
            effects,
        }))
    }
}

/// Returns whether a block type name is a scene node.
fn is_node(type_name: &str) -> bool {
    matches!(
        type_name,
        "NiNode"
            | "BSFadeNode"
            | "BSMultiBoundNode"
            | "BSOrderedNode"
            | "BSTreeNode"
            | "BSLeafAnimNode"
            | "NiBillboardNode"
            | "NiSwitchNode"
            | "NiLODNode"
    )
}

/// Reads a required block reference.
fn required_ref(cursor: &mut Cursor<'_>, nif: &Nif) -> Result<u32> {
    let index = cursor.u32()?;

    if index as usize >= nif.blocks().len() {
        return Err(NifError::InvalidReference { index });
    }

    Ok(index)
}

/// Reads a nullable block reference.
fn optional_ref(cursor: &mut Cursor<'_>, nif: &Nif) -> Result<Option<u32>> {
    let index = cursor.u32()?;

    if index == u32::MAX {
        return Ok(None);
    }

    if index as usize >= nif.blocks().len() {
        return Err(NifError::InvalidReference { index });
    }

    Ok(Some(index))
}
