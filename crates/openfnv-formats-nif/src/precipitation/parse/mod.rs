//! Graph walk and system extraction for precipitation models.

mod interpolator;
mod mesh;
mod modifier;
mod system;
mod volume;
mod walk;

use std::collections::HashSet;

use crate::Material;
use crate::precipitation::{PrecipitationModel, PrecipitationSystem, PrecipitationTransform};
use crate::prelude::*;
use crate::refs::REFERENCE_BYTES;

/// Source block and parent context of one selected particle-system candidate.
pub(super) struct CandidateOrigin {
    /// Block index of the particle system.
    pub(super) block: u32,

    /// Exact parent billboard mode, when the parent is a billboard node.
    pub(super) parent_billboard: Option<u16>,
}

/// A particle-system block selected from a model root.
pub(super) struct SystemCandidate {
    /// Source block and parent billboard context.
    pub(super) origin: CandidateOrigin,

    /// Accumulated model-space world transform before world-space override.
    pub(super) world: PrecipitationTransform,

    /// Material inherited from ancestor properties and the system itself.
    pub(super) material: Material,
}

impl PrecipitationModel {
    /// Parses every renderable precipitation system from the NIF roots.
    pub(crate) fn parse(nif: &Nif) -> Result<Self> {
        let graph = walk::Graph::build(nif)?;
        let candidates = select_candidates(nif, &graph)?;
        let mut systems = Vec::new();

        for candidate in candidates {
            if let Some(system) = PrecipitationSystem::parse(nif, &graph, candidate)? {
                systems.push(system);
            }
        }

        Ok(Self { systems })
    }
}

/// Selects root particle systems and the first particle system under a root
/// child node, preserving model order and avoiding duplicate blocks.
fn select_candidates(nif: &Nif, graph: &walk::Graph) -> Result<Vec<SystemCandidate>> {
    let mut candidates = Vec::new();
    let mut seen = HashSet::new();

    for root in nif.roots() {
        let root = *root as u32;
        let Some(kind) = nif.block_kind(block_at(nif, root)?) else {
            continue;
        };

        if kind.is_particle_system() {
            push_candidate(graph, root, &mut seen, &mut candidates)?;
            continue;
        }

        if !kind.is_node() {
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
    let Some(kind) = nif.block_kind(block_at(nif, child)?) else {
        return Ok(());
    };

    if kind.is_particle_system() {
        push_candidate(graph, child, seen, candidates)?;

        return Ok(());
    }

    if !kind.is_node() {
        return Ok(());
    }

    let node = nif
        .parse_node(block_at(nif, child)?)?
        .ok_or(NifError::InvalidReference { index: child })?;
    let Some(first) = node.children.first().copied() else {
        return Ok(());
    };

    if nif
        .block_kind(block_at(nif, first)?)
        .is_some_and(BlockKind::is_particle_system)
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
        origin: CandidateOrigin {
            block,
            parent_billboard,
        },
        world,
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

/// Cursor over one block body paired with its classified block kind.
pub(super) struct BlockCursor<'a> {
    /// Cursor positioned at the first byte of the block body.
    pub(super) cursor: Cursor<'a>,

    /// Canonical block kind, or `None` for a type name outside the taxonomy.
    pub(super) kind: Option<BlockKind>,
}

impl<'a> BlockCursor<'a> {
    /// Opens a block body with its known kind, when the type table resolves it.
    ///
    /// The kind is `None` for a type name outside the canonical taxonomy so
    /// callers can distinguish unknown blocks from known kinds they ignore.
    pub(super) fn for_block(nif: &'a Nif, index: u32) -> Result<Option<Self>> {
        let block = block_at(nif, index)?;
        let Some(type_name) = nif.block_type(block) else {
            return Ok(None);
        };

        Ok(Some(Self {
            cursor: Cursor::start(nif.block_body(block)),
            kind: BlockKind::from_name(type_name),
        }))
    }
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
