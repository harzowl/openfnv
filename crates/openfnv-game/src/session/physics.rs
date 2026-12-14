//! Prepared static physics swaps.

use openfnv_core::FormId;
use openfnv_physics::{CharacterConfig, PhysicsWorld};

use super::Session;

impl Session {
    /// Replaces the physics world with one prepared for `cell_id`.
    ///
    /// The character keeps its centre and loses its velocity. The host builds
    /// the static world off the main thread and swaps it in one frame.
    pub fn replace_physics(&mut self, physics: PhysicsWorld, cell_id: FormId) -> bool {
        let Some(position) = self.physics.character_position(&self.character) else {
            return false;
        };
        let Some(cell) = self.world.cell_by_id(cell_id) else {
            return false;
        };

        self.worldspace = self.world.cell(cell).and_then(|cell| cell.worldspace());
        self.physics = physics;
        self.character = self
            .physics
            .add_character(position, CharacterConfig::default());
        self.cell = cell;
        self.cell_id = cell_id;
        self.physics_pending = false;

        true
    }
}
