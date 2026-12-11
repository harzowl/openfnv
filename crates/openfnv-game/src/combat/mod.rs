//! The first hostile actor, weapon attack and damage slice.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use openfnv_engine::{CellOverlay, CharacterCollider, FirstPersonCamera, GamePhysics};
use openfnv_formats::esm::{Record, Weapon};
use tracing::warn;

use crate::PlayerSet;
use crate::cell::{ModelSpawner, PluginLoadOrder, resolve_record};
use crate::inventory::{Equipment, PlayerHealth};
use crate::movement::MovementConfig;
use crate::player::Player;
use crate::raycast::{camera_ray, ray_sphere};
use crate::{ActorAnchor, ActorSnapshot, PendingActorStates};

mod actor;

pub use actor::HostileActor;
use actor::{attach_actor, face, find_creature, ground_height, spawn_actor};

/// TEMPORARY: assumed gecko attack interval in seconds. Replace it with the
/// attack animation timing in #373.
const GECKO_ATTACK_INTERVAL: f32 = 1.0;

/// TEMPORARY: debug gecko spawn distance in game units. Remove it with the
/// debug scaffolding in #118.
const DEBUG_GECKO_SPAWN_DISTANCE: f32 = 150.0;

/// TEMPORARY: distance at which placed actors start pursuing. Replace it with
/// package and detection state in #373.
const ACTOR_ACTIVATION_RANGE: f32 = 2_000.0;

/// The standard gecko creature template in the base master.
const DEBUG_GECKO_EDITOR_ID: &str = "VCrTier2GeckoMedNR";

/// Spawn inputs used by the debug gecko key.
#[derive(SystemParam)]
struct SpawnInput<'w, 's> {
    /// Keyboard state.
    keys: Option<Res<'w, ButtonInput<KeyCode>>>,

    /// The validated load order.
    order: Option<Res<'w, PluginLoadOrder>>,

    /// Static physics used to find the ground.
    physics: Res<'w, GamePhysics>,

    /// Player movement values.
    movement: Res<'w, MovementConfig>,

    /// The local player.
    players: Query<'w, 's, &'static Player>,
}

/// Attack inputs used by the player weapon system.
#[derive(SystemParam)]
struct WeaponInput<'w> {
    /// Mouse state.
    keys: Option<Res<'w, ButtonInput<MouseButton>>>,

    /// The validated load order.
    order: Option<Res<'w, PluginLoadOrder>>,

    /// Equipped items.
    equipment: Res<'w, Equipment>,

    /// Player health.
    health: Res<'w, PlayerHealth>,

    /// Static physics used for line of sight.
    physics: Res<'w, GamePhysics>,
}

/// Registers debug spawning, weapon attacks and hostile movement.
pub struct CombatPlugin;

impl Plugin for CombatPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PendingActorStates>().add_systems(
            Update,
            (
                spawn_placed_actors,
                restore_actor_states,
                spawn_debug_gecko,
                player_attack,
                gecko_ai,
            )
                .chain()
                .after(PlayerSet::Camera),
        );
    }
}

/// Attaches combat state to placed creature anchors added by the cell loader.
fn spawn_placed_actors(
    mut commands: Commands,
    mut spawner: ModelSpawner,
    movement: Res<MovementConfig>,
    mut anchors: Query<(Entity, &ActorAnchor, &mut Transform), Added<ActorAnchor>>,
) {
    for (entity, anchor, mut transform) in &mut anchors {
        if !attach_actor(
            &mut commands,
            &mut spawner,
            &anchor.creature,
            &movement,
            entity,
            anchor.reference,
            &mut transform,
        ) {
            warn!(reference = ?anchor.reference, "placed actor could not be attached");
        }

        commands.entity(entity).remove::<ActorAnchor>();
    }
}

/// Applies saved actor states as their actors attach or as they load in place.
fn restore_actor_states(
    mut pending: ResMut<PendingActorStates>,
    mut actors: Query<(&mut HostileActor, &mut Transform, &mut Visibility)>,
) {
    if pending.states.is_empty() {
        return;
    }

    for (mut actor, mut transform, mut visibility) in &mut actors {
        let Some(reference) = actor.reference else {
            continue;
        };
        let Some(state) = pending.states.remove(&reference) else {
            continue;
        };

        apply_actor_state(&mut actor, &mut transform, &mut visibility, state);
    }
}

/// Applies one saved actor state to its entity.
fn apply_actor_state(
    actor: &mut HostileActor,
    transform: &mut Transform,
    visibility: &mut Visibility,
    state: ActorSnapshot,
) {
    actor.health = state.health;
    actor.max_health = state.max_health;
    actor.dead = state.dead;
    transform.translation = state.position;
    transform.rotation = Quat::from_rotation_y(state.yaw);
    *visibility = if state.dead {
        Visibility::Hidden
    } else {
        Visibility::Inherited
    };
}

/// Spawns the standard gecko in front of the player with `H`.
fn spawn_debug_gecko(
    mut commands: Commands,
    input: SpawnInput,
    mut spawner: ModelSpawner,
    mut overlay: Option<ResMut<CellOverlay>>,
) {
    let Some(keys) = input.keys.as_deref() else {
        return;
    };

    if !keys.just_pressed(KeyCode::KeyH) {
        return;
    }

    let Some(order) = input.order.as_deref() else {
        return;
    };
    let Some(plugin) = order.order.plugins().first() else {
        return;
    };
    let Some(creature) = find_creature(plugin, DEBUG_GECKO_EDITOR_ID) else {
        warn!(editor_id = DEBUG_GECKO_EDITOR_ID, "debug gecko is missing");

        return;
    };
    let Ok(player) = input.players.single() else {
        return;
    };

    let forward = Vec3::new(-player.yaw.sin(), 0.0, -player.yaw.cos());
    let target = player.position + forward * DEBUG_GECKO_SPAWN_DISTANCE;
    let feet =
        target - Vec3::Y * (input.movement.capsule_radius + input.movement.capsule_half_height);
    let ground = ground_height(&input.physics, feet);
    let Some(name) = spawn_actor(
        &mut commands,
        &mut spawner,
        &creature,
        &input.movement,
        ground,
        player.yaw + std::f32::consts::PI,
    ) else {
        return;
    };

    if let Some(overlay) = overlay.as_mut() {
        overlay.combat = Some(format!("Spawned {name}"));
    }
}

/// Moves hostile actors toward the player and applies their melee damage.
fn gecko_ai(
    time: Res<Time>,
    physics: Res<GamePhysics>,
    movement: Res<MovementConfig>,
    mut health: ResMut<PlayerHealth>,
    mut overlay: Option<ResMut<CellOverlay>>,
    players: Query<&Player>,
    mut actors: Query<(&mut HostileActor, &mut Transform)>,
) {
    if health.is_dead() {
        return;
    }

    let Ok(player) = players.single() else {
        return;
    };
    let delta = time.delta_secs();

    for (mut actor, mut transform) in &mut actors {
        if actor.dead {
            continue;
        }

        actor.attack_cooldown = (actor.attack_cooldown - delta).max(0.0);

        let offset = player.position - transform.translation;
        let horizontal = Vec3::new(offset.x, 0.0, offset.z);
        let distance = horizontal.length();
        // The record's reach starts at the actor origin. Add the target capsule
        // radius so the hit lands on the body surface rather than its centre.
        let attack_distance = actor.attack_reach + movement.capsule_radius;

        if distance > ACTOR_ACTIVATION_RANGE {
            continue;
        }

        if distance <= attack_distance {
            face(&mut transform, horizontal);

            if actor.attack_cooldown <= 0.0 {
                apply_melee(&mut actor, &mut health, &mut overlay);
            }

            continue;
        }

        let direction = horizontal.normalize_or_zero();
        let step = (actor.speed * delta).min(distance - attack_distance);
        let next = transform.translation + direction * step;
        let ground = ground_height(&physics, next);
        transform.translation = Vec3::new(next.x, ground.y, next.z);
        face(&mut transform, direction);
    }
}

/// Applies one melee hit and starts the cooldown.
fn apply_melee(
    actor: &mut HostileActor,
    health: &mut PlayerHealth,
    overlay: &mut Option<ResMut<CellOverlay>>,
) {
    let removed = health.apply_damage(actor.damage);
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

/// Fires the equipped weapon at the nearest hostile actor.
fn player_attack(
    input: WeaponInput,
    players: Query<&Player>,
    cameras: Query<&GlobalTransform, With<FirstPersonCamera>>,
    mut actors: Query<(Entity, &mut HostileActor, &GlobalTransform, &mut Visibility)>,
    mut overlay: Option<ResMut<CellOverlay>>,
) {
    let Some(keys) = input.keys.as_deref() else {
        return;
    };

    if !keys.just_pressed(MouseButton::Left) || input.health.is_dead() {
        return;
    }

    // TEMPORARY: base `WEAP.DATA` damage only. Skill, condition, perks,
    // armour and difficulty are #375.
    let Some(weapon) = equipped_weapon(input.order.as_deref(), &input.equipment) else {
        return;
    };
    let Some(max_range) = weapon.max_range else {
        return;
    };

    if weapon.base_damage <= 0 {
        return;
    }

    let Ok(camera) = cameras.single() else {
        return;
    };
    let (origin, direction) = camera_ray(camera);
    let exclude = players.single().ok().map(|player| player.collider);
    let Some(entity) = find_target(
        origin,
        direction,
        max_range,
        &input.physics,
        exclude,
        &mut actors,
    ) else {
        if let Some(overlay) = overlay.as_mut() {
            overlay.combat = Some("Miss".to_string());
        }

        return;
    };

    apply_weapon_hit(
        entity,
        f32::from(weapon.base_damage),
        &mut actors,
        &mut overlay,
    );
}

/// Resolves the equipped weapon base record.
fn equipped_weapon(order: Option<&PluginLoadOrder>, equipment: &Equipment) -> Option<Weapon> {
    let weapon_id = equipment.weapon?;
    let order = order?;
    let plugin = order.order.plugins().first()?;
    let (weapon_plugin, local) = resolve_record(order.order.as_ref(), plugin, weapon_id)?;

    match weapon_plugin.record(local).ok().flatten()? {
        Record::Weapon { weapon } => Some(weapon),
        _ => None,
    }
}

/// Finds the nearest actor hit by the camera ray with clear line of sight.
fn find_target(
    origin: Vec3,
    direction: Vec3,
    max_range: f32,
    physics: &GamePhysics,
    exclude: Option<CharacterCollider>,
    actors: &mut Query<(Entity, &mut HostileActor, &GlobalTransform, &mut Visibility)>,
) -> Option<Entity> {
    let mut nearest: Option<(Entity, f32)> = None;

    for (entity, actor, transform, _) in actors.iter_mut() {
        if actor.dead {
            continue;
        }

        let centre = transform.transform_point(actor.hit_center);
        let radius = actor.hit_radius * transform.scale().max_element();
        let Some(distance) = ray_sphere(origin, direction, centre, radius) else {
            continue;
        };

        if distance > max_range || nearest.is_some_and(|(_, best)| distance >= best) {
            continue;
        }

        if physics
            .cast_ray(origin, direction, distance, exclude)
            .is_some()
        {
            continue;
        }

        nearest = Some((entity, distance));
    }

    nearest.map(|(entity, _)| entity)
}

/// Applies weapon damage to one actor and handles death.
fn apply_weapon_hit(
    entity: Entity,
    damage: f32,
    actors: &mut Query<(Entity, &mut HostileActor, &GlobalTransform, &mut Visibility)>,
    overlay: &mut Option<ResMut<CellOverlay>>,
) {
    let Ok((_, mut actor, _, mut visibility)) = actors.get_mut(entity) else {
        return;
    };

    actor.health = (actor.health - damage).max(0.0);

    let message = if actor.health <= 0.0 {
        // TEMPORARY: no death animation or ragdoll yet. Hide the corpse in
        // the first slice; the death path is #373.
        actor.dead = true;
        *visibility = Visibility::Hidden;
        format!("{} killed", actor.name)
    } else {
        format!(
            "Hit {} for {damage:.0} ({:.0}/{:.0})",
            actor.name, actor.health, actor.max_health
        )
    };

    if let Some(overlay) = overlay.as_mut() {
        overlay.combat = Some(message);
    }
}

#[cfg(test)]
mod tests {
    use openfnv_formats::FormId;

    use super::*;

    fn actor() -> HostileActor {
        HostileActor {
            reference: Some(FormId::from_raw(7)),
            name: "Gecko".to_string(),
            health: 20.0,
            max_health: 20.0,
            damage: 15.0,
            attack_reach: 35.0,
            speed: 77.0,
            attack_cooldown: 0.0,
            hit_center: Vec3::new(0.0, 40.0, 0.0),
            hit_radius: 72.0,
            dead: false,
        }
    }

    #[test]
    fn saved_actor_state_restores_pose_health_and_death() {
        let mut actor = actor();
        let mut transform = Transform::default();
        let mut visibility = Visibility::Inherited;
        let state = ActorSnapshot {
            reference: FormId::from_raw(7),
            position: Vec3::new(1.0, 2.0, 3.0),
            yaw: 0.75,
            health: 4.0,
            max_health: 20.0,
            dead: true,
        };

        apply_actor_state(&mut actor, &mut transform, &mut visibility, state);

        assert_eq!(actor.health, 4.0);
        assert!(actor.dead);
        assert_eq!(transform.translation, Vec3::new(1.0, 2.0, 3.0));
        assert_eq!(visibility, Visibility::Hidden);
    }
}
