//! Scene-graph transforms and inherited materials for precipitation models.

use std::collections::{HashMap, HashSet};

use crate::Material;
use crate::precipitation::PrecipitationTransform;
use crate::prelude::*;
use crate::refs::REFERENCE_BYTES;

use super::block_at;

/// Maximum node nesting followed while collecting precipitation models.
const MAX_DEPTH: usize = 64;

/// Accumulated graph state shared by candidate extraction.
#[derive(Default)]
pub(super) struct Graph {
    /// World transform of every visited node, shape and particle system.
    pub(super) worlds: HashMap<u32, PrecipitationTransform>,

    /// Material after applying the object's own properties.
    pub(super) materials: HashMap<u32, Material>,

    /// Exact parent billboard mode for every visited particle system.
    pub(super) parent_billboard: HashMap<u32, Option<u16>>,

    /// Blocks already visited, preventing cycles from repeating work.
    visited: HashSet<u32>,
}

/// Parent billboard context and depth of one visited object.
#[derive(Clone, Copy)]
struct VisitContext {
    /// Exact billboard mode of the parent node.
    billboard: Option<u16>,

    /// Current graph depth.
    depth: usize,
}

/// One visited object's composed transform and material.
struct VisitState<'a> {
    /// Parent-space transform.
    parent: PrecipitationTransform,

    /// Material inherited from the parent chain.
    inherited: &'a Material,

    /// Parent billboard context and graph depth.
    context: VisitContext,
}

impl Graph {
    /// Walks every footer root and records the graph data candidates need.
    pub(super) fn build(nif: &Nif) -> Result<Self> {
        let mut graph = Self::default();
        let root_material = Material::default();

        for root in nif.roots() {
            let state = VisitState {
                parent: PrecipitationTransform::IDENTITY,
                inherited: &root_material,
                context: VisitContext {
                    billboard: None,
                    depth: 0,
                },
            };
            graph.visit(nif, *root as u32, &state)?;
        }

        Ok(graph)
    }

    /// Visits one block and recurses through node children.
    fn visit(&mut self, nif: &Nif, index: u32, state: &VisitState<'_>) -> Result<()> {
        if state.context.depth > MAX_DEPTH {
            return Err(NifError::SceneTooDeep {
                depth: state.context.depth,
            });
        }

        if !self.visited.insert(index) {
            return Ok(());
        }

        let block = block_at(nif, index)?;
        let Some(kind) = nif.block_kind(block) else {
            return Ok(());
        };

        if kind.is_node() {
            self.visit_node(nif, index, block, kind, state)
        } else if kind.is_shape() {
            self.visit_shape(nif, index, block, state)
        } else if kind.is_particle_system() {
            self.visit_system(nif, index, block, state)
        } else {
            Ok(())
        }
    }

    /// Visits a scene node and all of its children.
    fn visit_node(
        &mut self,
        nif: &Nif,
        index: u32,
        block: Block,
        kind: BlockKind,
        state: &VisitState<'_>,
    ) -> Result<()> {
        let node = nif
            .parse_node(block)?
            .ok_or(NifError::InvalidReference { index })?;
        let world = state
            .parent
            .then_child(&PrecipitationTransform::from_object(&node.object));
        let material = self.record(nif, index, world, &node.object, state.inherited)?;
        let billboard = if kind == BlockKind::BillboardNode {
            Some(read_billboard_mode(nif, block)?)
        } else {
            None
        };

        for child in node.children {
            let child_state = VisitState {
                parent: world,
                inherited: &material,
                context: VisitContext {
                    billboard,
                    depth: state.context.depth + 1,
                },
            };
            self.visit(nif, child, &child_state)?;
        }

        Ok(())
    }

    /// Visits a shape referenced by emitter meshes or templates.
    fn visit_shape(
        &mut self,
        nif: &Nif,
        index: u32,
        block: Block,
        state: &VisitState<'_>,
    ) -> Result<()> {
        let shape = nif
            .parse_shape(block)?
            .ok_or(NifError::InvalidReference { index })?;
        let world = state
            .parent
            .then_child(&PrecipitationTransform::from_object(&shape.object));
        let _material = self.record(nif, index, world, &shape.object, state.inherited)?;

        Ok(())
    }

    /// Records a particle system's graph data without reading its modifiers.
    fn visit_system(
        &mut self,
        nif: &Nif,
        index: u32,
        block: Block,
        state: &VisitState<'_>,
    ) -> Result<()> {
        let prefix = nif.read_object_prefix(block)?;
        let object = prefix.object;
        let world = state
            .parent
            .then_child(&PrecipitationTransform::from_object(&object));
        let _material = self.record(nif, index, world, &object, state.inherited)?;
        self.parent_billboard.insert(index, state.context.billboard);

        Ok(())
    }

    /// Stores one object's world transform and applies its properties.
    fn record(
        &mut self,
        nif: &Nif,
        index: u32,
        world: PrecipitationTransform,
        object: &Object,
        inherited: &Material,
    ) -> Result<Material> {
        self.worlds.insert(index, world);

        let mut material = inherited.clone();
        nif.apply_properties(&object.properties, &mut material)?;
        self.materials.insert(index, material.clone());

        Ok(material)
    }
}

/// Reads the mode word serialized after a billboard node's children.
fn read_billboard_mode(nif: &Nif, block: Block) -> Result<u16> {
    let mut cursor = Cursor::start(nif.block_body(block));
    let _object = Object::read(&mut cursor, nif)?;
    let child_count = cursor.u32()? as usize;
    let _ = cursor.take_repeated(child_count, REFERENCE_BYTES)?;
    let effect_count = cursor.u32()? as usize;
    let _ = cursor.take_repeated(effect_count, REFERENCE_BYTES)?;

    cursor.u16()
}
