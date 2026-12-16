//! Mesh geometry resolution for mesh emitters and mesh particle templates.

use crate::precipitation::PrecipitationMesh;
use crate::prelude::*;

use super::{block_at, is_node_type};

/// Resolves geometry from a shape block or a node's first child shape.
///
/// When `tri_shape_data_only` is true, strips and other geometry layouts are
/// rejected, matching the mesh-particle template path.
pub(super) fn resolve_mesh(
    nif: &Nif,
    block_index: u32,
    tri_shape_data_only: bool,
) -> Result<Option<PrecipitationMesh>> {
    let block = block_at(nif, block_index)?;
    let Some(type_name) = nif.block_type(block) else {
        return Ok(None);
    };

    if crate::scene::shape::is_shape(type_name) {
        return shape_mesh(nif, block, tri_shape_data_only);
    }

    if !is_node_type(type_name) {
        return Ok(None);
    }

    let Some(node) = nif.parse_node(block)? else {
        return Ok(None);
    };
    let Some(first) = node.children.first().copied() else {
        return Ok(None);
    };
    let first_block = block_at(nif, first)?;
    let Some(first_type) = nif.block_type(first_block) else {
        return Ok(None);
    };

    if !crate::scene::shape::is_shape(first_type) {
        return Ok(None);
    }

    shape_mesh(nif, first_block, tri_shape_data_only)
}

/// Reads one shape's geometry data into the precipitation mesh form.
fn shape_mesh(
    nif: &Nif,
    block: Block,
    tri_shape_data_only: bool,
) -> Result<Option<PrecipitationMesh>> {
    let Some(type_name) = nif.block_type(block) else {
        return Ok(None);
    };

    if tri_shape_data_only && type_name != "NiTriShape" {
        return Ok(None);
    }

    let Some(shape) = nif.parse_shape(block)? else {
        return Ok(None);
    };
    let Some(data_index) = shape.data else {
        return Ok(None);
    };
    let data_block = block_at(nif, data_index)?;

    if tri_shape_data_only && nif.block_type(data_block) != Some("NiTriShapeData") {
        return Ok(None);
    }

    let Some(geometry) = nif.parse_geometry_data(data_block)? else {
        return Ok(None);
    };

    Ok(Some(PrecipitationMesh {
        positions: geometry.positions,
        uvs: geometry.uvs,
        indices: geometry.indices,
        bound_center: geometry.bound_center,
        bound_radius: geometry.bound_radius,
    }))
}
