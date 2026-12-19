//! Keyframe and B-spline interpolators used by KF controller sequences.

use openfnv_core::{
    Offset, Quaternion, RotationMatrix, RotationRow, TransformMatrix, TransformRow,
};

/// One sampled local transform in NIF `w, x, y, z` quaternion order.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct KfTransform {
    /// Translation in model units.
    pub translation: Offset,

    /// Rotation quaternion stored in NIF component order.
    pub rotation: Quaternion,

    /// Uniform scale.
    pub scale: f32,

    /// Whether the translation channel is backed by valid data.
    pub translation_valid: bool,

    /// Whether the rotation channel is backed by valid data.
    pub rotation_valid: bool,

    /// Whether the scale channel is backed by valid data.
    pub scale_valid: bool,
}

impl Default for KfTransform {
    fn default() -> Self {
        Self::IDENTITY
    }
}

impl KfTransform {
    /// Identity transform.
    pub const IDENTITY: Self = Self {
        translation: Offset {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
        rotation: Quaternion {
            x: 0.0,
            y: 0.0,
            z: 0.0,
            w: 1.0,
        },
        scale: 1.0,
        translation_valid: true,
        rotation_valid: true,
        scale_valid: true,
    };

    /// Returns whether a raw channel value is finite and not a sentinel.
    #[must_use]
    pub fn sane(value: f32) -> bool {
        value.is_finite() && value.abs() < 1.0e30
    }

    /// Returns whether all components of a vector are sane.
    #[must_use]
    pub fn sane_vec<const N: usize>(values: [f32; N]) -> bool {
        values.into_iter().all(Self::sane)
    }

    /// Builds a column-vector transform matrix from this local pose.
    ///
    /// Unused channels carry their NIF sentinel values; those fall back to the
    /// identity component instead of producing an unusable matrix.
    #[must_use]
    pub fn to_matrix(self) -> TransformMatrix {
        self.compose_over(TransformMatrix::IDENTITY)
    }

    /// Builds a local transform, keeping `base` channels where this pose has
    /// no valid animated value.
    ///
    /// KF tracks often animate only rotation while leaving translation and
    /// scale as NIF sentinels, so those components must keep the skeleton's
    /// bind-pose local transform.
    #[must_use]
    pub fn compose_over(self, base: TransformMatrix) -> TransformMatrix {
        let (base_scale, base_translation) = base_components(base);
        let translation =
            if self.translation_valid && Self::sane_vec(translation_array(self.translation)) {
                translation_array(self.translation)
            } else {
                base_translation
            };
        let scale = if self.scale_valid && Self::sane(self.scale) {
            self.scale
        } else {
            base_scale
        };
        let rotation = if self.rotation_valid && Self::sane_vec(quat_array(self.rotation)) {
            rotation_from_quat(self.rotation)
        } else {
            rotation_from_base(base, base_scale)
        };
        let row = |values: RotationRow, shift: f32| {
            TransformRow::new(values.x * scale, values.y * scale, values.z * scale, shift)
        };

        TransformMatrix::new(
            row(rotation.first_row, translation[0]),
            row(rotation.second_row, translation[1]),
            row(rotation.third_row, translation[2]),
            TransformRow::new(0.0, 0.0, 0.0, 1.0),
        )
    }
}

/// Stores an offset vector as a fixed array for math helpers.
pub(crate) fn translation_array(value: Offset) -> [f32; 3] {
    [value.x, value.y, value.z]
}

/// Reads a quaternion as `w, x, y, z` values.
pub(crate) fn quat_array(value: Quaternion) -> [f32; 4] {
    [value.w, value.x, value.y, value.z]
}

/// Builds a quaternion from `w, x, y, z` values.
pub(crate) fn quat_from_array(value: [f32; 4]) -> Quaternion {
    Quaternion {
        x: value[1],
        y: value[2],
        z: value[3],
        w: value[0],
    }
}

/// Extracts the uniform scale and translation of a base matrix.
fn base_components(base: TransformMatrix) -> (f32, [f32; 3]) {
    let row = base.first_row;
    let length = (row.x * row.x + row.y * row.y + row.z * row.z).sqrt();
    let scale = if KfTransform::sane(length) && length > 1.0e-8 {
        length
    } else {
        1.0
    };

    (
        scale,
        [base.first_row.w, base.second_row.w, base.third_row.w],
    )
}

/// Converts a quaternion to a normalized column-vector rotation matrix.
fn rotation_from_quat(rotation: Quaternion) -> RotationMatrix {
    let [w, x, y, z] = normalize_quat(quat_array(rotation));

    RotationMatrix::new(
        RotationRow::new(
            1.0 - 2.0 * (y * y + z * z),
            2.0 * (x * y - w * z),
            2.0 * (x * z + w * y),
        ),
        RotationRow::new(
            2.0 * (x * y + w * z),
            1.0 - 2.0 * (x * x + z * z),
            2.0 * (y * z - w * x),
        ),
        RotationRow::new(
            2.0 * (x * z - w * y),
            2.0 * (y * z + w * x),
            1.0 - 2.0 * (x * x + y * y),
        ),
    )
}

/// Extracts the normalized rotation rows of a base matrix.
fn rotation_from_base(base: TransformMatrix, scale: f32) -> RotationMatrix {
    let inverse = 1.0 / scale;

    RotationMatrix::new(
        RotationRow::new(
            base.first_row.x * inverse,
            base.first_row.y * inverse,
            base.first_row.z * inverse,
        ),
        RotationRow::new(
            base.second_row.x * inverse,
            base.second_row.y * inverse,
            base.second_row.z * inverse,
        ),
        RotationRow::new(
            base.third_row.x * inverse,
            base.third_row.y * inverse,
            base.third_row.z * inverse,
        ),
    )
}

/// Normalizes one quaternion stored `w, x, y, z`, falling back to identity.
pub(crate) fn normalize_quat(q: [f32; 4]) -> [f32; 4] {
    let length = (q[0] * q[0] + q[1] * q[1] + q[2] * q[2] + q[3] * q[3]).sqrt();

    if !length.is_finite() || length <= 1.0e-8 {
        return [1.0, 0.0, 0.0, 0.0];
    }

    [q[0] / length, q[1] / length, q[2] / length, q[3] / length]
}

/// Transform key data with either key groups or a B-spline curve.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct TransformInterpolator {
    /// Pose transform used when no animated channel applies.
    pub(crate) default: KfTransform,

    /// Optional keyframe groups from `NiTransformData`.
    pub(crate) keys: Option<TransformKeys>,

    /// Optional B-spline channels from a comp transform interpolator.
    pub(crate) spline: Option<SplineTransform>,
}

/// Keyframe groups for rotation, translation and scale.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct TransformKeys {
    /// Rotation keys in ascending time order.
    pub(crate) rotations: Vec<QuatKey>,

    /// Translation keys in ascending time order.
    pub(crate) translations: Vec<Vec3Key>,

    /// Scale keys in ascending time order.
    pub(crate) scales: Vec<FloatKey>,
}

/// One quaternion rotation key.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct QuatKey {
    /// Absolute sequence time of this key in seconds.
    pub(crate) time: f32,

    /// Rotation quaternion sampled at this key.
    pub(crate) rotation: Quaternion,
}

/// One translation key.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Vec3Key {
    /// Absolute sequence time of this key in seconds.
    pub(crate) time: f32,

    /// Translation offset sampled at this key.
    pub(crate) translation: Offset,
}

/// One scalar scale key.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct FloatKey {
    /// Absolute sequence time of this key in seconds.
    pub(crate) time: f32,

    /// Scale factor sampled at this key.
    pub(crate) value: f32,
}

/// Compact cubic B-spline channels for one transform interpolator.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct SplineTransform {
    /// Interpolator time span start in seconds.
    pub(crate) start: f32,

    /// Interpolator time span stop in seconds.
    pub(crate) stop: f32,

    /// Number of control points from the basis block.
    pub(crate) control_points: usize,

    /// Spline control point bank.
    pub(crate) data: SplineData,

    /// Translation channel parameters.
    pub(crate) translation: SplineChannel,

    /// Rotation channel parameters.
    pub(crate) rotation: SplineChannel,

    /// Scale channel parameters.
    pub(crate) scale: SplineChannel,

    /// Fallback transform channels.
    pub(crate) default: KfTransform,
}

/// Compact or float control point storage.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct SplineData {
    /// Float control points from the spline block.
    pub(crate) floats: Vec<f32>,

    /// Quantized control points from the spline block.
    pub(crate) compact: Vec<i16>,
}

/// One B-spline channel handle and dequantization range.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct SplineChannel {
    /// Handle into the control point bank, or `u32::MAX` when static.
    pub(crate) handle: u32,

    /// Dequantization offset.
    pub(crate) offset: f32,

    /// Dequantization half range.
    pub(crate) half_range: f32,
}
