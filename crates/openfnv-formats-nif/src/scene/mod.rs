//! Typed scene-graph nodes parsed from NIF blocks.

pub(crate) mod data;
pub(crate) mod geometry;
pub(crate) mod shape;

use crate::prelude::*;
use crate::refs::REFERENCE_BYTES;

/// A skeleton root's `BSBound` box in game units.
///
/// The game's character controller sizes a humanoid from this bound when the
/// skeleton carries one, scaling it by the actor's scale.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bound {
    /// Box centre in skeleton space.
    pub center: Position,

    /// Half extents of the box.
    pub half_extents: Extents,
}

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
    /// Returns the first root node's `BSBound` box, when it has one.
    #[must_use]
    pub fn bound(&self) -> Option<Bound> {
        let root = *self.roots().first()?;
        let block = *self.blocks().get(root)?;
        let node = self.parse_node(block).ok()??;

        for index in &node.object.extra_data {
            let extra = *self.blocks().get(*index as usize)?;

            if self.block_type(extra) != Some("BSBound") {
                continue;
            }

            let mut cursor = Cursor::new(self.block_body(extra), 0);
            let _name = cursor.u32().ok()?;
            let (x, y, z) = read_components(&mut cursor).ok()?;
            let center = Position::new(x, y, z);
            let (x, y, z) = read_components(&mut cursor).ok()?;
            let half_extents = Extents::new(x, y, z);

            return Some(Bound {
                center,
                half_extents,
            });
        }

        None
    }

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
        let child_count = cursor.u32()? as usize;
        cursor.ensure_count(child_count, REFERENCE_BYTES)?;

        let mut children = Vec::with_capacity(child_count);

        for _ in 0..child_count {
            children.push(required_ref(&mut cursor, self)?);
        }

        let effect_count = cursor.u32()? as usize;
        cursor.ensure_count(effect_count, REFERENCE_BYTES)?;

        let mut effects = Vec::with_capacity(effect_count);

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
