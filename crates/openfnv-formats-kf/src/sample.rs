//! Sampling of parsed KF transform interpolators.

use std::collections::BTreeMap;

use openfnv_core::{Offset, Quaternion, Seconds};

use crate::interpolator::{
    FloatKey, KfTransform, QuatKey, SplineChannel, SplineData, SplineTransform,
    TransformInterpolator, TransformKeys, Vec3Key, quat_array, quat_from_array, translation_array,
};

/// One sampled KF pose at a sequence position.
#[derive(Debug, Clone, PartialEq)]
pub struct KfPose {
    /// Sequence position in seconds that produced this pose.
    pub at: Seconds,

    /// Sampled local transforms keyed by controlled node name.
    pub nodes: BTreeMap<String, KfTransform>,
}

impl KfPose {
    /// Returns one controlled node's sampled local transform.
    #[must_use]
    pub fn node(&self, name: &str) -> Option<KfTransform> {
        self.nodes.get(name).copied()
    }
}

/// Samples one transform interpolator at an absolute position in seconds.
pub(crate) fn sample_transform(interpolator: &TransformInterpolator, at: f32) -> KfTransform {
    if let Some(spline) = &interpolator.spline {
        return sample_spline(spline, at);
    }

    if let Some(keys) = &interpolator.keys {
        return sample_keys(keys, at, interpolator.default);
    }

    interpolator.default
}

/// Samples a compact B-spline transform interpolator.
fn sample_spline(spline: &SplineTransform, at: f32) -> KfTransform {
    let n = spline.control_points;

    if n < 4 {
        return spline.default;
    }

    let span = spline.stop - spline.start;
    let u_max = (n - 3) as f32;
    let u = if span.is_finite() && span > f32::EPSILON {
        (((at - spline.start) / span) * u_max).clamp(0.0, u_max)
    } else {
        0.0
    };
    let translation = sample_channel(&spline.data, spline.translation, n, 3, u)
        .map(|value| [value[0], value[1], value[2]])
        .filter(|value| KfTransform::sane_vec(*value));
    let rotation = sample_channel(&spline.data, spline.rotation, n, 4, u)
        .map(|value| crate::interpolator::normalize_quat([value[0], value[1], value[2], value[3]]))
        .filter(|value| KfTransform::sane_vec(*value));
    let scale = sample_channel(&spline.data, spline.scale, n, 1, u)
        .map(|value| value[0])
        .filter(|value| KfTransform::sane(*value));
    let fallback = spline.default;
    let translation = translation.unwrap_or(translation_array(fallback.translation));
    let rotation = rotation.unwrap_or(quat_array(fallback.rotation));
    let scale = scale.unwrap_or(fallback.scale);

    KfTransform {
        translation: Offset {
            x: translation[0],
            y: translation[1],
            z: translation[2],
        },
        rotation: quat_from_array(rotation),
        scale,
        translation_valid: translation_valid(translation, &fallback),
        rotation_valid: rotation_valid(rotation, &fallback),
        scale_valid: scale.is_finite() || fallback.scale_valid,
    }
}

/// Returns whether sampled translation data overrides the default channel.
fn translation_valid(value: [f32; 3], fallback: &KfTransform) -> bool {
    fallback.translation_valid || KfTransform::sane_vec(value)
}

/// Returns whether sampled rotation data overrides the default channel.
fn rotation_valid(value: [f32; 4], fallback: &KfTransform) -> bool {
    fallback.rotation_valid || KfTransform::sane_vec(value)
}

/// Dequantizes and evaluates one compact B-spline channel at parameter `u`.
fn sample_channel(
    data: &SplineData,
    channel: SplineChannel,
    n: usize,
    stride: usize,
    u: f32,
) -> Option<[f32; 4]> {
    if channel.handle == u32::MAX || !channel.offset.is_finite() || !channel.half_range.is_finite()
    {
        return None;
    }

    let start = channel.handle as usize;
    let end = start.checked_add(n.checked_mul(stride)?)?;

    if n > 512 || end > data.compact.len() {
        return None;
    }

    let mut points = vec![[0.0f32; 4]; n];

    for (index, point) in points.iter_mut().enumerate() {
        let base = start + index * stride;

        for (axis, slot) in point.iter_mut().enumerate().take(stride) {
            let raw = *data.compact.get(base + axis)?;

            *slot = channel.offset + (f32::from(raw) / 32767.0) * channel.half_range;
        }
    }

    deboor_cubic(&points, stride, u)
}

/// Evaluates an open uniform cubic B-spline with De Boor's algorithm.
fn deboor_cubic(points: &[[f32; 4]], stride: usize, u: f32) -> Option<[f32; 4]> {
    let n = points.len();

    if n < 4 || stride > 4 {
        return None;
    }

    let u_max = (n - 3) as f32;
    let u = u.clamp(0.0, u_max);
    let k = ((u.floor() as usize) + 3).clamp(3, n - 1);
    let mut control = [[0.0f32; 4]; 4];

    for (offset, row) in control.iter_mut().enumerate() {
        let point = points.get((k + offset - 3).min(n - 1))?;

        row[..stride].copy_from_slice(&point[..stride]);
    }

    for level in 1..=3 {
        de_boor_level(&mut control, level, k, n, u, stride);
    }

    control[3][..stride].try_into().ok()
}

/// Applies one De Boor recursion level to the control rows.
fn de_boor_level(
    control: &mut [[f32; 4]; 4],
    level: usize,
    k: usize,
    n: usize,
    u: f32,
    stride: usize,
) {
    for row_index in (level..=3).rev() {
        let left = knot(k + row_index - 3, n);
        let right = knot(k + row_index + 1 - level, n);
        let span = right - left;
        let alpha = if span > f32::EPSILON {
            (u - left) / span
        } else {
            0.0
        };
        let lower = control[row_index - 1];

        for (axis, current) in control[row_index].iter_mut().enumerate().take(stride) {
            *current = lower[axis] * (1.0 - alpha) + *current * alpha;
        }
    }
}

/// Returns the open uniform knot value at one knot index.
fn knot(index: usize, n: usize) -> f32 {
    if index <= 3 {
        0.0
    } else {
        ((index - 3).min(n - 3)) as f32
    }
}

/// Samples keyframe groups with linear interpolation between adjacent keys.
fn sample_keys(keys: &TransformKeys, at: f32, default: KfTransform) -> KfTransform {
    let translation = sample_translation(&keys.translations, at);
    let rotation = sample_rotation(&keys.rotations, at);
    let scale = sample_scale(&keys.scales, at);

    KfTransform {
        translation: translation.unwrap_or(default.translation),
        rotation: rotation.unwrap_or(default.rotation),
        scale: scale.unwrap_or(default.scale),
        translation_valid: translation.is_some() || default.translation_valid,
        rotation_valid: rotation.is_some() || default.rotation_valid,
        scale_valid: scale.is_some() || default.scale_valid,
    }
}

/// Trait exposing the absolute time of one stored key.
trait TimedKey {
    /// Returns the key's time in seconds.
    fn key_time(self) -> f32;
}

impl TimedKey for QuatKey {
    fn key_time(self) -> f32 {
        self.time
    }
}

impl TimedKey for Vec3Key {
    fn key_time(self) -> f32 {
        self.time
    }
}

impl TimedKey for FloatKey {
    fn key_time(self) -> f32 {
        self.time
    }
}

/// Finds the keys bracketing `at` and the blend factor between them.
fn key_window<T: TimedKey + Copy>(keys: &[T], at: f32) -> Option<(T, T, f32)> {
    let first = *keys.first()?;
    let last = *keys.last()?;

    if at <= first.key_time() {
        return Some((first, first, 0.0));
    }

    if at >= last.key_time() {
        return Some((last, last, 0.0));
    }

    for pair in keys.windows(2) {
        let left = *pair.first()?;
        let right = *pair.get(1)?;
        let start = left.key_time();
        let end = right.key_time();

        if at >= start && at <= end && end > start {
            return Some((left, right, (at - start) / (end - start)));
        }
    }

    None
}

/// Samples translation keys with linear component interpolation.
fn sample_translation(keys: &[Vec3Key], at: f32) -> Option<Offset> {
    let (left, right, alpha) = key_window(keys, at)?;
    let offset = |a: f32, b: f32| a + (b - a) * alpha;

    Some(Offset {
        x: offset(left.translation.x, right.translation.x),
        y: offset(left.translation.y, right.translation.y),
        z: offset(left.translation.z, right.translation.z),
    })
}

/// Samples quaternion keys using normalized linear interpolation.
fn sample_rotation(keys: &[QuatKey], at: f32) -> Option<Quaternion> {
    let (left, right, alpha) = key_window(keys, at)?;
    let first = crate::interpolator::normalize_quat(quat_array(left.rotation));
    let mut second = crate::interpolator::normalize_quat(quat_array(right.rotation));
    let dot =
        first[0] * second[0] + first[1] * second[1] + first[2] * second[2] + first[3] * second[3];

    if dot < 0.0 {
        second = [-second[0], -second[1], -second[2], -second[3]];
    }

    Some(quat_from_array(crate::interpolator::normalize_quat([
        first[0] + (second[0] - first[0]) * alpha,
        first[1] + (second[1] - first[1]) * alpha,
        first[2] + (second[2] - first[2]) * alpha,
        first[3] + (second[3] - first[3]) * alpha,
    ])))
}

/// Samples scalar scale keys with linear interpolation.
fn sample_scale(keys: &[FloatKey], at: f32) -> Option<f32> {
    let (left, right, alpha) = key_window(keys, at)?;

    Some(left.value + (right.value - left.value) * alpha)
}
