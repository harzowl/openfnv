//! Rays and sphere sweeps for aim and visibility checks.

use openfnv_core::{Direction, FormId, GameUnits, Position};
use rapier3d::parry::query::ShapeCastOptions;
use rapier3d::prelude::*;

use crate::character::Character;
use crate::world::{PhysicsWorld, from_rapier_point, to_rapier_direction, to_rapier_position};

/// Upper bound on colliders returned by one sphere sweep.
const MAX_SWEEP_HITS: usize = 128;

/// Smallest radius given to a cast sphere; Rapier rejects a zero-radius ball.
const MIN_CAST_RADIUS: f32 = 1.0e-4;

/// One collider met by a ray.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RayHit {
    /// Placed reference that owns the hit collider, or `None` for world geometry.
    pub owner: Option<FormId>,

    /// Distance from the ray origin to the hit in game units.
    pub distance: f32,
}

/// One collider touched by a swept sphere.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SweepHit {
    /// Placed reference that owns the hit collider, or `None` for world geometry.
    pub owner: Option<FormId>,

    /// Contact point on the hit collider, in game coordinates.
    pub point: Position,

    /// Distance the swept sphere's centre travelled before contact.
    pub distance: f32,
}

impl PhysicsWorld {
    /// Returns whether a character capsule at `center` overlaps world geometry.
    #[must_use]
    pub fn capsule_overlaps(&self, character: &Character, center: Position) -> bool {
        let pose = Pose::from_translation(to_rapier_position(center));
        let pipeline = self.character_query_pipeline(character);

        pipeline
            .intersect_shape(pose, &character.shape)
            .next()
            .is_some()
    }

    /// Returns whether a character capsule can sweep straight between two centres.
    #[must_use]
    pub fn capsule_path_clear(&self, character: &Character, from: Position, to: Position) -> bool {
        let delta = from.offset_to(to);
        let distance = (delta.x * delta.x + delta.y * delta.y + delta.z * delta.z).sqrt();

        if distance <= 1.0e-3 {
            return true;
        }

        let direction = Direction::new(delta.x / distance, delta.y / distance, delta.z / distance);
        let Some(direction) = to_rapier_direction(direction) else {
            return true;
        };
        let start = Pose::from_translation(to_rapier_position(from));
        let options = ShapeCastOptions {
            max_time_of_impact: distance,
            target_distance: 0.0,
            stop_at_penetration: true,
            compute_impact_geometry_on_penetration: true,
        };

        match self.cast_shape_ignoring(character, &[], &start, direction, &character.shape, options)
        {
            None => true,
            Some((_, hit)) => hit.time_of_impact >= distance - 1.0e-3,
        }
    }

    /// Casts a ray through collision and returns the first hit.
    ///
    /// The queried character's own capsule and sensors are ignored.
    #[must_use]
    pub fn ray_hit(
        &self,
        origin: Position,
        direction: Direction,
        max_distance: GameUnits,
        character: &Character,
    ) -> Option<RayHit> {
        let direction = to_rapier_direction(direction)?;
        let max_distance = max_distance.value();

        if max_distance <= 0.0 {
            return None;
        }

        let ray = Ray::new(to_rapier_position(origin), direction);
        let pipeline = self.character_query_pipeline(character);
        let (handle, distance) = pipeline.cast_ray(&ray, max_distance, true)?;

        Some(RayHit {
            owner: self.collider_owner(handle),
            distance,
        })
    }

    /// Sweeps a sphere along a direction and returns every collider it touches.
    ///
    /// Hits are ordered nearest first. The swept sphere starts at `origin` and
    /// travels at most `max_distance`; the queried character's own capsule and
    /// sensors are ignored.
    #[must_use]
    pub fn sphere_sweep(
        &self,
        origin: Position,
        direction: Direction,
        radius: GameUnits,
        max_distance: GameUnits,
        character: &Character,
    ) -> Vec<SweepHit> {
        let Some(direction) = to_rapier_direction(direction) else {
            return Vec::new();
        };
        let radius = radius.value();
        let max_distance = max_distance.value();

        if max_distance <= 0.0 {
            return Vec::new();
        }

        let start = Pose::from_translation(to_rapier_position(origin));
        let shape = Ball::new(radius.max(MIN_CAST_RADIUS));
        let mut excluded = Vec::new();
        let mut hits = Vec::new();

        while hits.len() < MAX_SWEEP_HITS {
            let options = ShapeCastOptions {
                max_time_of_impact: max_distance,
                target_distance: 0.0,
                stop_at_penetration: true,
                compute_impact_geometry_on_penetration: true,
            };
            let Some((handle, hit)) =
                self.cast_shape_ignoring(character, &excluded, &start, direction, &shape, options)
            else {
                break;
            };

            excluded.push(handle);

            let point = from_rapier_point(hit.witness1);
            hits.push(SweepHit {
                owner: self.collider_owner(handle),
                point: Position::new(point[0], point[1], point[2]),
                distance: hit.time_of_impact,
            });
        }

        hits.sort_by(|left, right| left.distance.total_cmp(&right.distance));

        hits
    }
}
