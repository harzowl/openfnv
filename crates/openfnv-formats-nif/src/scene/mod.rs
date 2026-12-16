//! Typed scene-graph nodes parsed from NIF blocks.

pub(crate) mod data;
pub(crate) mod geometry;
pub(crate) mod shape;

use crate::prelude::*;

/// A parsed scene-graph node.
#[derive(Debug, Clone, PartialEq)]
pub struct Node {
    /// Shared object fields.
    pub object: Object,

    /// Block indices of child nodes, visited depth-first by the scene builder.
    pub children: Vec<u32>,

    /// Effect block references; the scene builder does not visit them.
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

        let (object, mut cursor) = self.read_object_prefix(block)?;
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
            object,
            children,
            effects,
        }))
    }
}

/// Returns whether a block type name is a scene node.
pub(crate) fn is_node(type_name: &str) -> bool {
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
