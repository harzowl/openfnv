//! Quaternion, matrix, and scale conversion for collision transforms.

use super::super::error::Result;
use super::super::math::{Matrix3, Transform, Vector3};
use super::super::reader::Cursor;

/// Difference allowed between the axis scales of a uniform transform.
const SCALE_TOLERANCE: f32 = 0.000_1;

/// Difference allowed between rotation column dot products.
const ORTHOGONAL_TOLERANCE: f32 = 0.000_1;

/// Bytes in a vector3.
const VECTOR3_BYTES: usize = 12;

/// Bytes in a Havok vector4.
const VECTOR4_BYTES: usize = 16;

/// Bytes after a vector's XYZ components in a Havok vector4.
const VECTOR4_TAIL_BYTES: usize = VECTOR4_BYTES - VECTOR3_BYTES;

/// Reads the XYZ part of a vector4.
pub(crate) fn read_vector4(cursor: &mut Cursor<'_>) -> Result<Vector3> {
    let vector = cursor.read_vector3()?;
    cursor.skip(VECTOR4_TAIL_BYTES)?;

    Ok(vector)
}

/// Reads a Havok quaternion and converts it to a rotation matrix.
///
/// Havok stores the scalar last (`x`, `y`, `z`, `w`), unlike the older
/// Gamebryo quaternion struct.
pub(crate) fn read_rotation(cursor: &mut Cursor<'_>) -> Result<Matrix3> {
    let x = cursor.read_f32()?;
    let y = cursor.read_f32()?;
    let z = cursor.read_f32()?;
    let w = cursor.read_f32()?;

    Ok(rotation_from_quaternion(x, y, z, w))
}

/// Builds a rotation matrix from a unit quaternion.
fn rotation_from_quaternion(x: f32, y: f32, z: f32, w: f32) -> Matrix3 {
    let xx = x * x;
    let yy = y * y;
    let zz = z * z;
    let xy = x * y;
    let xz = x * z;
    let yz = y * z;
    let wx = w * x;
    let wy = w * y;
    let wz = w * z;

    Matrix3 {
        first: Vector3::new(1.0 - 2.0 * (yy + zz), 2.0 * (xy + wz), 2.0 * (xz - wy)),
        second: Vector3::new(2.0 * (xy - wz), 1.0 - 2.0 * (xx + zz), 2.0 * (yz + wx)),
        third: Vector3::new(2.0 * (xz + wy), 2.0 * (yz - wx), 1.0 - 2.0 * (xx + yy)),
    }
}

/// Reads a 4x4 collision matrix and reduces it to a uniform transform.
///
/// The matrix is stored column-major. Only the affine part is meaningful; the
/// fourth row is ignored. A non-uniform or negative scale cannot be represented
/// by [`Transform`], so it is rejected instead of producing a distorted collider.
pub(crate) fn read_matrix44(cursor: &mut Cursor<'_>) -> Result<Option<Transform>> {
    let mut values = [0.0f32; 16];

    for value in &mut values {
        *value = cursor.read_f32()?;
    }

    let first = Vector3::new(values[0], values[1], values[2]);
    let second = Vector3::new(values[4], values[5], values[6]);
    let third = Vector3::new(values[8], values[9], values[10]);
    let translation = Vector3::new(values[12], values[13], values[14]);

    let Some(scale) = uniform_scale(first.length(), second.length(), third.length()) else {
        return Ok(None);
    };

    let first = first.multiply_scalar(1.0 / scale);
    let second = second.multiply_scalar(1.0 / scale);
    let third = third.multiply_scalar(1.0 / scale);

    if !is_orthogonal(first, second, third) {
        return Ok(None);
    }

    Ok(Some(Transform {
        translation,
        rotation: Matrix3 {
            first,
            second,
            third,
        },
        scale,
    }))
}

/// Reads a packed scale vector and accepts only a positive uniform scale.
pub(crate) fn read_uniform_scale(cursor: &mut Cursor<'_>) -> Result<Option<f32>> {
    let x = cursor.read_f32()?;
    let y = cursor.read_f32()?;
    let z = cursor.read_f32()?;
    let _unused = cursor.read_f32()?;

    Ok(uniform_scale(x, y, z))
}

/// Returns the common positive scale, or `None` when the axes differ.
fn uniform_scale(x: f32, y: f32, z: f32) -> Option<f32> {
    if x <= 0.0 || y <= 0.0 || z <= 0.0 {
        return None;
    }

    if (x - y).abs() > SCALE_TOLERANCE || (x - z).abs() > SCALE_TOLERANCE {
        return None;
    }

    Some(x)
}

/// Returns whether three normalized columns form a right-handed rotation.
fn is_orthogonal(first: Vector3, second: Vector3, third: Vector3) -> bool {
    first.dot(second).abs() <= ORTHOGONAL_TOLERANCE
        && first.dot(third).abs() <= ORTHOGONAL_TOLERANCE
        && second.dot(third).abs() <= ORTHOGONAL_TOLERANCE
        && first.cross(second).dot(third) > 0.0
}
