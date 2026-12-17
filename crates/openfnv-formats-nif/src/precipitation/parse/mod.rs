//! Graph walk and system extraction for precipitation models.

mod interpolator;
mod mesh;
mod modifier;
mod system;
mod walk;

use std::collections::HashSet;

use crate::Material;
use crate::precipitation::{PrecipitationModel, PrecipitationTransform};
use crate::prelude::*;
use crate::refs::REFERENCE_BYTES;

/// A particle-system block selected from a model root.
pub(super) struct SystemCandidate {
    /// Block index of the particle system.
    pub(super) block: u32,

    /// Accumulated model-space world transform before world-space override.
    pub(super) world: PrecipitationTransform,

    /// Exact parent billboard mode, when the parent is a billboard node.
    pub(super) parent_billboard: Option<u16>,

    /// Material inherited from ancestor properties and the system itself.
    pub(super) material: Material,
}

/// Parses every renderable precipitation system from the NIF roots.
pub(crate) fn parse_model(nif: &Nif) -> Result<PrecipitationModel> {
    let graph = walk::Graph::build(nif)?;
    let candidates = select_candidates(nif, &graph)?;
    let mut systems = Vec::new();

    for candidate in candidates {
        if let Some(system) = system::parse_system(nif, &graph, candidate)? {
            systems.push(system);
        }
    }

    Ok(PrecipitationModel { systems })
}

/// Returns whether a block type is a supported particle system.
pub(super) fn is_particle_system(type_name: &str) -> bool {
    matches!(type_name, "NiParticleSystem" | "NiMeshParticleSystem")
}

/// Returns whether a block type may be a NIF model root node.
pub(super) fn is_node_type(type_name: &str) -> bool {
    crate::scene::is_node(type_name)
}

/// Selects root particle systems and the first particle system under a root
/// child node, preserving model order and avoiding duplicate blocks.
fn select_candidates(nif: &Nif, graph: &walk::Graph) -> Result<Vec<SystemCandidate>> {
    let mut candidates = Vec::new();
    let mut seen = HashSet::new();

    for root in nif.roots() {
        let root = *root as u32;
        let Some(type_name) = nif.block_type(block_at(nif, root)?) else {
            continue;
        };

        if is_particle_system(type_name) {
            push_candidate(graph, root, &mut seen, &mut candidates)?;
            continue;
        }

        if !is_node_type(type_name) {
            continue;
        }

        let root_node = nif
            .parse_node(block_at(nif, root)?)?
            .ok_or(NifError::InvalidReference { index: root })?;

        for child in root_node.children {
            select_root_child(nif, graph, child, &mut seen, &mut candidates)?;
        }
    }

    Ok(candidates)
}

/// Adds a root child system, or the first child of a root child node.
fn select_root_child(
    nif: &Nif,
    graph: &walk::Graph,
    child: u32,
    seen: &mut HashSet<u32>,
    candidates: &mut Vec<SystemCandidate>,
) -> Result<()> {
    let Some(type_name) = nif.block_type(block_at(nif, child)?) else {
        return Ok(());
    };

    if is_particle_system(type_name) {
        push_candidate(graph, child, seen, candidates)?;

        return Ok(());
    }

    if !is_node_type(type_name) {
        return Ok(());
    }

    let node = nif
        .parse_node(block_at(nif, child)?)?
        .ok_or(NifError::InvalidReference { index: child })?;
    let Some(first) = node.children.first().copied() else {
        return Ok(());
    };

    if nif
        .block_type(block_at(nif, first)?)
        .is_some_and(is_particle_system)
    {
        push_candidate(graph, first, seen, candidates)?;
    }

    Ok(())
}

/// Adds one candidate from the graph maps.
fn push_candidate(
    graph: &walk::Graph,
    block: u32,
    seen: &mut HashSet<u32>,
    candidates: &mut Vec<SystemCandidate>,
) -> Result<()> {
    if !seen.insert(block) {
        return Ok(());
    }

    let world = graph
        .worlds
        .get(&block)
        .copied()
        .ok_or(NifError::InvalidReference { index: block })?;
    let material = graph.materials.get(&block).cloned().unwrap_or_default();
    let parent_billboard = graph.parent_billboard.get(&block).copied().flatten();

    candidates.push(SystemCandidate {
        block,
        world,
        parent_billboard,
        material,
    });

    Ok(())
}

/// Returns the block at an index from the NIF table.
pub(super) fn block_at(nif: &Nif, index: u32) -> Result<Block> {
    nif.blocks()
        .get(index as usize)
        .copied()
        .ok_or(NifError::InvalidReference { index })
}

/// Opens a block body with its type name, when the type table resolves it.
pub(super) fn cursor_for_block<'a>(
    nif: &'a Nif,
    index: u32,
) -> Result<Option<(Cursor<'a>, &'a str)>> {
    let block = block_at(nif, index)?;
    let Some(type_name) = nif.block_type(block) else {
        return Ok(None);
    };

    Ok(Some((Cursor::new(nif.block_body(block), 0), type_name)))
}

/// Resolves a nullable string-table index.
pub(super) fn string_at(nif: &Nif, index: u32) -> Result<Option<String>> {
    if index == u32::MAX {
        return Ok(None);
    }

    Ok(Some(
        nif.strings()
            .get(index as usize)
            .ok_or(NifError::InvalidString { index })?
            .clone(),
    ))
}

/// Reads a count-prefixed list of nullable block references.
pub(super) fn read_optional_refs(nif: &Nif, cursor: &mut Cursor<'_>) -> Result<Vec<u32>> {
    let count = cursor.u32()? as usize;
    cursor.ensure_count(count, REFERENCE_BYTES)?;

    let mut refs = Vec::with_capacity(count);

    for _ in 0..count {
        if let Some(index) = optional_ref(cursor, nif)? {
            refs.push(index);
        }
    }

    Ok(refs)
}
