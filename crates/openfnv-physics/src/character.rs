//! A kinematic capsule on Rapier's move-and-slide controller.

use rapier3d::control::{CharacterAutostep, CharacterLength, KinematicCharacterController};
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
            offset: CharacterLength::Absolute(1.0),
            // TODO(#134): confirm the original snap distance from the oracle.
            snap_to_ground: None,
            // Raised from Rapier's 1e-4 for the 7-units-per-Havok-unit world scale.
            normal_nudge_factor: 0.01,
            // TODO(#134): read the step height from actor settings.
            autostep: Some(CharacterAutostep {
                max_height: CharacterLength::Absolute(32.0),
                min_width: CharacterLength::Absolute(8.0),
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
        if jump && character.grounded {
            character.vertical_velocity = character.config.jump_speed;
        }

        character.vertical_velocity += character.config.gravity * dt;

        let speed = character.config.move_speed * speed_scale;
        let length = (direction[0] * direction[0] + direction[1] * direction[1]).sqrt();
        let (wish_x, wish_y) = if length > f32::EPSILON {
            (direction[0] / length * speed, direction[1] / length * speed)
        } else {
            (0.0, 0.0)
        };
        let desired = to_rapier_point([wish_x * dt, wish_y * dt, character.vertical_velocity * dt]);
        let Some(body) = self.bodies.get(character.body) else {
            return CharacterState {
                position: from_rapier_point(Vec3::ZERO),
                grounded: false,
                vertical_velocity: character.vertical_velocity,
            };
        };
        let position = body.translation();
        let movement = {
            let pipeline = self.broad_phase.as_query_pipeline(
                self.narrow_phase.query_dispatcher(),
                &self.bodies,
                &self.colliders,
                QueryFilter::default().exclude_collider(character.collider),
            );

            character.controller.move_shape(
                dt,
                &pipeline,
                &character.shape,
                &Pose::from_translation(position),
                desired,
                |_| {},
            )
        };
        let target = position + movement.translation;

        if let Some(body) = self.bodies.get_mut(character.body) {
            body.set_next_kinematic_translation(target);
        }

        character.grounded = movement.grounded;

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
        if let Some(body) = self.bodies.get_mut(character.body) {
            let target = to_rapier_point(position);

            body.set_translation(target, true);
            body.set_next_kinematic_translation(target);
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
}
