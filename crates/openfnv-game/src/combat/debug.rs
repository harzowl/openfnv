//! Debug-only actor spawning.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use openfnv_engine::{CellOverlay, GamePhysics};
use tracing::warn;

use super::actor::{find_creature, ground_height, spawn_actor};
use crate::cell::{ModelSpawner, PluginLoadOrder};
use crate::movement::MovementConfig;
use crate::player::Player;

/// TEMPORARY: debug gecko spawn distance in game units. Remove it with the
/// debug scaffolding in #118.
const DEBUG_GECKO_SPAWN_DISTANCE: f32 = 150.0;

/// The standard gecko creature template in the base master.
const DEBUG_GECKO_EDITOR_ID: &str = "VCrTier2GeckoMedNR";

/// Spawn inputs used by the debug gecko key.
#[derive(SystemParam)]
pub(super) struct SpawnInput<'w, 's> {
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

/// Spawns the standard gecko in front of the player with `H`.
pub(super) fn spawn_debug_gecko(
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
