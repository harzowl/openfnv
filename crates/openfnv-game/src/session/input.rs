//! Host frame input and world pose snapshots.

use openfnv_core::FormId;
use openfnv_data::{Rotation, Transform};

/// Input for one host frame.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Input {
    /// Forward axis, positive is forward.
    pub forward: f32,

    /// Right axis, positive is right.
    pub right: f32,

    /// Set by input and consumed by the next fixed step.
    pub jump: bool,

    /// Look delta in radians for this frame.
    pub look: Rotation,

    /// Use request.
    pub activate: bool,

    /// Vertical fly axis, positive up.
    // TODO(#239): remove with the retail console.
    pub vertical: f32,

    /// Temporary sprint request.
    // TODO(#239): remove with the retail console.
    pub sprint: bool,
}

/// A cell and player pose.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pose {
    /// Cell holding the capsule; used for streaming and saves.
    pub cell: FormId,

    /// Capsule centre and rotation.
    pub transform: Transform,

    /// Eye offset above the capsule centre.
    pub eye_height: f32,

    /// Capsule centre above the actor's feet.
    pub center_height: f32,
}
