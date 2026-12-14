//! Swept capsule movement and wall sliding for the character controller.

use rapier3d::parry::query::ShapeCastOptions;
use rapier3d::prelude::*;

use crate::character::{Character, CharacterState};
use crate::character_contact::{CONTACT_SKIN, SLOPE_COSINE};
use crate::world::{PhysicsWorld, from_rapier_point};

/// Maximum number of slide iterations in one fixed step.
const MAX_SLIDES: usize = 8;

/// Maximum non-blocking contacts skipped while finding the next blocking hit.
const MAX_SKIPPED_CONTACTS: usize = 16;

/// Small threshold below which a remaining translation is treated as zero.
const MOVE_EPSILON: f32 = 1.0e-2;

/// Provisional ground-snap distance in game units.
// TODO(#134): confirm the original snap distance from the oracle.
const GROUND_SNAP_DISTANCE: f32 = 16.0;

/// Provisional maximum step height in game units.
// TODO(#134): read the step height from actor settings.
const STEP_HEIGHT: f32 = 32.0;

/// Horizontal clearance used to test whether a step can support the capsule.
// TODO(#134): read the step clearance from actor settings.
const STEP_MIN_WIDTH: f32 = 12.5;

/// The first blocking hit along one sweep.
struct BlockingHit {
    /// Outward surface normal from the hit collider.
    normal: Vector,

    /// Speed toward the surface along the sweep direction.
    approach: f32,

    /// Distance along the sweep until the capsule touches the surface.
    toi: f32,
}

/// The result of stepping onto a low obstacle.
struct StepUp {
    /// Character centre after landing on the step.
    position: Vector,

    /// Movement left after consuming the horizontal step advance.
    remaining: Vector,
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

    crate::world::to_rapier_point([wish_x * dt, wish_y * dt, character.vertical_velocity * dt])
}

/// Applies one blocking hit to the position and remaining movement.
fn advance_to_hit(
    mut position: Vector,
    mut remaining: Vector,
    direction: Vector,
    distance: f32,
    hit: &BlockingHit,
) -> (Vector, Vector) {
    let mut allowed = if hit.approach > MOVE_EPSILON {
        let gap = (hit.toi * hit.approach).min(CONTACT_SKIN);
        let correction = CONTACT_SKIN - gap;

        if correction > 0.0 {
            position += hit.normal * correction;
        }

        (hit.toi - CONTACT_SKIN / hit.approach).clamp(0.0, distance)
    } else {
        hit.toi.clamp(0.0, distance)
    };

    if allowed <= MOVE_EPSILON {
        allowed = 0.0;
    }

    position += direction * allowed;
    remaining -= direction * allowed;

    (position, remaining)
}

impl PhysicsWorld {
    /// Casts the character capsule, ignoring the given colliders and sensors.
    fn cast_character(
        &self,
        character: &Character,
        ignored: &[ColliderHandle],
        position: Vector,
        direction: Vector,
        distance: f32,
    ) -> Option<(ColliderHandle, ShapeCastHit)> {
        let predicate = |handle: ColliderHandle, _: &Collider| !ignored.contains(&handle);
        let filter = QueryFilter::default()
            .exclude_collider(character.collider)
            .exclude_rigid_body(character.body)
            .exclude_sensors()
            .predicate(&predicate);
        let pipeline = self.broad_phase.as_query_pipeline(
            self.narrow_phase.query_dispatcher(),
            &self.bodies,
            &self.colliders,
            filter,
        );

        pipeline.cast_shape(
            &Pose::from_translation(position),
            direction,
            &character.shape,
            ShapeCastOptions {
                target_distance: 0.0,
                max_time_of_impact: distance,
                stop_at_penetration: true,
                compute_impact_geometry_on_penetration: true,
            },
        )
    }

    /// Finds the first hit along a sweep that actually blocks the direction.
    fn blocking_hit(
        &self,
        character: &Character,
        position: Vector,
        direction: Vector,
        distance: f32,
    ) -> Option<BlockingHit> {
        let mut ignored = Vec::new();

        for _ in 0..MAX_SKIPPED_CONTACTS {
            let (handle, hit) =
                self.cast_character(character, &ignored, position, direction, distance)?;
            let normal = hit.normal1;
            let approach = -direction.dot(normal);
            let toi = hit.time_of_impact.max(0.0);

            if toi <= MOVE_EPSILON && approach <= MOVE_EPSILON {
                ignored.push(handle);
                continue;
            }

            return Some(BlockingHit {
                normal,
                approach,
                toi,
            });
        }

        None
    }

    /// Returns the floor height found by the step probe, when a step is clear.
    fn step_landing_height(
        &self,
        character: &Character,
        position: Vector,
        direction: Vector,
    ) -> Option<f32> {
        let up = Vector::Y;

        if self
            .cast_character(character, &[], position, up, STEP_HEIGHT)
            .is_some()
        {
            return None;
        }

        let raised = position + up * STEP_HEIGHT;

        if self
            .cast_character(character, &[], raised, direction, STEP_MIN_WIDTH)
            .is_some()
        {
            return None;
        }

        let probe = raised + direction * STEP_MIN_WIDTH;
        let (_, down) =
            self.cast_character(character, &[], probe, -up, STEP_HEIGHT + CONTACT_SKIN)?;

        if down.normal1.y < SLOPE_COSINE {
            return None;
        }

        Some(probe.y - down.time_of_impact + CONTACT_SKIN)
    }

    /// Tries to lift the capsule onto a low obstacle blocking its path.
    fn try_step_up(
        &self,
        character: &Character,
        position: Vector,
        remaining: Vector,
        normal: Vector,
        grounded: bool,
    ) -> Option<StepUp> {
        if !grounded || normal.y >= SLOPE_COSINE || remaining.y > MOVE_EPSILON {
            return None;
        }

        let horizontal = Vector::new(remaining.x, 0.0, remaining.z);
        let horizontal_length = horizontal.length();

        if horizontal_length <= MOVE_EPSILON {
            return None;
        }

        let direction = horizontal / horizontal_length;
        let advance = horizontal_length.min(STEP_MIN_WIDTH);
        let landing_y = self.step_landing_height(character, position, direction)?;
        let rise = landing_y - position.y;

        if rise <= 0.0 || rise > STEP_HEIGHT + CONTACT_SKIN {
            return None;
        }

        let landing = position + direction * advance;
        let landing = Vector::new(landing.x, landing_y, landing.z);
        let mut next_remaining = remaining - direction * advance;
        next_remaining.y = 0.0;

        Some(StepUp {
            position: landing,
            remaining: next_remaining,
        })
    }

    /// Sweeps the capsule and slides it along blocking surfaces.
    fn sweep_character(
        &self,
        character: &Character,
        mut position: Vector,
        mut remaining: Vector,
        was_grounded: bool,
    ) -> (Vector, bool) {
        let mut planes = self.nearby_contact_planes(character, position);
        let mut grounded = false;

        for _ in 0..MAX_SLIDES {
            if remaining.length() <= MOVE_EPSILON {
                break;
            }

            let distance = remaining.length();
            let direction = remaining / distance;
            let Some(hit) = self.blocking_hit(character, position, direction, distance) else {
                position += remaining;
                break;
            };

            if let Some(step) = self.try_step_up(
                character,
                position,
                remaining,
                hit.normal,
                was_grounded || grounded,
            ) {
                position = step.position;
                remaining = step.remaining;
                grounded = true;
                continue;
            }

            if hit.normal.y >= SLOPE_COSINE {
                grounded = true;
            }

            (position, remaining) = advance_to_hit(position, remaining, direction, distance, &hit);
            planes.add_contact(hit.normal);
            remaining = planes.project(remaining);
        }

        (position, grounded)
    }

    /// Keeps a grounded character on the floor while snapping over small drops.
    fn snap_character(
        &self,
        character: &Character,
        mut position: Vector,
        was_grounded: bool,
        grounded: bool,
    ) -> (Vector, bool) {
        let enabled = (was_grounded || grounded) && character.vertical_velocity <= 0.0;

        if !enabled {
            return (position, grounded);
        }

        let Some((_, hit)) = self.cast_character(
            character,
            &[],
            position,
            -Vector::Y,
            GROUND_SNAP_DISTANCE + CONTACT_SKIN,
        ) else {
            return (position, grounded);
        };

        if hit.normal1.y < SLOPE_COSINE {
            return (position, grounded);
        }

        let snap = (hit.time_of_impact - CONTACT_SKIN).max(0.0);
        position -= Vector::Y * snap;

        (position, true)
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
        let Some(position) = self.bodies.get(character.body).map(RigidBody::translation) else {
            return CharacterState {
                position: from_rapier_point(Vec3::ZERO),
                grounded: false,
                vertical_velocity: character.vertical_velocity,
            };
        };
        let (position, grounded) = self.sweep_character(character, position, desired, was_grounded);
        let (position, grounded) = self.snap_character(character, position, was_grounded, grounded);

        if let Some(body) = self.bodies.get_mut(character.body) {
            body.set_next_kinematic_translation(position);
        }

        character.grounded = grounded;

        if character.grounded && character.vertical_velocity < 0.0 {
            character.vertical_velocity = 0.0;
        }

        CharacterState {
            position: from_rapier_point(position),
            grounded: character.grounded,
            vertical_velocity: character.vertical_velocity,
        }
    }
}
