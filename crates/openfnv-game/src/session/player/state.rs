//! Player pose, cell identity, flight and jump state owned by the session.

use std::ops::{Deref, DerefMut};

use openfnv_core::{FormId, PlanarDirection, Position};
use openfnv_data::Rotation;
use openfnv_physics::{Character, PhysicsWorld};
use openfnv_world::{CellHandle, FormHandle};

use crate::session::{Input, LOOK_LIMIT, Pose};

/// Cell handle, free-flight, pending-collision and jump latch state.
pub(crate) struct PlayerCellState {
    /// Cell containing the player; replaced on teleport.
    pub(crate) cell: CellHandle,

    /// Temporary free-flight mode.
    pub(crate) flying: bool,

    /// Whether a prepared physics world is still on its way.
    pub(crate) physics_pending: bool,

    /// A jump request latched until a fixed step consumes it.
    pub(crate) jump_requested: bool,
}

/// Mutable player cell, pose, character and movement-latch state.
pub(crate) struct PlayerState {
    /// Cell and movement-latch state.
    pub(crate) cell_state: PlayerCellState,

    /// Cached FormID used by save and door checks.
    pub(crate) cell_id: FormId,

    /// Worldspace containing the cell.
    pub(crate) worldspace: Option<FormHandle>,

    /// Player capsule.
    pub(crate) character: Character,

    /// Player yaw and pitch in radians, shared with the camera.
    pub(crate) rotation: Rotation,
}

impl Deref for PlayerState {
    type Target = PlayerCellState;

    fn deref(&self) -> &Self::Target {
        &self.cell_state
    }
}

impl DerefMut for PlayerState {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.cell_state
    }
}

impl PlayerState {
    /// Builds player state for one loaded cell and capsule.
    pub(crate) fn new(
        cell: CellHandle,
        cell_id: FormId,
        worldspace: Option<FormHandle>,
        character: Character,
        rotation: Rotation,
    ) -> Self {
        Self {
            cell_state: PlayerCellState {
                cell,
                flying: false,
                physics_pending: false,
                jump_requested: false,
            },
            cell_id,
            worldspace,
            character,
            rotation,
        }
    }

    /// Returns the current cell and pose, including eye and centre offsets.
    pub(crate) fn pose(&self, physics: &PhysicsWorld) -> Option<Pose> {
        let position = physics.character_position(&self.character)?;

        Some(Pose {
            cell: self.cell_id,
            transform: openfnv_data::Transform::new(position, self.rotation),
            height: crate::session::input::PoseOffsets {
                eye_height: self.character.eye_height(),
                center_height: self.character.center_height(),
            },
        })
    }

    /// Teleports the player capsule to a world-space feet position.
    pub(crate) fn teleport_player_to(&mut self, physics: &mut PhysicsWorld, feet: Position) {
        let position = Position::new(feet.x, feet.y, feet.z + self.character.center_height());

        physics.teleport_character(&mut self.character, position);
    }

    /// Applies a mouse-look delta to the player rotation.
    pub(crate) fn apply_look(&mut self, look: Rotation) {
        self.rotation.yaw = wrap_angle(self.rotation.yaw + look.yaw);
        self.rotation.pitch = (self.rotation.pitch + look.pitch).clamp(-LOOK_LIMIT, LOOK_LIMIT);
    }

    /// Maps input axes to a world-space horizontal direction from the player yaw.
    pub(crate) fn direction(&self, input: Input) -> PlanarDirection {
        let (sine, cosine) = self.rotation.yaw.sin_cos();

        PlanarDirection::new(
            -sine * input.forward + cosine * input.right,
            cosine * input.forward + sine * input.right,
        )
    }

    /// Sets temporary free-flight mode.
    pub(crate) fn set_flying(&mut self, flying: bool) {
        self.flying = flying;
    }

    /// Returns whether free-flight mode is active.
    pub(crate) const fn is_flying(&self) -> bool {
        self.cell_state.flying
    }

    /// Holds player physics until the host swaps in prepared collision.
    pub(crate) fn hold_for_collision(&mut self) {
        self.physics_pending = true;
    }

    /// Latches one jump request until a fixed step consumes it.
    pub(crate) fn latch_jump(&mut self, requested: bool) {
        self.jump_requested |= requested;
    }

    /// Returns the latched jump request for the first step of a frame.
    pub(crate) const fn jump_for_step(&self, index: u32) -> bool {
        self.cell_state.jump_requested && index == 0
    }

    /// Clears the pending jump request after fixed steps are emitted.
    pub(crate) fn clear_jump(&mut self) {
        self.jump_requested = false;
    }

    /// Replaces the current cell identity and worldspace.
    pub(crate) fn set_cell(
        &mut self,
        cell: CellHandle,
        cell_id: FormId,
        worldspace: Option<FormHandle>,
    ) {
        self.cell = cell;
        self.cell_id = cell_id;
        self.worldspace = worldspace;
    }

    /// Returns the current cell handle.
    pub(crate) const fn cell(&self) -> CellHandle {
        self.cell_state.cell
    }
}

/// Wraps an angle to `[-pi, pi)`.
fn wrap_angle(angle: f32) -> f32 {
    const TAU: f32 = std::f32::consts::TAU;
    const PI: f32 = std::f32::consts::PI;

    let angle = angle.rem_euclid(TAU);

    if angle >= PI { angle - TAU } else { angle }
}
