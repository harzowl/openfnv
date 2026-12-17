//! Terrain collision from a landscape height grid.

use openfnv_data::{CELL_SIZE, GRID_SIDE, HeightGrid, SAMPLE_SPACING};
use rapier3d::prelude::*;

use crate::world::{BodyHandle, PhysicsWorld, to_rapier_point};

/// The number of triangle quads along one cell edge.
const QUADS: u32 = (GRID_SIDE - 1) as u32;

/// Builds a fixed triangle mesh for one exterior cell, centred on its bounds.
///
/// `grid_x` and `grid_y` are the cell's exterior grid coordinates. Heights are
/// the reconstructed `VHGT` grid in world units.
fn terrain_collider(
    grid_x: i32,
    grid_y: i32,
    heights: &HeightGrid,
) -> Option<([f32; 3], ColliderBuilder)> {
    let half = CELL_SIZE * 0.5;
    let cell_x = grid_x as f32 * CELL_SIZE + half;
    let cell_y = grid_y as f32 * CELL_SIZE + half;
    let mut vertices = Vec::with_capacity(GRID_SIDE * GRID_SIDE);
    let mut heights_min = f32::INFINITY;
    let mut heights_max = f32::NEG_INFINITY;

    for row in 0..GRID_SIDE {
        for column in 0..GRID_SIDE {
            let x = column as f32 * SAMPLE_SPACING - half;
            let y = row as f32 * SAMPLE_SPACING - half;
            let z = heights.height(column, row).unwrap_or(0.0);
            heights_min = heights_min.min(z);
            heights_max = heights_max.max(z);
            vertices.push([x, y, z]);
        }
    }

    let center = [cell_x, cell_y, (heights_min + heights_max) * 0.5];
    let points: Vec<Vec3> = vertices
        .iter()
        .map(|point| to_rapier_point([point[0], point[1], point[2] - center[2]]))
        .collect();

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

    Some((center, ColliderBuilder::trimesh(points, indices).ok()?))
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
        let (center, shape) = terrain_collider(grid_x, grid_y, heights)?;

        Some(self.add_fixed_shape_at(center, shape, None))
    }
}
