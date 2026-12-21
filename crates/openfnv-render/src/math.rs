//! Small vector helpers shared by scene extraction.

use bevy::math::Vec4;
use openfnv_core::Direction;

/// Builds a four-component shader uniform vector from named components.
///
/// Renderer uniforms store geometry roles, colours and packed flags in Vec4
/// lanes; this named constructor keeps their component order explicit.
pub(crate) const fn shader_vec4(x: f32, y: f32, z: f32, w: f32) -> Vec4 {
    Vec4::new(x, y, z, w)
}

/// Returns a three-component vector packed into a shader uniform with zero W.
pub(crate) fn vec4_xyz(x: f32, y: f32, z: f32) -> Vec4 {
    Vec4::from_array([x, y, z, 0.0])
}

/// Returns an RGB colour packed into a shader uniform with zero alpha.
pub(crate) fn vec4_rgb(red: f32, green: f32, blue: f32) -> Vec4 {
    Vec4::from_array([red, green, blue, 0.0])
}

/// Returns an RGBA colour packed into a shader uniform.
pub(crate) fn vec4_rgba(red: f32, green: f32, blue: f32, alpha: f32) -> Vec4 {
    Vec4::from_array([red, green, blue, alpha])
}

/// Returns a three-component point packed with homogeneous W one.
pub(crate) fn vec4_point(x: f32, y: f32, z: f32) -> Vec4 {
    Vec4::from_array([x, y, z, 1.0])
}

/// Returns two leading components with zero Z and W.
pub(crate) fn vec4_xy(x: f32, y: f32) -> Vec4 {
    Vec4::from_array([x, y, 0.0, 0.0])
}

/// Returns one leading component with zero Y, Z and W.
pub(crate) fn vec4_x(x: f32) -> Vec4 {
    Vec4::from_array([x, 0.0, 0.0, 0.0])
}

/// Returns the homogeneous positive Z-axis direction vector.
pub(crate) fn vec4_z_axis() -> Vec4 {
    Vec4::from_array([0.0, 0.0, 1.0, 0.0])
}

/// Returns a unit direction, falling back to up for a zero vector.
pub(crate) fn normalize(direction: Direction) -> Direction {
    direction.normalized()
}
