//! The configured target cell and exterior grid coordinates.

use bevy::prelude::{Resource, Vec2, Vec3};
use openfnv_formats::FormId;
use openfnv_formats::terrain::{CELL_HALF_SIZE, CELL_SIZE};
use serde::{Deserialize, Serialize};

/// Default worldspace editor ID.
pub const DEFAULT_WORLDSPACE: &str = "WastelandNV";

/// Default cell editor ID.
pub const DEFAULT_CELL: &str = "Goodsprings";

/// File-local FormID of the default worldspace in the base master.
pub const FALLBACK_WORLDSPACE: FormId = FormId::from_raw(0x000D_A726);

/// File-local FormID of the default cell in the base master.
pub const FALLBACK_CELL: FormId = FormId::from_raw(0x000D_AEBB);

/// The editor identifiers that select the cell to load.
#[derive(Debug, Clone, PartialEq, Eq, Resource)]
pub struct CellTarget {
    /// Worldspace editor ID, such as `WastelandNV`.
    pub worldspace: String,

    /// Cell editor ID, such as `Goodsprings`.
    pub cell: String,
}

impl Default for CellTarget {
    fn default() -> Self {
        Self {
            worldspace: DEFAULT_WORLDSPACE.to_string(),
            cell: DEFAULT_CELL.to_string(),
        }
    }
}

impl CellTarget {
    /// Builds a target from its two editor identifiers.
    pub fn new(worldspace: impl Into<String>, cell: impl Into<String>) -> Self {
        Self {
            worldspace: worldspace.into(),
            cell: cell.into(),
        }
    }

    /// Returns whether this target is the documented Goodsprings cell.
    ///
    /// The grid and FormID fallbacks describe Goodsprings, so they only apply
    /// when the configured names are the defaults.
    #[must_use]
    pub fn is_default(&self) -> bool {
        self.worldspace == DEFAULT_WORLDSPACE && self.cell == DEFAULT_CELL
    }
}

/// Where a cell sits in the world.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CellSpace {
    /// An exterior cell on the worldspace grid.
    Exterior {
        /// The exterior grid coordinate.
        coord: CellCoord,
    },

    /// An interior cell, addressed by its own record rather than a grid.
    Interior,
}

impl CellSpace {
    /// Returns the exterior grid coordinate, or `None` for an interior.
    #[must_use]
    pub const fn coord(self) -> Option<CellCoord> {
        match self {
            Self::Exterior { coord } => Some(coord),
            Self::Interior => None,
        }
    }

    /// Returns whether this is an interior cell.
    #[must_use]
    pub const fn is_interior(self) -> bool {
        matches!(self, Self::Interior)
    }
}

/// An exterior cell's grid coordinate.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct CellCoord {
    /// Grid X.
    pub x: i32,

    /// Grid Y.
    pub y: i32,
}

impl CellCoord {
    /// The target cell's exterior grid coordinate.
    pub const TARGET: Self = Self { x: -18, y: 0 };

    /// Builds a coordinate from its grid axes.
    #[must_use]
    pub const fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }

    /// Returns the cell's south-west corner in game space.
    ///
    /// Exterior cells are 4096 units wide and negative coordinates use the
    /// same multiplication because the origin sits at the corner, not the
    /// centre.
    #[must_use]
    pub fn origin(self) -> Vec2 {
        Vec2::new(self.x as f32 * CELL_SIZE, self.y as f32 * CELL_SIZE)
    }

    /// Returns the cell's centre in game space.
    #[must_use]
    pub fn centre(self) -> Vec2 {
        self.origin() + Vec2::splat(CELL_HALF_SIZE)
    }

    /// Returns the exterior cell containing a game-space point.
    #[must_use]
    pub fn from_game(x: f32, y: f32) -> Self {
        Self::new(
            (x / CELL_SIZE).floor() as i32,
            (y / CELL_SIZE).floor() as i32,
        )
    }

    /// Returns the exterior cell containing a Bevy-space point.
    ///
    /// Bevy X is game X and Bevy Z is negative game Y, so the two axes use
    /// opposite signs before the floor.
    #[must_use]
    pub fn from_world(position: Vec3) -> Self {
        Self::from_game(position.x, -position.z)
    }
}

impl Default for CellCoord {
    fn default() -> Self {
        Self::TARGET
    }
}
