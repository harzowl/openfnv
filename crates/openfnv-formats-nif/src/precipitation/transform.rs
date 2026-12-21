//! Affine transforms stored with precipitation model nodes.

use crate::object::{Object, TransformScale};
use crate::prelude::*;

/// A uniform-scale rigid transform in a NIF model's coordinate space.
///
/// `apply_point` scales first, then rotates and translates, matching Gamebryo
/// node placement. Rotations stay in the file's row order for column vectors.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PrecipitationTransform {
    /// Rotation rows multiplying a column vector.
    pub rotation: RotationMatrix,

    /// Translation added after rotation.
    pub translation: Offset,

    /// Uniform scale applied before rotation.
    pub scale: TransformScale,
}

impl Default for PrecipitationTransform {
    fn default() -> Self {
        Self::IDENTITY
    }
}

impl PrecipitationTransform {
    /// Identity transform used for unplaced objects and missing emitters.
    pub const IDENTITY: Self = Self {
        rotation: RotationMatrix::IDENTITY,
        translation: Offset::ZERO,
        scale: TransformScale::IDENTITY,
    };

    /// Builds a local transform from a scene object's stored fields.
    pub(crate) fn from_object(object: &Object) -> Self {
        Self {
            rotation: object.rotation,
            translation: object.translation,
            scale: object.scale,
        }
    }

    /// Builds a transform with only a uniform scale; used by world-space systems.
    pub(crate) fn scaled(scale: f32) -> Self {
        Self {
            rotation: RotationMatrix::IDENTITY,
            translation: Offset::ZERO,
            scale: TransformScale::new(scale),
        }
    }

    /// Composes two transforms so `child` is applied before `self`.
    #[must_use]
    pub fn then_child(&self, child: &Self) -> Self {
        Self {
            rotation: self.rotation.multiply(&child.rotation),
            translation: self.apply_offset(child.translation),
            scale: TransformScale::new(self.scale.value() * child.scale.value()),
        }
    }

    /// Returns the transform that maps a point back to the parent space.
    ///
    /// A zero scale has no inverse and becomes the identity, matching the
    /// engine's inverse helper.
    #[must_use]
    pub fn inverse(&self) -> Self {
        if self.scale.value() == 0.0 {
            return Self::IDENTITY;
        }

        let rotation = self.rotation.transpose();
        let rotated = rotation.apply_offset(self.translation);
        let scale = self.scale.value().recip();

        Self {
            rotation,
            translation: Offset::new(-rotated.x * scale, -rotated.y * scale, -rotated.z * scale),
            scale: TransformScale::new(scale),
        }
    }

    /// Applies scale, rotation and translation to a point.
    #[must_use]
    pub fn apply_point(&self, point: Position) -> Position {
        let scaled = point.scaled(self.scale.value());
        let rotated = self.rotation.apply_position(scaled);

        rotated.offset_by(self.translation)
    }

    /// Applies scale, rotation and translation to a displacement.
    #[must_use]
    pub fn apply_offset(&self, offset: Offset) -> Offset {
        let scaled = offset.scaled(self.scale.value());
        let rotated = self.rotation.apply_offset(scaled);

        rotated.plus(self.translation)
    }

    /// Rotates a direction without scaling or translating it.
    ///
    /// Used for model-space axes and ray directions, which carry no position.
    #[must_use]
    pub fn apply_direction(&self, direction: Direction) -> Direction {
        self.rotation.apply_direction(direction)
    }

    /// Rotates a velocity vector without scaling or translating it.
    ///
    /// Used when moving emitter velocity into system space.
    #[must_use]
    pub fn apply_velocity(&self, velocity: Velocity) -> Velocity {
        let direction = self
            .rotation
            .apply_direction(Direction::new(velocity.x, velocity.y, velocity.z));

        Velocity::new(direction.x, direction.y, direction.z)
    }
}

#[cfg(test)]
mod tests;
