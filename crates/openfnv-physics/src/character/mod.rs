//! Character capsule state and tuning.

pub(crate) mod contact;
pub(crate) mod motion;
pub(crate) mod triangle;

use rapier3d::parry::query::ShapeCastOptions;
use rapier3d::prelude::*;

use crate::world::{PhysicsWorld, from_rapier_point, to_rapier_point};

/// Character tuning in game units.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CharacterConfig {
    /// Capsule radius.
    ///
    /// The player skeleton's `BSBound` is 23.09 by 17.66 by 66.10 units.
    /// A capsule must fit inside that box, so its radius is the smaller
    /// horizontal half extent.
    pub radius: f32,

    /// Half height of the capsule's cylinder section.
    ///
    /// `BSBound` centre 66.10 minus the 17.66 radius.
    pub half_height: f32,

    /// Eye offset above the capsule centre.
    ///
    /// The retail eye level is 120 units above the feet.
    pub eye_height: f32,

    /// Default ground speed.
    ///
    /// The retail player runs by default: `fMoveBaseSpeed` 77 times
    /// `fMoveRunMult` 4 at `SpeedMult` 100.
    pub move_speed: f32,

    /// Upward speed applied on a jump.
    ///
    /// `fJumpHeightMin` is 64 units; with -800 units/s² gravity the
    /// required upward speed is `sqrt(2 * 800 * 64)`.
    pub jump_speed: f32,

    /// Downward acceleration in game units per second squared; expected negative.
    pub gravity: f32,
}

impl CharacterConfig {
    /// Returns the capsule centre above the actor's feet.
    #[must_use]
    pub const fn center_height(&self) -> f32 {
        self.half_height + self.radius
    }
}

impl Default for CharacterConfig {
    fn default() -> Self {
        // TODO(#134): read the actor bounds and settings from the loaded data.
        Self {
            radius: 17.66,
            half_height: 48.44,
            eye_height: 53.90,
            move_speed: 308.0,
            jump_speed: 320.0,
            gravity: -800.0,
        }
    }
}

/// A kinematic character capsule.
///
/// Holds the Rapier body and movement tuning; move it through [`PhysicsWorld`]
/// so the body and the cached state stay in step.
pub struct Character {
    /// Rapier body owned by this controller.
    pub(crate) body: RigidBodyHandle,

    /// Capsule collider attached to `body`.
    pub(crate) collider: ColliderHandle,

    /// Capsule dimensions reused for movement and collider builds.
    pub(crate) shape: Capsule,

    /// Tuning values.
    pub(crate) config: CharacterConfig,

    /// Current upward velocity.
    pub(crate) vertical_velocity: f32,

    /// Whether the last move touched the ground.
    pub(crate) grounded: bool,
}

/// The result of one character move.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CharacterState {
    /// Capsule centre in game coordinates.
    pub position: [f32; 3],

    /// Whether the character touched the ground.
    pub grounded: bool,

    /// Current upward velocity.
    pub vertical_velocity: f32,
}

/// Builds the query filter that skips the character capsule and sensors.
pub(crate) fn character_query_filter(character: &Character) -> QueryFilter<'static> {
    QueryFilter::default()
        .exclude_collider(character.collider)
        .exclude_rigid_body(character.body)
        .exclude_sensors()
}

impl Character {
    /// Returns the eye offset above the capsule centre.
    #[must_use]
    pub const fn eye_height(&self) -> f32 {
        self.config.eye_height
    }

    /// Returns the capsule centre above the actor's feet.
    #[must_use]
    pub const fn center_height(&self) -> f32 {
        self.config.center_height()
    }

    /// Returns the configured ground speed in game units per second.
    #[must_use]
    pub const fn move_speed(&self) -> f32 {
        self.config.move_speed
    }

    /// Changes the ground speed in game units per second.
    pub fn set_move_speed(&mut self, move_speed: f32) {
        self.config.move_speed = move_speed;
    }

    /// Copies vertical motion and support state from another character.
    ///
    /// A replacement physics world creates a fresh capsule; copying these
    /// fields keeps an in-progress jump or fall continuous across the swap.
    pub fn copy_vertical_motion_from(&mut self, other: &Self) {
        self.vertical_velocity = other.vertical_velocity;
        self.grounded = other.grounded;
    }
}

impl PhysicsWorld {
    /// Adds a kinematic capsule centred at a game-space position.
    #[must_use]
    pub fn add_character(&mut self, position: [f32; 3], config: CharacterConfig) -> Character {
        let body = self.bodies.insert(
            RigidBodyBuilder::kinematic_position_based()
                .translation(to_rapier_point(position))
                .build(),
        );
        let collider = self.colliders.insert_with_parent(
            ColliderBuilder::capsule_y(config.half_height, config.radius).build(),
            body,
            &mut self.bodies,
        );
        Character {
            body,
            collider,
            shape: Capsule::new_y(config.half_height, config.radius),
            config,
            vertical_velocity: 0.0,
            grounded: false,
        }
    }

    /// Builds a query pipeline that ignores the character capsule and sensors.
    pub(crate) fn character_query_pipeline<'a>(
        &'a self,
        character: &Character,
    ) -> QueryPipeline<'a> {
        self.broad_phase.as_query_pipeline(
            self.narrow_phase.query_dispatcher(),
            &self.bodies,
            &self.colliders,
            character_query_filter(character),
        )
    }

    /// Casts a shape while ignoring the character and listed colliders.
    pub(crate) fn cast_shape_ignoring(
        &self,
        character: &Character,
        ignored: &[ColliderHandle],
        start: &Pose,
        direction: Vector,
        shape: &dyn Shape,
        options: ShapeCastOptions,
    ) -> Option<(ColliderHandle, ShapeCastHit)> {
        let predicate = |handle: ColliderHandle, _: &Collider| !ignored.contains(&handle);
        let filter = character_query_filter(character).predicate(&predicate);
        let pipeline = self.broad_phase.as_query_pipeline(
            self.narrow_phase.query_dispatcher(),
            &self.bodies,
            &self.colliders,
            filter,
        );

        pipeline.cast_shape(start, direction, shape, options)
    }

    /// Teleports a character and clears its velocity and support.
    pub fn teleport_character(&mut self, character: &mut Character, position: [f32; 3]) {
        let target = to_rapier_point(position);

        if let Some(body) = self.bodies.get_mut(character.body) {
            body.set_translation(target, true);
            body.set_next_kinematic_translation(target);
        }

        if let Some(collider) = self.colliders.get_mut(character.collider) {
            collider.set_translation(target);
        }

        character.vertical_velocity = 0.0;
        character.grounded = false;
    }

    /// Returns a character's centre in game coordinates.
    #[must_use]
    pub fn character_position(&self, character: &Character) -> Option<[f32; 3]> {
        let body = self.bodies.get(character.body)?;

        Some(from_rapier_point(body.translation()))
    }

    /// Returns whether a ray from a game-space point along a direction hits static collision.
    ///
    /// The queried character's own capsule is ignored.
    #[must_use]
    pub fn ray_intersects(
        &self,
        origin: [f32; 3],
        direction: [f32; 3],
        character: &Character,
    ) -> bool {
        let direction = to_rapier_point(direction);

        if direction.length_squared() <= f32::EPSILON {
            return false;
        }

        let ray = Ray::new(to_rapier_point(origin), direction.normalize());
        let pipeline = self.character_query_pipeline(character);

        pipeline.cast_ray(&ray, f32::INFINITY, true).is_some()
    }
}
