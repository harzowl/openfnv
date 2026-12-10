//! MOPP wrappers, transform shapes, and list shapes.

use std::collections::BTreeSet;

use super::super::prelude::*;
use super::super::transform::read_matrix44;
use super::super::types::{CollisionPart, CollisionShape, CollisionWarning, SkipReason};
use super::{ParsedShape, parse_child, shape_reference, skip, with_cursor};

/// Bytes after a transform shape's child reference.
const TRANSFORM_UNUSED_BYTES: usize = 8;

/// Size of a `bhkWorldObjCInfoProperty`.
const WORLD_PROPERTY_BYTES: usize = 12;

/// A list shape stores a child-shape and a child-filter property.
const LIST_PROPERTY_PAIR: usize = 2;

/// Bytes after a convex-list child reference array.
const CONVEX_LIST_UNUSED_BYTES: usize = 8;

/// Unwraps a MOPP tree shape.
///
/// The serialized MOPP code, its quantization offset, and the MOPP scale are
/// Havok-specific acceleration data. Rapier builds its own BVH from the child
/// geometry, so the child shape is the only geometry authority here.
pub(super) fn mopp(
    source: &BlockTable,
    problems: &mut Vec<CollisionWarning>,
    active: &mut BTreeSet<BlockId>,
    shape: BlockId,
    level: usize,
) -> Result<Option<ParsedShape>> {
    let Some(wrapped) = with_cursor(source, problems, shape, |reader| {
        Ok(Some(reader.read_ref()?))
    })?
    else {
        return Ok(None);
    };
    let Some(wrapped) = shape_reference(source, problems, shape, wrapped) else {
        return Ok(None);
    };

    parse_child(source, problems, active, wrapped, level + 1)
}

/// Fields of a transform shape.
struct TransformHeader {
    child: Option<BlockId>,
    material: u32,
    local: Option<Transform>,
}

/// Reads a transform shape and composes its local matrix onto the child.
pub(super) fn transform(
    table: &BlockTable,
    warnings: &mut Vec<CollisionWarning>,
    id: BlockId,
    visiting: &mut BTreeSet<BlockId>,
    depth: usize,
) -> Result<Option<ParsedShape>> {
    let Some(header) = with_cursor(table, warnings, id, |cursor| {
        let child = cursor.read_ref()?;
        let material = cursor.read_u32()?;
        let _radius = cursor.read_f32()?;
        cursor.skip(TRANSFORM_UNUSED_BYTES)?;

        let local = read_matrix44(cursor)?;

        Ok(Some(TransformHeader {
            child,
            material,
            local,
        }))
    })?
    else {
        return Ok(None);
    };

    let Some(child) = shape_reference(table, warnings, id, header.child) else {
        return Ok(None);
    };
    let Some(local) = header.local else {
        skip(table, warnings, id, SkipReason::InvalidTransform);
        return Ok(None);
    };
    let Some(child) = parse_child(table, warnings, visiting, child, depth + 1)? else {
        return Ok(None);
    };
    let filter = child.filter;

    Ok(Some(ParsedShape {
        shape: as_compound(child, local),
        filter,
        material: header.material,
    }))
}

/// Reads a flat list shape.
pub(super) fn list(
    table: &BlockTable,
    warnings: &mut Vec<CollisionWarning>,
    visiting: &mut BTreeSet<BlockId>,
    id: BlockId,
    type_name: &str,
    depth: usize,
) -> Result<Option<ParsedShape>> {
    if type_name == "bhkConvexListShape" {
        convex_list(table, id, visiting, warnings, depth)
    } else {
        plain_list(table, id, warnings, visiting, depth)
    }
}

/// Common fields of a list shape.
struct ListHeader {
    references: Vec<Option<BlockId>>,
    material: u32,
    filters: Vec<u32>,
}

/// Reads a `bhkListShape`.
fn plain_list(
    source: &BlockTable,
    shape: BlockId,
    problems: &mut Vec<CollisionWarning>,
    active: &mut BTreeSet<BlockId>,
    level: usize,
) -> Result<Option<ParsedShape>> {
    let Some(header) = with_cursor(source, problems, shape, |reader| {
        let children = read_references(reader)?;
        let surface = reader.read_u32()?;
        reader.skip(WORLD_PROPERTY_BYTES * LIST_PROPERTY_PAIR)?;

        let filters = read_filters(reader)?;

        Ok(Some(ListHeader {
            references: children,
            material: surface,
            filters,
        }))
    })?
    else {
        return Ok(None);
    };

    let children = read_parts(
        source,
        problems,
        active,
        shape,
        &header.references,
        &header.filters,
        level,
    )?;
    finish_list(children, header.material, problems, source, shape)
}

/// Reads a `bhkConvexListShape`.
fn convex_list(
    source: &BlockTable,
    shape: BlockId,
    active: &mut BTreeSet<BlockId>,
    problems: &mut Vec<CollisionWarning>,
    level: usize,
) -> Result<Option<ParsedShape>> {
    let Some(convex) = with_cursor(source, problems, shape, |reader| {
        let children = read_references(reader)?;
        let surface = reader.read_u32()?;
        let _radius = reader.read_f32()?;
        reader.skip(CONVEX_LIST_UNUSED_BYTES)?;
        reader.skip(WORLD_PROPERTY_BYTES)?;

        let _use_cached_aabb = reader.read_u8()?;
        let _closest_point_distance = reader.read_f32()?;

        Ok(Some(ListHeader {
            references: children,
            material: surface,
            filters: Vec::new(),
        }))
    })?
    else {
        return Ok(None);
    };

    let children = read_parts(
        source,
        problems,
        active,
        shape,
        &convex.references,
        &convex.filters,
        level,
    )?;
    finish_list(children, convex.material, problems, source, shape)
}

/// Reads a child reference array.
fn read_references(cursor: &mut Cursor<'_>) -> Result<Vec<Option<BlockId>>> {
    let count = cursor.read_u32()? as usize;
    let mut references = Vec::with_capacity(count);

    for _ in 0..count {
        references.push(cursor.read_ref()?);
    }

    Ok(references)
}

/// Reads a Havok filter array.
fn read_filters(cursor: &mut Cursor<'_>) -> Result<Vec<u32>> {
    let count = cursor.read_u32()? as usize;
    let mut filters = Vec::with_capacity(count);

    for _ in 0..count {
        filters.push(cursor.read_u32()?);
    }

    Ok(filters)
}

/// Parses every child reference into a flat part list.
fn read_parts(
    table: &BlockTable,
    warnings: &mut Vec<CollisionWarning>,
    visiting: &mut BTreeSet<BlockId>,
    id: BlockId,
    references: &[Option<BlockId>],
    filters: &[u32],
    depth: usize,
) -> Result<Vec<CollisionPart>> {
    let mut parts = Vec::new();

    for (index, reference) in references.iter().enumerate() {
        let Some(child_id) = shape_reference(table, warnings, id, *reference) else {
            continue;
        };
        let Some(child) = parse_child(table, warnings, visiting, child_id, depth + 1)? else {
            continue;
        };
        let filter = filters
            .get(index)
            .copied()
            .filter(|raw| *raw != 0)
            .map(super::super::filter::CollisionFilter::from_raw);

        append_parts(&mut parts, child, Transform::IDENTITY, filter);
    }

    Ok(parts)
}

/// Aggregates a list shape's child parts.
fn finish_list(
    parts: Vec<CollisionPart>,
    material: u32,
    warnings: &mut Vec<CollisionWarning>,
    table: &BlockTable,
    id: BlockId,
) -> Result<Option<ParsedShape>> {
    if parts.is_empty() {
        skip(table, warnings, id, SkipReason::Unsupported);
        return Ok(None);
    }

    Ok(Some(ParsedShape {
        shape: CollisionShape::Compound { parts },
        filter: super::super::filter::CollisionFilter::from_raw(0),
        material,
    }))
}

/// Turns a parsed child into a compound with its local transform applied.
fn as_compound(child: ParsedShape, local: Transform) -> CollisionShape {
    let filter = child.filter;
    let material = child.material;
    let parts = match child.shape {
        CollisionShape::Compound { parts } => parts,
        shape => vec![CollisionPart {
            transform: Transform::IDENTITY,
            shape,
            filter,
            material,
        }],
    };

    CollisionShape::Compound {
        parts: parts
            .into_iter()
            .map(|part| CollisionPart {
                transform: Transform::compose(local, part.transform),
                ..part
            })
            .collect(),
    }
}

/// Appends a child's parts with an additional local transform.
fn append_parts(
    parts: &mut Vec<CollisionPart>,
    child: ParsedShape,
    local: Transform,
    filter: Option<super::super::filter::CollisionFilter>,
) {
    let child_filter = child.filter;
    let material = child.material;

    match child.shape {
        CollisionShape::Compound { parts: children } => {
            parts.extend(children.into_iter().map(|part| CollisionPart {
                transform: Transform::compose(local, part.transform),
                filter: filter.unwrap_or(part.filter),
                ..part
            }));
        }
        shape => parts.push(CollisionPart {
            transform: local,
            shape,
            filter: filter.unwrap_or(child_filter),
            material,
        }),
    }
}
