//! Host frame input and world pose snapshots.

use std::ops::{Deref, DerefMut};

use openfnv_core::FormId;
use openfnv_data::{Rotation, Transform};

/// Movement, interaction and temporary control axes for one host frame.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct InputControls {
    /// Forward axis, positive is forward.
    pub forward: f32,

    /// Right axis, positive is right.
    pub right: f32,

    /// Set by input and consumed by the next fixed step.
    pub jump: bool,

    /// Use request.
    pub activate: bool,

    /// Vertical fly axis, positive up.
    // TODO(#239): remove with the retail console.
    pub vertical: f32,

    /// Temporary sprint request.
    // TODO(#239): remove with the retail console.
    pub sprint: bool,
}

/// Input for one host frame.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Input {
    /// Look delta in radians for this frame.
    pub look: Rotation,

    /// Movement and interaction controls for this frame.
    pub controls: InputControls,
}

impl Deref for Input {
    type Target = InputControls;

    fn deref(&self) -> &Self::Target {
        &self.controls
    }
}

impl DerefMut for Input {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.controls
    }
}

/// Eye and capsule-centre heights above the feet for one pose.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct PoseOffsets {
    /// Eye offset above the capsule centre.
    pub eye_height: f32,

    /// Capsule centre above the actor's feet.
    pub center_height: f32,
}

/// A cell and player pose.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pose {
    /// Cell holding the capsule; used for streaming and saves.
    pub cell: FormId,

    /// Capsule centre and rotation.
    pub transform: Transform,

    /// Eye and capsule-centre offsets for the pose.
    pub height: PoseOffsets,
}

impl Deref for Pose {
    type Target = PoseOffsets;

    fn deref(&self) -> &Self::Target {
        &self.height
    }
}

impl DerefMut for Pose {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.height
    }
}
