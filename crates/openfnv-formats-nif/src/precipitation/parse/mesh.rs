//! Mesh geometry resolution for mesh emitters and mesh particle templates.

use crate::precipitation::PrecipitationMesh;
use crate::prelude::*;

use super::block_at;

impl PrecipitationMesh {
    /// Resolves geometry from a shape block or a node's first child shape.
    ///
    /// When `tri_shape_data_only` is true, strips and other geometry layouts
    /// are rejected, matching the mesh-particle template path.
    pub(super) fn resolve(
        nif: &Nif,
        block_index: u32,
        tri_shape_data_only: bool,
    ) -> Result<Option<Self>> {
        let block = block_at(nif, block_index)?;
        let Some(kind) = nif.block_kind(block) else {
            return Ok(None);
        };

        if kind.is_shape() {
            return shape_mesh(nif, block, tri_shape_data_only);
        }

        if !kind.is_node() {
            return Ok(None);
        }

        let Some(node) = nif.parse_node(block)? else {
            return Ok(None);
        };
        let Some(first) = node.children.first().copied() else {
            return Ok(None);
        };
        let first_block = block_at(nif, first)?;
        let Some(first_kind) = nif.block_kind(first_block) else {
            return Ok(None);
        };

        if !first_kind.is_shape() {
            return Ok(None);
        }

        shape_mesh(nif, first_block, tri_shape_data_only)
    }
}

/// Reads one shape's geometry data into the precipitation mesh form.
fn shape_mesh(
    nif: &Nif,
    block: Block,
    tri_shape_data_only: bool,
) -> Result<Option<PrecipitationMesh>> {
    let Some(kind) = nif.block_kind(block) else {
        return Ok(None);
    };

    if tri_shape_data_only && kind != BlockKind::TriShape {
        return Ok(None);
    }

    let Some(shape) = nif.parse_shape(block)? else {
        return Ok(None);
    };
    let Some(data_index) = shape.data else {
        return Ok(None);
    };
    let data_block = block_at(nif, data_index)?;

    if tri_shape_data_only && nif.block_kind(data_block) != Some(BlockKind::TriShapeData) {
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
