//! Cell water surface queries for precipitation visibility.

use super::super::Session;

/// Water depth share of actor height that enters the swimming controller state.
const SWIMMING_DEPTH_THRESHOLD: f32 = 0.7;

impl Session {
    /// Updates the controller's swimming state from the active cell's water depth.
    pub(crate) fn update_swimming(&mut self) {
        let Some(water) = self.water_height() else {
            self.player.character.set_swimming(false);

            return;
        };

        let Some(position) = self.physics.character_position(&self.player.character) else {
            self.player.character.set_swimming(false);

            return;
        };

        let config = *self.player.character.config();
        let feet = position.z - config.center_height();
        let actor_height = config.actor_height().max(f32::EPSILON);
        let depth = (water - feet) / actor_height;

        self.player
            .character
            .set_swimming(depth >= SWIMMING_DEPTH_THRESHOLD);
    }

    /// Returns the active cell's water surface height when the cell has water.
    #[must_use]
    pub fn water_height(&self) -> Option<f32> {
        self.world_state
            .world
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .cell_water_height(self.player.cell)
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
