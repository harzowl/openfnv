//! Cell water surface height resolution.

use crate::cell::{Cell, CellHandle};
use crate::world::World;

impl World {
    /// Returns the effective water surface height for a cell with water.
    ///
    /// An explicit `XCLW` height wins. A cell that inherits it uses its
    /// worldspace `NAMD` default water height, or zero when the cell has no
    /// worldspace. Cells without the water flag return `None`.
    #[must_use]
    pub fn cell_water_height(&self, cell: CellHandle) -> Option<f32> {
        self.cell_water_height_of(self.cell(cell)?)
    }

    /// Returns the water height of one cell value.
    ///
    /// Uses the explicit `XCLW` height when present, otherwise the worldspace
    /// `NAMD` default, and returns `None` when the cell has no water flag.
    pub(crate) fn cell_water_height_of(&self, cell: &Cell) -> Option<f32> {
        if !cell.data().has_water() {
            return None;
        }

        if let Some(height) = cell.data().water_height {
            return Some(height);
        }

        let height = cell
            .worldspace()
            .and_then(|worldspace| self.worldspace_data(worldspace))
            .map_or(0.0, |worldspace| worldspace.default_water_height);

        Some(height)
    }
}
