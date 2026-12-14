//! A kinematic capsule on Rapier's move-and-slide controller.

use std::f32::consts::FRAC_PI_4;

use rapier3d::control::{CharacterAutostep, CharacterLength, KinematicCharacterController};
use rapier3d::parry::query::ShapeCastOptions;
use rapier3d::prelude::*;

use crate::world::{PhysicsWorld, from_rapier_point, to_rapier_point};

/// Gap kept between the capsule and the world, in game units.
///
/// The skin keeps shape casts numerically stable on triangle edges. An
/// absolute game-unit value avoids Rapier's metre-scale relative default.
const CONTROLLER_SKIN: f32 = 0.1;

/// Minimum free width beyond a step, relative to the capsule height.
const AUTOSTEP_MIN_WIDTH: f32 = 0.5;

/// Maximum climbable slope and the angle where sliding starts, in radians.
const SLOPE_LIMIT: f32 = FRAC_PI_4;

/// Provisional ground-snap distance in game units.
// TODO(#134): confirm the original snap distance from the oracle.
const GROUND_SNAP_DISTANCE: f32 = 16.0;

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
/// Holds the Rapier body and its move-and-slide controller; move it through
/// [`PhysicsWorld`] so the body and the cached state stay in step.
pub struct Character {
    /// Rapier body owned by this controller.
    body: RigidBodyHandle,

    /// Capsule collider attached to `body`.
    collider: ColliderHandle,

    /// Capsule dimensions reused for movement and collider builds.
    shape: Capsule,

    /// Move-and-slide controller.
    controller: KinematicCharacterController,

    /// Tuning values.
    config: CharacterConfig,

    /// Current upward velocity.
    vertical_velocity: f32,

    /// Whether the last move touched the ground.
    grounded: bool,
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

/// Applies gravity while airborne and starts a jump from grounded state.
fn update_vertical_velocity(character: &mut Character, jump: bool, dt: f32) {
    if character.grounded {
        character.vertical_velocity = 0.0;
    }

    if jump && character.grounded {
        character.vertical_velocity = character.config.jump_speed;
        character.grounded = false;
    }

    if !character.grounded {
        character.vertical_velocity += character.config.gravity * dt;
    }
}

/// Builds the desired capsule translation for one fixed step.
fn desired_translation(
    character: &Character,
    direction: [f32; 2],
    speed_scale: f32,
    dt: f32,
) -> Vector {
    let speed = character.config.move_speed * speed_scale;
    let length = (direction[0] * direction[0] + direction[1] * direction[1]).sqrt();
    let (wish_x, wish_y) = if length > f32::EPSILON {
        (direction[0] / length * speed, direction[1] / length * speed)
    } else {
        (0.0, 0.0)
    };

    to_rapier_point([wish_x * dt, wish_y * dt, character.vertical_velocity * dt])
}

/// Casts the capsule down and returns the distance to ground within snap range.
fn ground_snap(pipeline: &QueryPipeline, character: &Character, position: Pose) -> Option<f32> {
    let options = ShapeCastOptions {
        target_distance: CONTROLLER_SKIN,
        stop_at_penetration: false,
        max_time_of_impact: GROUND_SNAP_DISTANCE,
        compute_impact_geometry_on_penetration: true,
    };
    let (_, hit) = pipeline.cast_shape(&position, -Vector::Y, &character.shape, options)?;

    Some(hit.time_of_impact)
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
        let controller = KinematicCharacterController {
            offset: CharacterLength::Absolute(CONTROLLER_SKIN),
            snap_to_ground: Some(CharacterLength::Absolute(GROUND_SNAP_DISTANCE)),
            max_slope_climb_angle: SLOPE_LIMIT,
            min_slope_slide_angle: SLOPE_LIMIT,
            // TODO(#134): read the step height from actor settings.
            autostep: Some(CharacterAutostep {
                max_height: CharacterLength::Absolute(32.0),
                min_width: CharacterLength::Relative(AUTOSTEP_MIN_WIDTH),
                include_dynamic_bodies: false,
            }),
            ..KinematicCharacterController::default()
        };

        Character {
            body,
            collider,
            shape: Capsule::new_y(config.half_height, config.radius),
            controller,
            config,
            vertical_velocity: 0.0,
            grounded: false,
        }
    }

    /// Builds a query pipeline that ignores the character capsule and sensors.
    fn character_query_pipeline<'a>(&'a self, character: &Character) -> QueryPipeline<'a> {
        self.broad_phase.as_query_pipeline(
            self.narrow_phase.query_dispatcher(),
            &self.bodies,
            &self.colliders,
            QueryFilter::default()
                .exclude_collider(character.collider)
                .exclude_rigid_body(character.body)
                .exclude_sensors(),
        )
    }

    /// Moves a character and returns its new state.
    ///
    /// `direction` is a game-space horizontal wish direction in `(x, y)`;
    /// `jump` requests a jump when the character is grounded. `speed_scale`
    /// multiplies the configured ground speed.
    pub fn move_character(
        &mut self,
        character: &mut Character,
        direction: [f32; 2],
        jump: bool,
        speed_scale: f32,
        dt: f32,
    ) -> CharacterState {
        let was_grounded = character.grounded;

        update_vertical_velocity(character, jump, dt);

        let desired = desired_translation(character, direction, speed_scale, dt);
        let Some(body) = self.bodies.get(character.body) else {
            return CharacterState {
                position: from_rapier_point(Vec3::ZERO),
                grounded: false,
                vertical_velocity: character.vertical_velocity,
            };
        };
        let position = body.translation();
        let (translation, grounded) = {
            let pipeline = self.character_query_pipeline(character);
            let movement = character.controller.move_shape(
                dt,
                &pipeline,
                &character.shape,
                &Pose::from_translation(position),
                desired,
                |_| {},
            );
            let mut translation = movement.translation;
            let mut grounded = movement.grounded;

            if was_grounded
                && !grounded
                && character.vertical_velocity <= 0.0
                && let Some(distance) = ground_snap(
                    &pipeline,
                    character,
                    Pose::from_translation(position + translation),
                )
            {
                translation -= Vector::Y * distance;
                grounded = true;
            }

            (translation, grounded)
        };
        let target = position + translation;

        if let Some(body) = self.bodies.get_mut(character.body) {
            body.set_next_kinematic_translation(target);
        }

        character.grounded = grounded;

        if character.grounded && character.vertical_velocity < 0.0 {
            character.vertical_velocity = 0.0;
        }

        CharacterState {
            position: from_rapier_point(target),
            grounded: character.grounded,
            vertical_velocity: character.vertical_velocity,
        }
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
