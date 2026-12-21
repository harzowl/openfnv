//! Lightweight script view values shared by host traits and session adapters.

use std::ops::{Deref, DerefMut};

use openfnv_data::Transform;

use super::FormId;

/// Model path and uniform scale of one active script activator.
#[derive(Debug, Clone, PartialEq)]
pub struct ActivatorVisual {
    /// Model path relative to `Data\Meshes`.
    pub model: String,

    /// Uniform reference scale.
    pub scale: f32,
}

/// One script-driven activator reference that should render now.
#[derive(Debug, Clone, PartialEq)]
pub struct ActiveActivator {
    /// Placed reference form that owns this activator.
    pub form: FormId,

    /// Placed world position and rotation.
    pub transform: Transform,

    /// Model path and scale.
    pub visual: ActivatorVisual,
}

impl Deref for ActiveActivator {
    type Target = ActivatorVisual;

    fn deref(&self) -> &Self::Target {
        &self.visual
    }
}

impl DerefMut for ActiveActivator {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.visual
    }
}

/// Reference rotation angles in degrees with named axes.
///
/// This is the script-axis display and assignment boundary; the host adapter
/// converts between these components and the runtime `Rotation` owner.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct ScriptAngles {
    /// Rotation around X in degrees.
    pub x: f64,

    /// Rotation around Y in degrees.
    pub y: f64,

    /// Rotation around Z in degrees.
    pub z: f64,
}
