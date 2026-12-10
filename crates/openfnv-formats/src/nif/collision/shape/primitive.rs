//! Box, sphere, capsule, cylinder, and convex-vertex shape readers.

use super::super::prelude::*;
use super::super::transform::read_vector4;
use super::super::types::{CollisionShape, CollisionWarning};
use super::{ParsedShape, with_cursor};

/// Bytes in a Havok vector4.
const VECTOR4_BYTES: usize = 16;

/// Size of a `bhkWorldObjCInfoProperty`.
const WORLD_PROPERTY_BYTES: usize = 12;

/// A convex shape stores vertex and normal properties.
const CONVEX_PROPERTY_PAIR: usize = 2;

/// Bytes after a convex shape's material and radius.
const CONVEX_UNUSED_BYTES: usize = 8;

/// Bytes after a cylinder's material and radius.
const CYLINDER_UNUSED_BYTES: usize = 8;

/// Trailing unused bytes on a cylinder shape.
const CYLINDER_TRAILING_BYTES: usize = 12;

/// Attaches a Havok material to parsed geometry.
fn parsed(shape: CollisionShape, material: u32) -> ParsedShape {
    let mut parsed = ParsedShape::new(shape);
    parsed.material = material;

    parsed
}

/// Reads a box shape.
pub(super) fn box_shape(
    table: &BlockTable,
    warnings: &mut Vec<CollisionWarning>,
    id: BlockId,
) -> Result<Option<ParsedShape>> {
    with_cursor(table, warnings, id, |cursor| {
        let surface = cursor.read_u32()?;
        let _shell = cursor.read_f32()?;
        cursor.skip(CONVEX_UNUSED_BYTES)?;

        let extents = cursor.read_vector3()?;
        let _unused = cursor.read_f32()?;

        Ok(Some(parsed(
            CollisionShape::Cuboid {
                half_extents: extents,
            },
            surface,
        )))
    })
}

/// Reads a sphere shape.
pub(super) fn sphere(
    source: &BlockTable,
    problems: &mut Vec<CollisionWarning>,
    shape: BlockId,
) -> Result<Option<ParsedShape>> {
    with_cursor(source, problems, shape, |reader| {
        let surface = reader.read_u32()?;
        let ball_radius = reader.read_f32()?;

        Ok(Some(parsed(
            CollisionShape::Sphere {
                radius: ball_radius,
            },
            surface,
        )))
    })
}

/// Reads a capsule shape.
pub(super) fn capsule(
    catalog: &BlockTable,
    findings: &mut Vec<CollisionWarning>,
    block: BlockId,
) -> Result<Option<ParsedShape>> {
    with_cursor(catalog, findings, block, |scan| {
        let surface = scan.read_u32()?;
        let _shell = scan.read_f32()?;
        scan.skip(CONVEX_UNUSED_BYTES)?;

        let point_a = scan.read_vector3()?;
        let first_radius = scan.read_f32()?;
        let point_b = scan.read_vector3()?;
        let second_radius = scan.read_f32()?;
        // The slice models one capsule radius; keep the smaller authored value.
        let radius = first_radius.min(second_radius);

        Ok(Some(parsed(
            CollisionShape::Capsule {
                first: point_a,
                second: point_b,
                radius,
            },
            surface,
        )))
    })
}

/// Reads a cylinder shape.
pub(super) fn cylinder(
    dataset: &BlockTable,
    issues: &mut Vec<CollisionWarning>,
    mesh: BlockId,
) -> Result<Option<ParsedShape>> {
    with_cursor(dataset, issues, mesh, |probe| {
        let surface = probe.read_u32()?;
        let _shell = probe.read_f32()?;
        probe.skip(CYLINDER_UNUSED_BYTES)?;

        let start = read_vector4(probe)?;
        let end = read_vector4(probe)?;
        let radius = probe.read_f32()?;
        probe.skip(CYLINDER_TRAILING_BYTES)?;

        Ok(Some(parsed(
            CollisionShape::Cylinder {
                first: start,
                second: end,
                radius,
            },
            surface,
        )))
    })
}

/// Reads a convex hull from its vertex list.
///
/// The stored half-space normals are derived data and are ignored. The shell
/// radius is padding, not a scale, so it does not move the vertices.
pub(super) fn convex_vertices(
    store: &BlockTable,
    notes: &mut Vec<CollisionWarning>,
    mesh_id: BlockId,
) -> Result<Option<ParsedShape>> {
    with_cursor(store, notes, mesh_id, |look| {
        let surface = look.read_u32()?;
        let _shell = look.read_f32()?;
        look.skip(WORLD_PROPERTY_BYTES * CONVEX_PROPERTY_PAIR)?;

        let vertex_count = look.read_u32()? as usize;
        let mut hull = Vec::with_capacity(vertex_count);

        for _ in 0..vertex_count {
            hull.push(read_vector4(look)?);
        }

        let normal_count = look.read_u32()? as usize;
        look.skip(normal_count * VECTOR4_BYTES)?;

        Ok(Some(parsed(
            CollisionShape::ConvexHull { vertices: hull },
            surface,
        )))
    })
}
