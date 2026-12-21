//! Terrain collision from a landscape height grid.

use openfnv_core::Position;
use openfnv_data::{CellGrid, HeightGrid};
use rapier3d::prelude::*;

use crate::world::{BodyHandle, PhysicsWorld, to_rapier_point};

/// One exterior cell's terrain mesh and the body centre it is built around.
struct TerrainCollider {
    /// Cell centre in game coordinates, stored as the body translation.
    center: Position,

    /// Triangle mesh collider compiled from the landscape height grid.
    shape: ColliderBuilder,
}

/// Builds a fixed triangle mesh for one exterior cell, centred on its bounds.
///
/// `grid_x` and `grid_y` are the cell's exterior grid coordinates. Heights are
/// the reconstructed `VHGT` grid in world units.
fn terrain_collider(grid_x: i32, grid_y: i32, heights: &HeightGrid) -> Option<TerrainCollider> {
    let cell_size = CellGrid::world_size().value();
    let side = HeightGrid::side();
    let spacing = HeightGrid::sample_spacing().value();
    let quads = (side - 1) as u32;
    let half = cell_size * 0.5;
    let cell_x = grid_x as f32 * cell_size + half;
    let cell_y = grid_y as f32 * cell_size + half;
    let mut vertices = Vec::with_capacity(side * side);
    let mut heights_min = f32::INFINITY;
    let mut heights_max = f32::NEG_INFINITY;

    for row in 0..side {
        for column in 0..side {
            let x = column as f32 * spacing - half;
            let y = row as f32 * spacing - half;
            let z = heights.height(column, row).unwrap_or(0.0);
            heights_min = heights_min.min(z);
            heights_max = heights_max.max(z);
            vertices.push(Position::new(x, y, z));
        }
    }

    let center = Position::new(cell_x, cell_y, (heights_min + heights_max) * 0.5);
    let points: Vec<Vec3> = vertices
        .iter()
        .map(|point| to_rapier_point(Position::new(point.x, point.y, point.z - center.z)))
        .collect();

    let mut indices = Vec::with_capacity(quads as usize * quads as usize * 6);

    for row in 0..quads {
        for column in 0..quads {
            let corner = row * side as u32 + column;
            let right = corner + 1;
            let above = corner + side as u32;
            let diagonal = above + 1;

            indices.extend_from_slice(&[[corner, right, above], [right, diagonal, above]]);
        }
    }

    Some(TerrainCollider {
        center,
        shape: ColliderBuilder::trimesh(points, indices).ok()?,
    })
}

impl PhysicsWorld {
    /// Adds a fixed terrain collider for one exterior cell.
    ///
    /// Returns `None` when Rapier rejects the generated triangle mesh instead
    /// of panicking during a streamed collision build.
    pub fn add_terrain(
        &mut self,
        grid_x: i32,
        grid_y: i32,
        heights: &HeightGrid,
    ) -> Option<BodyHandle> {
        let TerrainCollider { center, shape } = terrain_collider(grid_x, grid_y, heights)?;

        Some(self.add_fixed_shape_at(center, shape, None))
    }
}
