//! The kinematic capsule and the character-controller seam.
//!
//! Rapier's character controller is the only place that knows the player is a
//! shape cast against the static world. The game hands over a desired
//! translation and receives the resolved translation and grounded state.

use bevy::prelude::*;
use rapier3d::control::{CharacterAutostep, CharacterLength, KinematicCharacterController};
use rapier3d::prelude::{
    ColliderBuilder, ColliderHandle, QueryFilter, Ray, RigidBodyBuilder, RigidBodyHandle, Vector,
};

use super::{CollisionLayer, GamePhysics};

/// Gap kept between the capsule and the world, in game units.
///
/// The skin keeps shape casts numerically stable on triangle edges. It is an
/// absolute game-unit value: Rapier's relative default assumes a metre-scale
/// capsule, and one relative percent of a 192-unit player is large enough to
/// block horizontal casts while standing.
const CONTROLLER_SKIN: f32 = 0.1;

/// Minimum free width beyond a step, relative to the capsule height.
const AUTOSTEP_MIN_WIDTH: f32 = 0.5;

/// The default maximum climb or slide angle, in radians.
const DEFAULT_SLOPE_LIMIT: f32 = std::f32::consts::FRAC_PI_4;

/// The default step height in game units.
const DEFAULT_STEP_HEIGHT: f32 = 32.0;

/// The default ground snap distance in game units.
const DEFAULT_SNAP_DISTANCE: f32 = 16.0;

/// Tuning for the kinematic character controller.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CharacterControllerSettings {
    /// Maximum obstacle height the capsule steps over, in game units.
    pub step_height: f32,

    /// Distance over which the capsule snaps down to the ground, in game units.
    pub snap_distance: f32,

    /// Maximum climbable slope and the angle where sliding starts, in radians.
    pub slope_limit: f32,
}

impl Default for CharacterControllerSettings {
    fn default() -> Self {
        Self {
            step_height: DEFAULT_STEP_HEIGHT,
            snap_distance: DEFAULT_SNAP_DISTANCE,
            slope_limit: DEFAULT_SLOPE_LIMIT,
        }
    }
}

/// Opaque handle to the player's kinematic rigid body.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CharacterBody {
    /// Rapier's handle; it stays inside the engine.
    raw: RigidBodyHandle,
}

/// Opaque handle to the player's capsule collider.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CharacterCollider {
    /// Rapier's handle; it stays inside the engine.
    raw: ColliderHandle,
}

/// The body and collider created for one character.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CharacterHandles {
    /// The kinematic body the game moves.
    pub body: CharacterBody,

    /// The capsule collider used by the character controller.
    pub collider: CharacterCollider,
}

/// The controller's resolved movement for one fixed tick.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CharacterMovement {
    /// Translation to apply, after sliding and stepping.
    pub translation: Vec3,

    /// Whether the capsule touched the ground.
    pub grounded: bool,
}

impl GamePhysics {
    /// Spawns a kinematic capsule and returns its handles.
    ///
    /// The capsule's vertical centre is the body position. `half_height` is
    /// the half length of the cylindrical section and excludes the two caps.
    pub fn spawn_character(
        &mut self,
        position: Vec3,
        radius: f32,
        half_height: f32,
    ) -> CharacterHandles {
        let body = self.world.bodies.insert(
            RigidBodyBuilder::kinematic_position_based()
                .translation(rapier_vector(position))
                .build(),
        );
        let collider = self.world.colliders.insert_with_parent(
            ColliderBuilder::capsule_y(half_height, radius)
                .collision_groups(CollisionLayer::Player.interaction_groups())
                .build(),
            body,
            &mut self.world.bodies,
        );

        CharacterHandles {
            body: CharacterBody { raw: body },
            collider: CharacterCollider { raw: collider },
        }
    }

    /// Returns the capsule centre, when the body still exists.
    #[must_use]
    pub fn character_translation(&self, body: CharacterBody) -> Option<Vec3> {
        let body = self.world.bodies.get(body.raw)?;
        let translation = body.translation();

        Some(Vec3::new(translation.x, translation.y, translation.z))
    }

    /// Moves the character capsule to `position` without sweeping it.
    ///
    /// Used when a debug mode bypasses the controller and must resync the
    /// physics pose before normal movement resumes.
    pub fn teleport_character(
        &mut self,
        body: CharacterBody,
        collider: CharacterCollider,
        position: Vec3,
    ) -> bool {
        let translation = rapier_vector(position);
        let Some(rapier_body) = self.world.bodies.get_mut(body.raw) else {
            return false;
        };
        rapier_body.set_translation(translation, true);

        if let Some(rapier_collider) = self.world.colliders.get_mut(collider.raw) {
            rapier_collider.set_translation(translation);
        }

        true
    }

    /// Casts a ray against the static world, optionally excluding one collider.
    ///
    /// Returns the distance to the nearest hit, or `None`. The filter skips
    /// sensors so trigger volumes do not block a view ray.
    pub fn cast_ray(
        &self,
        origin: Vec3,
        direction: Vec3,
        max_distance: f32,
        exclude: Option<CharacterCollider>,
    ) -> Option<f32> {
        let ray = Ray::new(rapier_vector(origin), rapier_vector(direction));
        let mut filter = QueryFilter::default().exclude_sensors();

        if let Some(collider) = exclude {
            filter = filter.exclude_collider(collider.raw);
        }

        let (_, distance) = self.world.cast_ray(&ray, max_distance, true, filter)?;

        Some(distance)
    }
}

/// Resolves one desired translation through Rapier's character controller.
///
/// `desired_translation` is in game units for one fixed tick. The helper
/// excludes the player's own body and sensors, then advances the kinematic
/// body to the corrected position. Call it before the physics step so the
/// body and collider move together in the same tick.
#[must_use]
pub fn move_character(
    physics: &mut GamePhysics,
    body: CharacterBody,
    collider: CharacterCollider,
    desired_translation: Vec3,
    settings: &CharacterControllerSettings,
) -> Option<CharacterMovement> {
    let controller = character_controller(settings);
    let dt = physics.world.integration_parameters.dt;
    let resolved = {
        let character = physics.world.colliders.get(collider.raw)?;
        let pose = *character.position();
        let filter = QueryFilter::default()
            .exclude_collider(collider.raw)
            .exclude_rigid_body(body.raw)
            .exclude_sensors();
        let pipeline = physics.world.query_pipeline_with_filter(filter);

        // The controller keeps the capsule's skin away from the surface. The
        // shape cast then never starts exactly on a triangle edge, which is
        // what stops the player from jittering across static meshes.
        controller.move_shape(
            dt,
            &pipeline,
            character.shape(),
            &pose,
            rapier_vector(desired_translation),
            |_| {},
        )
    };
    let rapier_body = physics.world.bodies.get_mut(body.raw)?;
    let translation = rapier_body.translation() + resolved.translation;
    rapier_body.set_next_kinematic_translation(translation);

    Some(CharacterMovement {
        translation: bevy_vector(resolved.translation),
        grounded: resolved.grounded,
    })
}

/// Builds the Rapier controller for one movement configuration.
fn character_controller(settings: &CharacterControllerSettings) -> KinematicCharacterController {
    KinematicCharacterController {
        offset: CharacterLength::Absolute(CONTROLLER_SKIN),
        autostep: Some(CharacterAutostep {
            max_height: CharacterLength::Absolute(settings.step_height),
            min_width: CharacterLength::Relative(AUTOSTEP_MIN_WIDTH),
            include_dynamic_bodies: false,
        }),
        max_slope_climb_angle: settings.slope_limit,
        min_slope_slide_angle: settings.slope_limit,
        snap_to_ground: Some(CharacterLength::Absolute(settings.snap_distance)),
        ..KinematicCharacterController::default()
    }
}

/// Converts a Bevy point into Rapier's vector type.
fn rapier_vector(value: Vec3) -> Vector {
    Vector::new(value.x, value.y, value.z)
}

/// Converts a Rapier vector into Bevy space.
fn bevy_vector(value: Vector) -> Vec3 {
    Vec3::new(value.x, value.y, value.z)
}
