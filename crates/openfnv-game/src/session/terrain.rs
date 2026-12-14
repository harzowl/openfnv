//! Terrain collider window.

use openfnv_physics::PhysicsWorld;
use openfnv_world::{CellHandle, World};

/// Adds terrain colliders for every cell within `radius` of `cell`.
///
/// Cells without a landscape, heights or grid are skipped.
pub fn add_window_terrain(
    physics: &mut PhysicsWorld,
    world: &World,
    cell: CellHandle,
    radius: i32,
) {
    for handle in world.cells_around(cell, radius) {
        let Some(landscape) = world.landscape(handle) else {
            continue;
        };
        let Some(heights) = landscape.heights.as_ref() else {
            continue;
        };
        let Some(grid) = world.cell(handle).and_then(|cell| cell.grid()) else {
            continue;
        };

        let _ = physics.add_terrain(grid.x, grid.y, heights);
    }
}
