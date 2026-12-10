//! Terrain sampling and the player spawn position for one cell.

use bevy::prelude::Vec3;
use openfnv_engine::to_bevy;
use openfnv_formats::nif::Vector3 as NifVector3;
use openfnv_formats::terrain::{GRID_SIDE, GridPoint, Terrain};

use super::target::CellCoord;
use crate::{MovementConfig, PlayerSpawn};

/// Ground height used when a cell has no decoded landscape.
const FALLBACK_GROUND_HEIGHT: f32 = 0.0;

/// Writes the player spawn from the terrain height near the cell centre.
pub(crate) fn place_spawn(
    spawn: &mut PlayerSpawn,
    movement: &MovementConfig,
    terrain: &Option<Terrain>,
    coord: CellCoord,
) {
    let ground = terrain
        .as_ref()
        .and_then(terrain_height)
        .unwrap_or(FALLBACK_GROUND_HEIGHT);

    spawn.position = spawn_position(coord, ground, movement);
}

/// Writes the player spawn at the centre of an interior cell.
///
/// Interior references are placed around the cell origin. The capsule starts
/// with its bottom on the origin plane and settles onto the floor collider.
pub(crate) fn place_interior_spawn(spawn: &mut PlayerSpawn, movement: &MovementConfig) {
    spawn.position = Vec3::new(
        0.0,
        movement.capsule_radius + movement.capsule_half_height,
        0.0,
    );
}

/// Returns the terrain height at the sample nearest the cell centre.
pub(crate) fn terrain_height(terrain: &Terrain) -> Option<f32> {
    // The 33x33 grid puts sample 16 exactly on the 4096-unit cell centre.
    terrain.height_at(GridPoint::new(GRID_SIDE / 2, GRID_SIDE / 2))
}

/// Builds the capsule centre at a ground height in Bevy space.
///
/// The cell centre is a game-space XY point and the height is game-space Z.
/// The axis seam converts the pair once, and the capsule's bottom sitting on
/// the ground means one radius plus one cylindrical half height above it.
pub(crate) fn spawn_position(
    coord: CellCoord,
    ground_height: f32,
    movement: &MovementConfig,
) -> Vec3 {
    let centre = coord.centre();
    let capsule = ground_height + movement.capsule_radius + movement.capsule_half_height;

    to_bevy(NifVector3::new(centre.x, centre.y, capsule))
}
