//! Lightweight script view values shared by host traits and session adapters.

use openfnv_data::Transform;

use super::FormId;

/// One script-driven activator reference that should render now.
#[derive(Debug, Clone, PartialEq)]
pub struct ActiveActivator {
    /// Placed reference form that owns this activator.
    pub form: FormId,

    /// Model path relative to `Data\Meshes`.
    pub model: String,

    /// Placed world position and rotation.
    pub transform: Transform,

    /// Uniform reference scale.
    pub scale: f32,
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
