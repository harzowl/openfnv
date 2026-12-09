//! Terrain height grids to Rapier heightfield colliders.

use bevy::prelude::*;
use openfnv_formats::nif::Vector3 as NifVector3;
use openfnv_formats::terrain::{CELL_HALF_SIZE, CELL_SIZE, GRID_SIDE, Terrain};
use rapier3d::prelude::{Array2, Collider, ColliderBuilder, Vector};

use super::CollisionLayer;
use crate::convert::to_bevy;

/// Rapier heights are already in world units, so Y needs no extra scale.
const HEIGHTFIELD_VERTICAL_SCALE: f32 = 1.0;

/// Builds the terrain collider for one cell.
///
/// The heightfield spans the cell centred on `cell_origin + CELL_HALF_SIZE`.
/// `cell_origin` is the south-west corner in game space, so the axis seam runs
/// through the same [`to_bevy`] helper as the render conversion.
///
/// Rapier addresses heightfield rows along +Z and columns along +X. The LAND
/// grid stores rows south to north while Bevy Z decreases northwards, so the
/// rows are reversed when copied; columns stay west to east.
pub fn terrain_collider(terrain: &Terrain, cell_origin: Vec2) -> Option<Collider> {
    let heights = terrain.heights.as_ref()?;
    let samples = heights.samples();
    let grid = Array2::from_fn(GRID_SIDE, GRID_SIDE, |row, column| {
        let terrain_row = GRID_SIDE - 1 - row;

        samples[terrain_row * GRID_SIDE + column]
    });
    let centre = to_bevy(NifVector3 {
        x: cell_origin.x + CELL_HALF_SIZE,
        y: cell_origin.y + CELL_HALF_SIZE,
        z: 0.0,
    });
    let scale = Vector::new(CELL_SIZE, HEIGHTFIELD_VERTICAL_SCALE, CELL_SIZE);
    let collider = ColliderBuilder::heightfield(grid, scale)
        .translation(Vector::new(centre.x, centre.y, centre.z))
        .collision_groups(CollisionLayer::World.interaction_groups())
        .build();

    Some(collider)
}
