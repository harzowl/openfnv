//! Actor turning, dialogue facing and look-at presentation.

use openfnv_core::{FormId, Radians};
use openfnv_data::{Rotation, Transform};

use super::{PLAYER_REFERENCE, Session, TURN_SPEED_DEGREES_PER_SECOND};

impl Session {
    /// Returns one actor's transform and planar offset toward another actor.
    fn planar_toward(&self, actor: FormId, target: FormId) -> Option<(Transform, f32, f32)> {
        let transform = self.actor_world_transform(actor)?;
        let target = self.actor_world_transform(target)?;
        let dx = target.position.x - transform.position.x;
        let dy = target.position.y - transform.position.y;

        (dx * dx + dy * dy > f32::EPSILON).then_some((transform, dx, dy))
    }

    /// Turns the active dialogue speaker toward the listener when possible.
    ///
    /// Player-initiated talk and conversation head tracking face the listener,
    /// except for seated/furniture actors, moving package actors and actors
    /// whose base disables rotating to head tracking.
    pub(super) fn apply_dialogue_facing(&mut self) {
        let Some(speaker) = self
            .dialogue
            .active
            .as_ref()
            .map(|line| line.speaker)
            .or(self.dialogue.speaker)
        else {
            return;
        };
        let Some(target) = self
            .dialogue
            .active
            .as_ref()
            .map(|line| line.target)
            .or(self.dialogue.target)
        else {
            return;
        };

        if speaker == PLAYER_REFERENCE || target == speaker {
            return;
        }

        if self.script.current_furniture_ref(speaker).is_some() || self.actor_is_moving(speaker) {
            return;
        }

        let no_rotate = self.with_world(|world| {
            world
                .reference_actor_base(speaker)
                .and_then(|base| world.actor_base_by_form(base))
                .is_some_and(|base| base.flags & 0x4000_0000 != 0)
        });

        if no_rotate {
            return;
        }

        let Some((transform, dx, dy)) = self.planar_toward(speaker, target) else {
            return;
        };

        self.turn_actor(speaker, transform, dx, dy);
    }

    /// Turns an actor toward its look-at reference, when one is set.
    pub(super) fn apply_look_target(&mut self, actor: FormId, delta: f32) {
        let Some(target) = self.actor_look_target(actor) else {
            return;
        };
        let Some((transform, dx, dy)) = self.planar_toward(actor, target) else {
            return;
        };

        self.turn_actor_toward(actor, transform, dx, dy, turn_step(delta));
    }

    /// Snaps an actor's yaw toward a planar direction and saves the override.
    fn turn_actor(&mut self, actor: FormId, transform: Transform, dx: f32, dy: f32) {
        self.turn_actor_toward(actor, transform, dx, dy, f32::INFINITY);
    }

    /// Turns an actor's yaw toward a planar direction by at most `max_step` radians.
    pub(super) fn turn_actor_toward(
        &mut self,
        actor: FormId,
        transform: Transform,
        dx: f32,
        dy: f32,
        max_step: f32,
    ) {
        let desired = dx.atan2(dy);
        let yaw = step_toward_angle(transform.rotation.yaw, desired, max_step);
        self.set_actor_yaw(actor, transform, yaw);
    }

    /// Turns an actor's yaw toward an absolute heading by at most `max_step` radians.
    pub(super) fn turn_actor_yaw_toward(
        &mut self,
        actor: FormId,
        transform: Transform,
        desired: f32,
        max_step: f32,
    ) {
        let yaw = step_toward_angle(transform.rotation.yaw, desired, max_step);
        self.set_actor_yaw(actor, transform, yaw);
    }

    /// Saves an actor transform override with the supplied yaw.
    fn set_actor_yaw(&mut self, actor: FormId, mut transform: Transform, yaw: f32) {
        transform.rotation = Rotation::new(
            Radians::new(0.0),
            Radians::new(transform.rotation.roll),
            Radians::new(yaw),
        );
        self.script
            .set_reference_transform_override(actor, transform);
    }
}

/// Returns one frame's maximum turning angle in radians.
pub(super) fn turn_step(delta: f32) -> f32 {
    TURN_SPEED_DEGREES_PER_SECOND.to_radians() * delta.max(0.0)
}

/// Wraps an angle into `(-pi, pi]`.
pub(super) fn wrap_angle(angle: f32) -> f32 {
    let tau = std::f32::consts::TAU;

    (angle + std::f32::consts::PI).rem_euclid(tau) - std::f32::consts::PI
}

/// Steps an angle toward a target by at most `max_step` radians.
fn step_toward_angle(current: f32, target: f32, max_step: f32) -> f32 {
    let delta = wrap_angle(target - current);

    if max_step.is_finite() {
        current + delta.clamp(-max_step, max_step)
    } else {
        current + delta
    }
}
