//! The first hostile actor, weapon attack and damage slice.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use openfnv_engine::{
    CellOverlay, CharacterCollider, DamageNumbers, DamagePopup, FirstPersonCamera, GamePhysics,
};
use openfnv_formats::FormId;
use openfnv_formats::esm::{Record, Weapon};
use tracing::warn;

use crate::PlayerSet;
use crate::cell::{ModelSpawner, PluginLoadOrder, resolve_record};
use crate::containers::PlayerInventory;
use crate::inventory::{Equipment, PlayerHealth};
use crate::movement::MovementConfig;
use crate::player::Player;
use crate::raycast::{first_person_view, ray_sphere};
use crate::{ActorAnchor, ActorSnapshot, PendingActorStates};

mod actor;
mod ammo;
mod damage;
mod debug;
mod difficulty;
mod hud;
mod melee;
mod viewmodel;

pub use actor::HostileActor;
use actor::attach_actor;
pub use ammo::PlayerAmmo;
use damage::{DamageFactors, PlayerStats, ammo_modifiers, init_player_stats, weapon_damage};
pub use difficulty::Difficulty;

/// Query for live hostile actors that can be hit.
pub(super) type ActorQuery<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static mut HostileActor,
        &'static GlobalTransform,
        &'static mut Visibility,
    ),
>;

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
    health: ResMut<'w, PlayerHealth>,

    /// Player combat skills.
    stats: Res<'w, PlayerStats>,

    /// Difficulty multipliers.
    difficulty: Res<'w, Difficulty>,

    /// Equipped weapon magazine.
    ammo: ResMut<'w, PlayerAmmo>,

    /// Player inventory, used to reload an empty weapon.
    inventory: ResMut<'w, PlayerInventory>,

    /// Static physics used for line of sight.
    physics: Res<'w, GamePhysics>,
}

/// Registers debug spawning, weapon attacks and hostile movement.
pub struct CombatPlugin;

impl Plugin for CombatPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PendingActorStates>()
            .init_resource::<PlayerStats>()
            .init_resource::<PlayerAmmo>()
            .init_resource::<Difficulty>()
            .add_systems(
                Update,
                (
                    init_player_stats,
                    ammo::sync_weapon_ammo,
                    ammo::reload,
                    ammo::swap,
                    spawn_placed_actors,
                    restore_actor_states,
                    debug::spawn_debug_gecko,
                    player_attack,
                    melee::gecko_ai,
                    hud::update_player_hud,
                    hud::update_actor_hud,
                    viewmodel::sync_viewmodel,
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

/// Fires the equipped weapon at the nearest hostile actor.
fn player_attack(
    mut input: WeaponInput,
    players: Query<&Player>,
    cameras: Query<&GlobalTransform, With<FirstPersonCamera>>,
    mut actors: ActorQuery,
    mut numbers: Option<ResMut<DamageNumbers>>,
    mut overlay: Option<ResMut<CellOverlay>>,
) {
    let Some(keys) = input.keys.as_deref() else {
        return;
    };

    if !keys.just_pressed(MouseButton::Left) || input.health.is_dead() {
        return;
    }

    let Some(weapon) = equipped_weapon(input.order.as_deref(), &input.equipment, &input.inventory)
        .filter(|weapon| weapon.base_damage > 0)
    else {
        return;
    };
    let Some(max_range) = weapon.max_range else {
        return;
    };

    if input.ammo.magazine == 0 {
        auto_reload_weapon(&mut input);

        if input.ammo.magazine == 0 {
            combat_notice(&mut overlay, "Reload");

            return;
        }
    }

    spend_shot(&mut input, weapon.health as f32);

    let Some(entity) = aimed_target(&cameras, &players, &input.physics, max_range, &mut actors)
    else {
        combat_notice(&mut overlay, "Miss");
        auto_reload_weapon(&mut input);

        return;
    };

    let factors = damage_factors(&input);

    hit_target(
        entity,
        &weapon,
        *input.stats,
        factors,
        &mut actors,
        numbers.as_deref_mut(),
        &mut overlay,
    );
    auto_reload_weapon(&mut input);
}

/// Spends one round and applies the per-shot condition loss.
fn spend_shot(input: &mut WeaponInput, maximum_health: f32) {
    input.ammo.magazine -= 1;
    degrade_weapon_condition(&mut input.inventory, input.equipment.weapon, maximum_health);
}

/// Loses the documented item-health amount from one shot.
fn degrade_weapon_condition(
    inventory: &mut PlayerInventory,
    instance: Option<u64>,
    maximum_health: f32,
) {
    if maximum_health <= 0.0 {
        return;
    }

    let Some(instance) = instance else {
        return;
    };
    let Some(item) = inventory.weapon_mut(instance) else {
        return;
    };
    let Some(state) = item.weapon.as_mut() else {
        return;
    };

    // fDamageToWeaponValue: 0.2 item health per shot. AMEF condition effects
    // remain in #423.
    state.condition = (state.condition - 0.2 / maximum_health).max(0.0);
}

/// Collects the condition, difficulty and ammo factors.
fn damage_factors(input: &WeaponInput) -> DamageFactors {
    DamageFactors {
        condition: equipped_condition(&input.equipment, &input.inventory),
        difficulty: input.difficulty.player_damage(),
        ammo: ammo_modifiers(input.order.as_deref(), input.ammo.ammo),
    }
}

/// Returns the equipped weapon's condition.
fn equipped_condition(equipment: &Equipment, inventory: &PlayerInventory) -> f32 {
    equipment
        .weapon
        .and_then(|instance| inventory.weapon(instance))
        .and_then(|item| item.weapon.as_ref())
        .map_or(1.0, |state| state.condition)
}

/// Returns the actor under the first-person crosshair.
fn aimed_target(
    cameras: &Query<&GlobalTransform, With<FirstPersonCamera>>,
    players: &Query<&Player>,
    physics: &GamePhysics,
    max_range: f32,
    actors: &mut ActorQuery,
) -> Option<Entity> {
    let (origin, direction, exclude) = first_person_view(cameras, players)?;

    find_target(origin, direction, max_range, physics, exclude, actors)
}

/// Reloads the equipped weapon when its magazine is empty.
fn auto_reload_weapon(input: &mut WeaponInput) {
    if input.ammo.magazine > 0 {
        return;
    }

    let Some(order) = input.order.as_deref() else {
        return;
    };

    let _ = ammo::reload_magazine(order, &mut input.ammo, &mut input.inventory);
}

/// Writes the last combat message to the debug overlay.
fn combat_notice(overlay: &mut Option<ResMut<CellOverlay>>, message: &str) {
    if let Some(overlay) = overlay.as_mut() {
        overlay.combat = Some(message.to_string());
    }
}

/// Applies one weapon hit with the target's armour.
fn hit_target(
    entity: Entity,
    weapon: &Weapon,
    stats: PlayerStats,
    factors: DamageFactors,
    actors: &mut ActorQuery,
    numbers: Option<&mut DamageNumbers>,
    overlay: &mut Option<ResMut<CellOverlay>>,
) {
    let (damage_threshold, damage_resistance) =
        actors.get(entity).map_or((0.0, 0.0), |(_, actor, _, _)| {
            (actor.damage_threshold, actor.damage_resistance)
        });
    let damage = weapon_damage(weapon, stats, factors, damage_threshold, damage_resistance);

    apply_weapon_hit(entity, damage, actors, numbers, overlay);
}

/// Resolves the equipped weapon base record.
pub(super) fn equipped_weapon(
    order: Option<&PluginLoadOrder>,
    equipment: &Equipment,
    inventory: &PlayerInventory,
) -> Option<Weapon> {
    let instance = equipment.weapon?;
    let item = inventory.weapon(instance)?;

    resolve_weapon(order?, item.item)
}

/// Resolves one weapon base by FormID.
pub(super) fn resolve_weapon(order: &PluginLoadOrder, id: FormId) -> Option<Weapon> {
    let plugin = order.order.plugins().first()?;
    let (weapon_plugin, local) = resolve_record(order.order.as_ref(), plugin, id)?;

    match weapon_plugin.record(local).ok().flatten()? {
        Record::Weapon { weapon } => Some(weapon),
        _ => None,
    }
}

/// Finds the nearest actor hit by the camera ray with clear line of sight.
pub(super) fn find_target(
    origin: Vec3,
    direction: Vec3,
    max_range: f32,
    physics: &GamePhysics,
    exclude: Option<CharacterCollider>,
    actors: &mut ActorQuery,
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
    actors: &mut ActorQuery,
    numbers: Option<&mut DamageNumbers>,
    overlay: &mut Option<ResMut<CellOverlay>>,
) {
    let Ok((_, mut actor, transform, mut visibility)) = actors.get_mut(entity) else {
        return;
    };

    if let Some(numbers) = numbers {
        numbers.pending.push(DamagePopup {
            world: transform.transform_point(actor.hit_center),
            amount: damage,
        });
    }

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
mod tests;
