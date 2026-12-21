//! Swept capsule movement and wall sliding for the character controller.

use openfnv_core::{PlanarDirection, Position, Seconds};
use rapier3d::parry::query::ShapeCastOptions;
use rapier3d::prelude::*;

use crate::character::{Character, CharacterMotionState, CharacterState, ColliderCastHit};
use crate::world::{PhysicsWorld, from_rapier_point};

/// Maximum number of slide iterations in one fixed step.
const MAX_SLIDES: usize = 8;

/// Maximum non-blocking contacts skipped while finding the next blocking hit.
const MAX_SKIPPED_CONTACTS: usize = 16;

/// Small threshold below which a remaining translation is treated as zero.
const MOVE_EPSILON: f32 = 1.0e-2;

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

/// The capsule position and remaining movement after a blocking hit.
struct HitAdvance {
    /// Capsule centre after moving up to the blocking surface.
    position: Vector,

    /// Translation left after consuming the allowed part of the sweep.
    remaining: Vector,
}

/// The result of a sweep or ground-snap phase.
struct CharacterStepOutcome {
    /// Capsule centre after the phase, in Rapier coordinates.
    position: Vector,

    /// Whether the phase detected or retained ground support.
    grounded: bool,
}

/// Applies gravity while airborne and starts a jump from grounded state.
fn update_vertical_velocity(character: &mut Character, jump: bool, dt: f32) {
    if character.motion.grounded {
        character.motion.vertical_velocity = 0.0;
    }

    if jump && character.motion.grounded {
        character.motion.vertical_velocity = character.config.jump_speed(character.motion.swimming);
        character.motion.grounded = false;
    }

    if !character.motion.grounded {
        character.motion.vertical_velocity += character.config.gravity * dt;
    }
}

/// Builds the desired capsule translation for one fixed step.
fn desired_translation(
    character: &Character,
    direction: PlanarDirection,
    speed_scale: f32,
    dt: f32,
) -> Vector {
    let speed = character.config.move_speed * speed_scale;
    let length = (direction.x * direction.x + direction.y * direction.y).sqrt();
    let (wish_x, wish_y) = if length > f32::EPSILON {
        (direction.x / length * speed, direction.y / length * speed)
    } else {
        (0.0, 0.0)
    };

    crate::world::to_rapier_point(Position::new(
        wish_x * dt,
        wish_y * dt,
        character.motion.vertical_velocity * dt,
    ))
}

/// Applies one blocking hit to the position and remaining movement.
fn advance_to_hit(
    mut position: Vector,
    mut remaining: Vector,
    direction: Vector,
    distance: f32,
    hit: &BlockingHit,
    contact_skin: f32,
) -> HitAdvance {
    let mut allowed = if hit.approach > MOVE_EPSILON {
        let gap = (hit.toi * hit.approach).min(contact_skin);
        let correction = contact_skin - gap;

        if correction > 0.0 {
            position += hit.normal * correction;
        }

        (hit.toi - contact_skin / hit.approach).clamp(0.0, distance)
    } else {
        hit.toi.clamp(0.0, distance)
    };

    if allowed <= MOVE_EPSILON {
        allowed = 0.0;
    }

    position += direction * allowed;
    remaining -= direction * allowed;

    HitAdvance {
        position,
        remaining,
    }
}

/// Returns the horizontal distance the step probe looks ahead.
fn step_probe_distance(character: &Character) -> f32 {
    let cosine = character.config.slope_cosine;
    let sine = (1.0 - cosine * cosine).max(0.0).sqrt();

    if sine <= f32::EPSILON {
        character.config.step_height
    } else {
        character.config.step_height * cosine / sine
    }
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
    ) -> Option<ColliderCastHit> {
        self.cast_shape_ignoring(
            character,
            ignored,
            &Pose::from_translation(position),
            direction,
            &character.body.shape,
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
            let cast = self.cast_character(character, &ignored, position, direction, distance)?;
            let normal = cast.hit.normal1;
            let approach = -direction.dot(normal);
            let toi = cast.hit.time_of_impact.max(0.0);

            if toi <= MOVE_EPSILON && approach <= MOVE_EPSILON {
                ignored.push(cast.handle);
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

        let step_height = character.config.step_height;
        let clearance = step_probe_distance(character);

        if self
            .cast_character(character, &[], position, up, step_height)
            .is_some()
        {
            return None;
        }

        let raised = position + up * step_height;

        if self
            .cast_character(character, &[], raised, direction, clearance)
            .is_some()
        {
            return None;
        }

        let probe = raised + direction * clearance;
        let down = self
            .cast_character(
                character,
                &[],
                probe,
                -up,
                step_height + character.config.contact_skin,
            )?
            .hit;

        if down.normal1.y < character.config.slope_cosine {
            return None;
        }

        Some(probe.y - down.time_of_impact + character.config.contact_skin)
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
        if !grounded || normal.y >= character.config.slope_cosine || remaining.y > MOVE_EPSILON {
            return None;
        }

        let horizontal = Vector::new(remaining.x, 0.0, remaining.z);
        let horizontal_length = horizontal.length();

        if horizontal_length <= MOVE_EPSILON {
            return None;
        }

        let direction = horizontal / horizontal_length;
        let advance = horizontal_length.min(step_probe_distance(character));
        let landing_y = self.step_landing_height(character, position, direction)?;
        let rise = landing_y - position.y;

        if rise <= 0.0 || rise > character.config.step_height + character.config.contact_skin {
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
    ) -> CharacterStepOutcome {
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

            if hit.normal.y >= character.config.slope_cosine {
                grounded = true;
            }

            let advance = advance_to_hit(
                position,
                remaining,
                direction,
                distance,
                &hit,
                character.config.contact_skin,
            );

            position = advance.position;
            remaining = advance.remaining;
            planes.add_contact(hit.normal, character.config.slope_cosine);
            remaining = planes.project(remaining);
        }

        CharacterStepOutcome { position, grounded }
    }

    /// Keeps a grounded character on the floor while snapping over small drops.
    fn snap_character(
        &self,
        character: &Character,
        mut position: Vector,
        was_grounded: bool,
        grounded: bool,
    ) -> CharacterStepOutcome {
        let enabled = (was_grounded || grounded) && character.motion.vertical_velocity <= 0.0;

        if !enabled {
            return CharacterStepOutcome { position, grounded };
        }

        let Some(cast) = self.cast_character(
            character,
            &[],
            position,
            -Vector::Y,
            character.config.ground_snap_distance + character.config.contact_skin,
        ) else {
            return CharacterStepOutcome { position, grounded };
        };

        if cast.hit.normal1.y < character.config.slope_cosine {
            return CharacterStepOutcome { position, grounded };
        }

        let snap = (cast.hit.time_of_impact - character.config.contact_skin).max(0.0);
        position -= Vector::Y * snap;

        CharacterStepOutcome {
            position,
            grounded: true,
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
        direction: PlanarDirection,
        jump: bool,
        speed_scale: f32,
        dt: Seconds,
    ) -> CharacterState {
        let dt = dt.value();
        let was_grounded = character.motion.grounded;

        update_vertical_velocity(character, jump, dt);

        let desired = desired_translation(character, direction, speed_scale, dt);
        let Some(position) = self
            .scene
            .bodies
            .get(character.body.body)
            .map(RigidBody::translation)
        else {
            return CharacterState {
                position: Position::ZERO,
                motion: CharacterMotionState {
                    grounded: false,
                    vertical_velocity: character.motion.vertical_velocity,
                },
            };
        };
        let swept = self.sweep_character(character, position, desired, was_grounded);
        let snapped = self.snap_character(character, swept.position, was_grounded, swept.grounded);

        if let Some(body) = self.scene.bodies.get_mut(character.body.body) {
            body.set_next_kinematic_translation(snapped.position);
        }

        character.motion.grounded = snapped.grounded;

        if character.motion.grounded && character.motion.vertical_velocity < 0.0 {
            character.motion.vertical_velocity = 0.0;
        }

        let position = from_rapier_point(snapped.position);

        CharacterState {
            position,
            motion: CharacterMotionState {
                grounded: character.motion.grounded,
                vertical_velocity: character.motion.vertical_velocity,
            },
        }
    }
}
