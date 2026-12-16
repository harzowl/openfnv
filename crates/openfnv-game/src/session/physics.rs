//! Prepared static physics swaps.

use openfnv_core::FormId;
use openfnv_physics::{CharacterConfig, PhysicsWorld};

use super::Session;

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
    pub fn set_move_speed(&mut self, move_speed: f32) {
        self.character.set_move_speed(move_speed);
    }

    /// Returns whether world geometry blocks the line from the eye toward the sun.
    ///
    /// Assumption to compare with retail: occlusion uses one ray from the eye
    /// against static collision; the retail sky occlusion rule has not been
    /// checked against the oracle.
    ///
    /// TODO(#366): compare sky occlusion against retail.
    #[must_use]
    pub fn sun_occluded(&self, direction: [f32; 3]) -> bool {
        let Some(pose) = self.pose() else {
            return false;
        };
        let position = pose.transform.position;
        let eye = [position.x, position.y, position.z + pose.eye_height];

        self.physics.ray_intersects(eye, direction, &self.character)
    }

    /// Replaces the physics world with one prepared for `cell_id`.
    ///
    /// The character keeps its centre and vertical motion. The host builds
    /// the static world off the main thread and swaps it in one frame.
    pub fn replace_physics(&mut self, physics: PhysicsWorld, cell_id: FormId) -> bool {
        let Some(position) = self.physics.character_position(&self.character) else {
            return false;
        };
        let Some(cell) = self.world.cell_by_id(cell_id) else {
            return false;
        };

        self.worldspace = self.world.cell(cell).and_then(|cell| cell.worldspace());

        let move_speed = self.character.move_speed();
        self.physics = physics;

        let mut character = self.physics.add_character(
            position,
            CharacterConfig {
                move_speed,
                ..CharacterConfig::default()
            },
        );
        character.copy_vertical_motion_from(&self.character);
        self.character = character;
        self.physics.refresh_queries();
        self.cell = cell;
        self.cell_id = cell_id;
        self.physics_pending = false;

        true
    }
}
