//! Collision shape dispatch and the recursive shape tree.

mod compound;
mod mesh;
mod primitive;

use std::collections::BTreeSet;

use super::filter::CollisionFilter;
use super::open_block;
use super::prelude::*;
use super::types::{CollisionShape, CollisionWarning, SkipReason};

/// Maximum recursion depth for list and transform shapes.
const MAX_SHAPE_DEPTH: usize = 64;

/// One parsed shape with the filter and material stored beside its geometry.
#[derive(Debug, Clone)]
pub(crate) struct ParsedShape {
    /// Parsed geometry.
    pub(crate) shape: CollisionShape,

    /// Filter attached to this shape node.
    pub(crate) filter: CollisionFilter,

    /// Havok material attached to this shape node.
    pub(crate) material: u32,
}

impl ParsedShape {
    /// Builds a shape with the default filter and material.
    pub(crate) const fn new(shape: CollisionShape) -> Self {
        Self {
            shape,
            filter: CollisionFilter::from_raw(0),
            material: 0,
        }
    }
}

/// Parses one shape tree.
pub(crate) fn parse(
    table: &BlockTable,
    warnings: &mut Vec<CollisionWarning>,
    id: BlockId,
) -> Result<Option<ParsedShape>> {
    let mut visiting = BTreeSet::new();

    parse_inner(table, warnings, &mut visiting, id, 0)
}

/// Parses one shape tree while sharing the cycle-detection set.
pub(super) fn parse_child(
    table: &BlockTable,
    warnings: &mut Vec<CollisionWarning>,
    visiting: &mut BTreeSet<BlockId>,
    id: BlockId,
    depth: usize,
) -> Result<Option<ParsedShape>> {
    parse_inner(table, warnings, visiting, id, depth)
}

/// Parses one shape after checking for cycles and excessive depth.
fn parse_inner(
    catalog: &BlockTable,
    diagnostics: &mut Vec<CollisionWarning>,
    live: &mut BTreeSet<BlockId>,
    node: BlockId,
    level: usize,
) -> Result<Option<ParsedShape>> {
    if level >= MAX_SHAPE_DEPTH || !live.insert(node) {
        skip(catalog, diagnostics, node, SkipReason::Cycle);
        return Ok(None);
    }

    let Some(type_name) = catalog.type_name(node) else {
        skip(catalog, diagnostics, node, SkipReason::MissingReference);
        live.remove(&node);
        return Ok(None);
    };

    let result = dispatch(catalog, diagnostics, live, type_name, node, level);
    live.remove(&node);

    result
}

/// Dispatches a shape by its class name.
fn dispatch(
    table: &BlockTable,
    warnings: &mut Vec<CollisionWarning>,
    visiting: &mut BTreeSet<BlockId>,
    type_name: &str,
    id: BlockId,
    depth: usize,
) -> Result<Option<ParsedShape>> {
    match type_name {
        "bhkBoxShape" => primitive::box_shape(table, warnings, id),
        "bhkSphereShape" => primitive::sphere(table, warnings, id),
        "bhkCapsuleShape" => primitive::capsule(table, warnings, id),
        "bhkCylinderShape" => primitive::cylinder(table, warnings, id),
        "bhkConvexVerticesShape" => primitive::convex_vertices(table, warnings, id),
        "bhkPackedNiTriStripsShape" => mesh::packed(table, warnings, id),
        "bhkNiTriStripsShape" => mesh::strips(table, warnings, id),
        "bhkMoppBvTreeShape" => compound::mopp(table, warnings, visiting, id, depth),
        "bhkTransformShape" | "bhkConvexTransformShape" => {
            compound::transform(table, warnings, id, visiting, depth)
        }
        "bhkListShape" | "bhkConvexListShape" => {
            compound::list(table, warnings, visiting, id, type_name, depth)
        }
        _ => {
            skip(table, warnings, id, SkipReason::Unsupported);
            Ok(None)
        }
    }
}

/// Opens a shape body, recording a missing block before returning.
pub(super) fn open_or_skip<'a>(
    table: &'a BlockTable,
    warnings: &mut Vec<CollisionWarning>,
    id: BlockId,
) -> Option<Cursor<'a>> {
    let Some(cursor) = open_block(table, id) else {
        skip(table, warnings, id, SkipReason::MissingReference);
        return None;
    };

    Some(cursor)
}

/// Runs a body reader on a shape cursor, or records a missing block.
pub(super) fn with_cursor<T>(
    table: &BlockTable,
    warnings: &mut Vec<CollisionWarning>,
    id: BlockId,
    read: impl FnOnce(&mut Cursor<'_>) -> Result<Option<T>>,
) -> Result<Option<T>> {
    let Some(mut cursor) = open_or_skip(table, warnings, id) else {
        return Ok(None);
    };

    read(&mut cursor)
}

/// Returns a referenced collision shape after validating the block index.
pub(super) fn shape_reference(
    table: &BlockTable,
    warnings: &mut Vec<CollisionWarning>,
    owner: BlockId,
    reference: Option<BlockId>,
) -> Option<BlockId> {
    let Some(id) = reference else {
        skip(table, warnings, owner, SkipReason::MissingReference);
        return None;
    };

    if table.contains(id) && matches!(table.block_type(id), Some(BlockType::Collision)) {
        Some(id)
    } else {
        skip(table, warnings, owner, SkipReason::MissingReference);
        None
    }
}

/// Records a skipped collision block.
pub(super) fn skip(
    table: &BlockTable,
    warnings: &mut Vec<CollisionWarning>,
    id: BlockId,
    reason: SkipReason,
) {
    let type_name = table.type_name(id).unwrap_or("").to_string();

    warnings.push(CollisionWarning::SkippedShape {
        shape: id,
        type_name,
        reason,
    });
}
