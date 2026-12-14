//! Terrain collision from a landscape height grid.

use openfnv_data::{CELL_SIZE, GRID_SIDE, HeightGrid, SAMPLE_SPACING};
use rapier3d::prelude::*;

use crate::world::{BodyHandle, PhysicsWorld, to_rapier_point};

/// The number of triangle quads along one cell edge.
const QUADS: u32 = (GRID_SIDE - 1) as u32;

/// Builds a fixed triangle mesh for one exterior cell.
///
/// `grid_x` and `grid_y` are the cell's exterior grid coordinates. Heights are
/// the reconstructed `VHGT` grid in world units.
#[must_use]
pub fn terrain_collider(grid_x: i32, grid_y: i32, heights: &HeightGrid) -> Option<ColliderBuilder> {
    let mut vertices = Vec::with_capacity(GRID_SIDE * GRID_SIDE);

    for row in 0..GRID_SIDE {
        for column in 0..GRID_SIDE {
            let x = grid_x as f32 * CELL_SIZE + column as f32 * SAMPLE_SPACING;
            let y = grid_y as f32 * CELL_SIZE + row as f32 * SAMPLE_SPACING;
            let z = heights.height(column, row).unwrap_or(0.0);

            vertices.push(to_rapier_point([x, y, z]));
        }
    }

    let mut indices = Vec::with_capacity(QUADS as usize * QUADS as usize * 6);

    for row in 0..QUADS {
        for column in 0..QUADS {
            let corner = row * GRID_SIDE as u32 + column;
            let right = corner + 1;
            let above = corner + GRID_SIDE as u32;
            let diagonal = above + 1;

            indices.extend_from_slice(&[[corner, right, above], [right, diagonal, above]]);
        }
    }

    ColliderBuilder::trimesh(vertices, indices).ok()
}

impl PhysicsWorld {
    /// Adds a fixed terrain collider for one exterior cell.
    ///
    /// Panics when Rapier rejects the generated grid.
    #[must_use]
    pub fn add_terrain(&mut self, grid_x: i32, grid_y: i32, heights: &HeightGrid) -> BodyHandle {
        let shape = terrain_collider(grid_x, grid_y, heights).expect("valid terrain grid");

        self.add_fixed_shape(shape)
    }
}
