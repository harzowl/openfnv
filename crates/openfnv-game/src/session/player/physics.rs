//! Prepared static physics swaps.

use openfnv_core::{FormId, GameUnitsPerSecond};
use openfnv_physics::PhysicsWorld;

use super::super::Session;
use super::character::move_speed_for;

impl Session {
    /// Sets whether temporary free-flight mode is active.
    // TODO(#239): remove with the retail console.
    pub fn set_flying(&mut self, flying: bool) {
        self.flying = flying;
    }

    /// Returns the character's ground speed in game units per second.
    #[must_use]
    pub fn move_speed(&self) -> f32 {
        self.character.move_speed()
    }

    /// Changes the character's ground speed in game units per second.
    pub fn set_move_speed(&mut self, move_speed: GameUnitsPerSecond) {
        self.character.set_move_speed(move_speed);
    }

    /// Applies a SpeedMult actor value to ground speed using the loaded GMSTs.
    pub fn set_speed_multiplier(&mut self, speed_multiplier: f32) {
        let speed = move_speed_for(
            &self
                .world
                .read()
                .unwrap_or_else(std::sync::PoisonError::into_inner),
            speed_multiplier,
        );

        self.character
            .set_move_speed(GameUnitsPerSecond::new(speed));
    }

    /// Holds player physics until the host swaps in prepared static collision.
    ///
    /// Interior cells start without static geometry; pausing gravity and
    /// movement avoids sinking the player before the collision worker arrives.
    pub fn hold_for_collision(&mut self) {
        self.physics_pending = true;
    }

    /// Replaces the physics world with one prepared for `cell_id`.
    ///
    /// The character keeps its centre and vertical motion. The host builds
    /// the static world off the main thread and swaps it in one frame.
    pub fn replace_physics(&mut self, physics: PhysicsWorld, cell_id: FormId) -> bool {
        let Some(position) = self.physics.character_position(&self.character) else {
            return false;
        };
        let Some(cell) = self
            .world
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .cell_by_id(cell_id)
        else {
            return false;
        };

        if let Err(error) = self.ensure_window(cell) {
            tracing::warn!(%error, "cell window payload could not be loaded");

            return false;
        }

        self.worldspace = {
            let world = self
                .world
                .read()
                .unwrap_or_else(std::sync::PoisonError::into_inner);

            world.cell(cell).and_then(|cell| cell.worldspace())
        };

        let config = *self.character.config();
        let actors = self.capture_actor_characters();
        self.physics = physics;

        let mut character = self.physics.add_character(position, config);
        character.copy_vertical_motion_from(&self.character);
        self.character = character;
        self.cell = cell;
        self.cell_id = cell_id;
        self.restore_actor_characters(actors);
        self.sync_actor_characters();
        self.physics.refresh_queries();
        self.physics_pending = false;

        true
    }
}
