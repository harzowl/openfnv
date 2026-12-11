//! Writes the always-on HUD state read by the render shell.

use bevy::prelude::*;
use openfnv_engine::{ActorHud, FirstPersonCamera, GamePhysics, HudOverlay};

use super::ammo::PlayerAmmo;
use super::{ActorQuery, equipped_weapon, find_target};
use crate::cell::{PluginLoadOrder, resolve_record};
use crate::containers::PlayerInventory;
use crate::inventory::{Equipment, PlayerHealth};
use crate::player::Player;
use crate::raycast::first_person_view;
use openfnv_formats::esm::{Record, Signature};

/// TEMPORARY: maximum distance an actor health bar is shown. Source the
/// original's detection and HUD range with #373.
const ACTOR_HUD_RANGE: f32 = 5_000.0;

/// Updates player health, equipped weapon and ammo.
pub(super) fn update_player_hud(
    order: Option<Res<PluginLoadOrder>>,
    equipment: Res<Equipment>,
    health: Res<PlayerHealth>,
    ammo: Res<PlayerAmmo>,
    inventory: Res<PlayerInventory>,
    mut hud: Option<ResMut<HudOverlay>>,
) {
    let Some(hud) = hud.as_mut() else {
        return;
    };

    hud.health = health.current;
    hud.max_health = health.max;
    hud.magazine = ammo.magazine;
    hud.reserve = ammo
        .ammo
        .map_or(0, |item| inventory.count_of(item).max(0) as u32);
    hud.ammo_label = ammo_label(order.as_deref(), &ammo);
    hud.weapon = equipped_weapon(order.as_deref(), &equipment, &inventory).map(|weapon| {
        weapon
            .full_name
            .as_ref()
            .or(weapon.editor_id.as_ref())
            .map_or_else(|| "Weapon".to_string(), |name| name.as_str().to_string())
    });
}

/// Returns the equipped weapon's ammo-type abbreviation.
fn ammo_label(order: Option<&PluginLoadOrder>, ammo: &PlayerAmmo) -> Option<String> {
    let ammo_id = ammo.ammo?;
    let order = order?;
    let plugin = order.order.plugins().first()?;
    let (ammo_plugin, local) = resolve_record(order.order.as_ref(), plugin, ammo_id)?;

    match ammo_plugin.record(local).ok().flatten()? {
        Record::Model { model_record } if model_record.signature == Signature::AMMO => model_record
            .abbreviation
            .as_ref()
            .map(|label| label.as_str().to_string()),
        _ => None,
    }
}

/// Updates the actor panel target.
pub(super) fn update_actor_hud(
    players: Query<&Player>,
    cameras: Query<&GlobalTransform, With<FirstPersonCamera>>,
    physics: Res<GamePhysics>,
    mut actors: ActorQuery,
    mut hud: Option<ResMut<HudOverlay>>,
) {
    let Some(hud) = hud.as_mut() else {
        return;
    };

    hud.actor = aimed_actor(&players, &cameras, &physics, &mut actors);
}

/// Returns the actor under the crosshair for the actor panel.
fn aimed_actor(
    players: &Query<&Player>,
    cameras: &Query<&GlobalTransform, With<FirstPersonCamera>>,
    physics: &GamePhysics,
    actors: &mut ActorQuery,
) -> Option<ActorHud> {
    let (origin, direction, exclude) = first_person_view(cameras, players)?;
    let entity = find_target(origin, direction, ACTOR_HUD_RANGE, physics, exclude, actors)?;
    let (_, actor, transform, _) = actors.get(entity).ok()?;

    Some(ActorHud {
        name: actor.name.clone(),
        health: actor.health,
        max_health: actor.max_health,
        world: transform.transform_point(actor.hit_center),
        radius: actor.hit_radius * transform.scale().max_element(),
    })
}
