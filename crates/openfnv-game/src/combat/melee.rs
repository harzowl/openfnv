//! Hostile actor movement and melee.

use bevy::prelude::*;
use openfnv_engine::{CellOverlay, GamePhysics};

use super::actor::{face, ground_height};
use super::damage::{equipped_armor, mitigate};
use super::{HostileActor, WeaponInput};
use crate::inventory::PlayerHealth;
use crate::movement::MovementConfig;
use crate::player::Player;

/// TEMPORARY: assumed gecko attack interval in seconds. Replace it with the
/// attack animation timing in #373.
const GECKO_ATTACK_INTERVAL: f32 = 1.0;

/// TEMPORARY: distance at which placed actors start pursuing. Replace it with
/// package and detection state in #373.
const ACTOR_ACTIVATION_RANGE: f32 = 2_000.0;

/// Moves hostile actors toward the player and applies their melee damage.
pub(super) fn gecko_ai(
    time: Res<Time>,
    mut input: WeaponInput,
    movement: Res<MovementConfig>,
    mut overlay: Option<ResMut<CellOverlay>>,
    players: Query<&Player>,
    mut actors: Query<(&mut HostileActor, &mut Transform)>,
) {
    if input.health.is_dead() {
        return;
    }

    let Ok(player) = players.single() else {
        return;
    };
    let delta = time.delta_secs();
    let (damage_threshold, damage_resistance) =
        equipped_armor(input.order.as_deref(), &input.equipment);
    let context = MeleeContext {
        target: player.position,
        capsule_radius: movement.capsule_radius,
        physics: &input.physics,
        delta,
        damage_threshold,
        damage_resistance,
        difficulty: input.difficulty.incoming_damage(),
    };

    for (mut actor, mut transform) in &mut actors {
        advance_actor(
            &mut actor,
            &mut transform,
            &mut input.health,
            &mut overlay,
            &context,
        );
    }
}

/// Shared values for one melee update across all actors.
struct MeleeContext<'a> {
    /// Player position.
    target: Vec3,

    /// Player capsule radius.
    capsule_radius: f32,

    /// Static physics for ground probes.
    physics: &'a GamePhysics,

    /// Frame delta in seconds.
    delta: f32,

    /// Player damage threshold.
    damage_threshold: f32,

    /// Player damage resistance.
    damage_resistance: f32,

    /// Incoming difficulty multiplier.
    difficulty: f32,
}

/// Advances one actor's chase or attack for the current frame.
fn advance_actor(
    actor: &mut HostileActor,
    transform: &mut Transform,
    health: &mut PlayerHealth,
    overlay: &mut Option<ResMut<CellOverlay>>,
    context: &MeleeContext<'_>,
) {
    if actor.dead {
        return;
    }

    actor.attack_cooldown = (actor.attack_cooldown - context.delta).max(0.0);

    let offset = context.target - transform.translation;
    let horizontal = Vec3::new(offset.x, 0.0, offset.z);
    let distance = horizontal.length();
    // The record's reach starts at the actor origin. Add the target capsule
    // radius so the hit lands on the body surface rather than its centre.
    let attack_distance = actor.attack_reach + context.capsule_radius;

    if distance > ACTOR_ACTIVATION_RANGE {
        return;
    }

    if distance <= attack_distance {
        face(transform, horizontal);

        if actor.attack_cooldown <= 0.0 {
            apply_melee(
                actor,
                health,
                context.damage_threshold,
                context.damage_resistance,
                context.difficulty,
                overlay,
            );
        }

        return;
    }

    chase_actor(
        actor,
        transform,
        context.target,
        attack_distance,
        context.physics,
        context.delta,
    );
}

/// Moves one actor toward the player without entering attack range.
fn chase_actor(
    actor: &HostileActor,
    transform: &mut Transform,
    target: Vec3,
    attack_distance: f32,
    physics: &GamePhysics,
    delta: f32,
) {
    let offset = target - transform.translation;
    let horizontal = Vec3::new(offset.x, 0.0, offset.z);
    let distance = horizontal.length();
    let direction = horizontal.normalize_or_zero();
    let step = (actor.speed * delta).min(distance - attack_distance);
    let next = transform.translation + direction * step;
    let ground = ground_height(physics, next);

    transform.translation = Vec3::new(next.x, ground.y, next.z);
    face(transform, direction);
}

/// Applies one melee hit and starts the cooldown.
fn apply_melee(
    actor: &mut HostileActor,
    health: &mut PlayerHealth,
    damage_threshold: f32,
    damage_resistance: f32,
    difficulty: f32,
    overlay: &mut Option<ResMut<CellOverlay>>,
) {
    let damage = mitigate(actor.damage, damage_threshold, damage_resistance) * difficulty;
    let removed = health.apply_damage(damage);
    actor.attack_cooldown = GECKO_ATTACK_INTERVAL;

    let message = if health.is_dead() {
        "You died".to_string()
    } else {
        format!("{} hit you for {removed:.0}", actor.name)
    };

    if let Some(overlay) = overlay.as_mut() {
        overlay.combat = Some(message);
    }
}
