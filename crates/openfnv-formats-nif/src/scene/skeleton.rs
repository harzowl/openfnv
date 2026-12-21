//! Scene-node hierarchy capture for skeletons and animation.

use crate::prelude::*;
use crate::scene::data::node_matrix;

/// One scene node in hierarchy order.
#[derive(Debug, Clone, PartialEq)]
pub struct SceneNode {
    /// Node name from the string table, when present.
    pub name: Option<String>,

    /// Index of the parent node in the returned list, if any.
    pub parent: Option<usize>,

    /// Node-local transform relative to its parent.
    pub local: TransformMatrix,

    /// Bind-pose model-space transform.
    pub world: TransformMatrix,
}

impl Nif {
    /// Returns the scene-node hierarchy rooted at the footer roots.
    ///
    /// Only node blocks are included; shapes and other block types are skipped.
    /// Nodes are listed in depth-first traversal order.
    pub fn scene_nodes(&self) -> Result<Vec<SceneNode>> {
        let mut nodes = Vec::new();

        for root in self.roots() {
            self.visit_scene_node(*root as u32, None, TransformMatrix::IDENTITY, 0, &mut nodes)?;
        }

        Ok(nodes)
    }

    /// Visits one scene node and its node children depth-first.
    fn visit_scene_node(
        &self,
        index: u32,
        parent: Option<usize>,
        parent_world: TransformMatrix,
        depth: usize,
        nodes: &mut Vec<SceneNode>,
    ) -> Result<()> {
        let Some(checked) = self.checked_node(index, depth)? else {
            return Ok(());
        };
        let kind = checked.kind;
        let node = checked.node;
        let local = node_matrix(kind, depth, &node.object);
        let world = parent_world.multiply(&local);
        let current = nodes.len();

        nodes.push(SceneNode {
            name: node.object.name,
            parent,
            local,
            world,
        });

        for child in node.children {
            self.visit_scene_node(child, Some(current), world, depth + 1, nodes)?;
        }

        Ok(())
    }
}
