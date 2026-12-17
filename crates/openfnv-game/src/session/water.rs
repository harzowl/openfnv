//! Cell water surface queries for precipitation visibility.

use super::Session;

impl Session {
    /// Returns the active cell's water surface height when the cell has water.
    #[must_use]
    pub fn water_height(&self) -> Option<f32> {
        self.world
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .cell_water_height(self.cell)
    }

    /// Returns whether the camera eye sits below the active cell's water surface.
    ///
    /// Retail hides precipitation below the player's relevant water height,
    /// which is the active cell's surface once a cell has water.
    #[must_use]
    pub fn is_underwater(&self) -> bool {
        let Some(water) = self.water_height() else {
            return false;
        };
        let Some(pose) = self.pose() else {
            return false;
        };

        pose.transform.position.z + pose.eye_height < water
    }
}
