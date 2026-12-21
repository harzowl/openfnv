//! Terrain collider window.

use std::ops::{Deref, DerefMut};

use openfnv_data::HeightGrid;
use openfnv_physics::PhysicsWorld;
use openfnv_world::{CellHandle, World};

/// Exterior grid coordinates of one captured terrain cell.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TerrainCellCoord {
    /// Exterior grid X coordinate.
    pub grid_x: i32,

    /// Exterior grid Y coordinate.
    pub grid_y: i32,
}

/// One terrain cell captured from the world for collider construction.
#[derive(Debug, Clone, PartialEq)]
pub struct TerrainCellSnapshot {
    /// Exterior grid coordinates of the cell.
    pub position: TerrainCellCoord,

    /// Height grid copied under the world read lock.
    pub heights: HeightGrid,
}

impl Deref for TerrainCellSnapshot {
    type Target = TerrainCellCoord;

    fn deref(&self) -> &Self::Target {
        &self.position
    }
}

impl DerefMut for TerrainCellSnapshot {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.position
    }
}

/// Terrain inputs for every loaded landscape in one cell window.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TerrainWindowSnapshot {
    /// Terrain cells in window order.
    pub cells: Vec<TerrainCellSnapshot>,
}

/// Counts from building terrain colliders for one window snapshot.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TerrainAddStats {
    /// Terrain colliders accepted by Rapier.
    pub added: usize,

    /// Terrain meshes Rapier rejected.
    pub rejected: usize,
}

#[bon::bon]
impl TerrainWindowSnapshot {
    /// Captures terrain inputs for every cell within `radius` of `cell`.
    ///
    /// Cells without a landscape, heights or grid are skipped. The snapshot can be
    /// built under a short read lock and turned into Rapier colliders after the
    /// lock is released.
    #[must_use]
    #[builder(start_fn = builder, finish_fn = build)]
    pub fn from_world(world: &World, cell: CellHandle, radius: i32) -> Self {
        let mut cells = Vec::new();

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

            cells.push(TerrainCellSnapshot {
                position: TerrainCellCoord {
                    grid_x: grid.x,
                    grid_y: grid.y,
                },
                heights: heights.clone(),
            });
        }

        Self { cells }
    }
}

impl TerrainAddStats {
    /// Adds terrain colliders for an already-captured window snapshot.
    pub fn add_to(physics: &mut PhysicsWorld, terrain: &TerrainWindowSnapshot) -> Self {
        let mut stats = Self::default();

        for cell in &terrain.cells {
            if physics
                .add_terrain(cell.grid_x, cell.grid_y, &cell.heights)
                .is_some()
            {
                stats.added += 1;
            } else {
                stats.rejected += 1;
            }
        }

        stats
    }

    /// Adds terrain colliders for every cell within `radius` of `cell`.
    ///
    /// Cells without a landscape, heights or grid are skipped.
    pub fn add_window(
        physics: &mut PhysicsWorld,
        world: &World,
        cell: CellHandle,
        radius: i32,
    ) -> Self {
        let snapshot = TerrainWindowSnapshot::builder()
            .world(world)
            .cell(cell)
            .radius(radius)
            .build();

        Self::add_to(physics, &snapshot)
    }
}
