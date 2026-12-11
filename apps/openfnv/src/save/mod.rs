//! Own-format quicksave for the Goodsprings loop.
//!
//! The file is a small MessagePack payload with a magic and wire version. It is
//! a debug slice, not the final save model: the format is replaced when the full
//! save schema lands. Additive fields use serde defaults; breaking changes bump
//! the wire version.

use std::collections::BTreeMap;
use std::fs::File;
use std::io::Write;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use openfnv_engine::OpenFnvDataDirectory;
use openfnv_formats::FormId;
use openfnv_game::{
    ActiveAidEffects, CellCoord, CellReloadRequest, CellSpace, CellTarget, ContainerEntity,
    ContainerResetState, CurrentCell, DetachedContainer, Equipment, HostileActor, InventoryItem,
    InventoryKind, MapState, PendingActorStates, PickedUpItems, Player, PlayerAmmo, PlayerHealth,
    PlayerInventory, PluginLoadOrder, WeaponState, item_info,
};

mod codec;
mod state;

use state::{
    ClockSave, ContainerSave, DetachedContainerSave, EquipmentSave, HealthSave, SaveState,
    SavedItem,
};

/// Quick-save directory under the OpenFNV data directory.
const SAVE_DIRECTORY: &str = "saves";

/// Quick-save file name.
const SAVE_FILE: &str = "quicksave.ofsave";

/// The resources and queries touched by a quick save or load.
#[derive(SystemParam)]
struct SaveWorld<'w, 's> {
    /// The local player and its view transform.
    players: Query<'w, 's, (&'static mut Player, &'static mut Transform)>,

    /// The current cell target.
    target: ResMut<'w, CellTarget>,

    /// Player health.
    health: ResMut<'w, PlayerHealth>,

    /// Player inventory.
    inventory: ResMut<'w, PlayerInventory>,

    /// Equipped items.
    equipment: ResMut<'w, Equipment>,

    /// Equipped weapon magazine.
    ammo: ResMut<'w, PlayerAmmo>,

    /// Active timed aid effects.
    aid: ResMut<'w, ActiveAidEffects>,

    /// The validated load order, used to rebuild item metadata.
    order: Option<Res<'w, PluginLoadOrder>>,

    /// Live containers.
    containers: Query<'w, 's, &'static mut ContainerEntity>,

    /// Live placed actors.
    actors: Query<'w, 's, (&'static HostileActor, &'static Transform), Without<Player>>,

    /// Saved actor states waiting to apply.
    actor_states: ResMut<'w, PendingActorStates>,

    /// World item references the player has taken.
    picked_up: ResMut<'w, PickedUpItems>,

    /// Containers saved when their cell detached.
    reset: ResMut<'w, ContainerResetState>,

    /// Map seen grids and markers.
    map: ResMut<'w, MapState>,

    /// The currently loaded target cell.
    current: Res<'w, CurrentCell>,

    /// Game clock and weather.
    sky: ResMut<'w, openfnv_engine::SkyWeather>,

    /// Static physics for the player teleport.
    physics: ResMut<'w, openfnv_engine::GamePhysics>,

    /// Player movement config for the eye offset.
    movement: Res<'w, openfnv_game::MovementConfig>,

    /// Requests a cell reload for a save from another cell.
    reloads: MessageWriter<'w, CellReloadRequest>,

    /// The OpenFNV data directory.
    data: Option<Res<'w, OpenFnvDataDirectory>>,
}

/// Registers quick save and load input.
pub struct SavePlugin;

impl Plugin for SavePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, quick_save_or_load);
    }
}

/// Saves on `F6` and loads on `F9`.
fn quick_save_or_load(keys: Res<ButtonInput<KeyCode>>, mut world: SaveWorld) {
    if keys.just_pressed(KeyCode::F6) {
        save(&mut world);
    }

    if keys.just_pressed(KeyCode::F9) {
        load(&mut world);
    }
}

/// Writes the current loop state.
fn save(world: &mut SaveWorld) {
    persist_equipped_ammo(world);

    let Ok((player, _)) = world.players.single_mut() else {
        return;
    };
    let Some(path) = save_path(world.data.as_deref()) else {
        warn!("quicksave: no OpenFNV data directory");

        return;
    };

    let state = SaveState {
        position: player.position,
        yaw: player.yaw,
        pitch: player.pitch,
        health: HealthSave {
            current: world.health.current,
            max: world.health.max,
        },
        inventory: saved_items(&world.inventory.snapshot()),
        equipment: EquipmentSave {
            weapon: world.equipment.weapon,
            apparel: world.equipment.apparel,
        },
        ammo: *world.ammo,
        aid: world.aid.snapshot(),
        containers: capture_containers(&mut world.containers),
        detached: world.reset.snapshot().iter().map(saved_detached).collect(),
        clock: capture_clock(&world.sky),
        map: world.map.snapshot(),
        actors: world
            .actors
            .iter()
            .filter_map(|(actor, transform)| actor.snapshot(transform))
            .collect(),
        picked_up: world.picked_up.snapshot(),
        worldspace: world.target.worldspace.clone(),
        cell: world.target.cell.clone(),
        interior: matches!(world.current.space, Some(CellSpace::Interior)),
    };

    match codec::encode(&state).and_then(|bytes| write_atomic(&path, &bytes)) {
        Ok(()) => info!("quicksave written"),
        Err(error) => warn!("quicksave failed: {error:#}"),
    }
}

/// Loads the saved loop state and restores the player.
fn load(world: &mut SaveWorld) {
    let Some(path) = save_path(world.data.as_deref()) else {
        warn!("quickload: no OpenFNV data directory");

        return;
    };

    if !path.exists() {
        info!("quickload: no quicksave");

        return;
    }

    let state = match std::fs::read(&path)
        .with_context(|| "read quicksave")
        .and_then(|bytes| codec::decode(&bytes))
    {
        Ok(state) => state,
        Err(error) => {
            warn!("quickload failed: {error:#}");

            return;
        }
    };

    restore_state(world, &state);
    info!("quicksave loaded");
}

/// Applies the decoded loop state to the game.
fn restore_state(world: &mut SaveWorld, state: &SaveState) {
    let reload = needs_reload(world, state);

    *world.target = CellTarget {
        worldspace: state.worldspace.clone(),
        cell: state.cell.clone(),
    };
    world.health.current = state.health.current.min(state.health.max);
    world.health.max = state.health.max;
    world
        .inventory
        .restore(resolve_items(world.order.as_deref(), &state.inventory));
    world.equipment.weapon = state.equipment.weapon;
    world.equipment.apparel = state.equipment.apparel;
    *world.ammo = state.ammo;
    world.aid.restore(state.aid.clone());
    world.map.restore(state.map.clone());
    world.actor_states.states = state
        .actors
        .iter()
        .map(|actor| (actor.reference, *actor))
        .collect();
    world.picked_up.restore(state.picked_up.clone());

    let detached = state
        .detached
        .iter()
        .map(|container| resolve_detached(world.order.as_deref(), container))
        .collect();
    world.reset.restore(detached);
    restore_clock(&mut world.sky, &state.clock);
    apply_containers(world, &state.containers, state.clock.total_hours);
    place_player(world, state);

    if reload {
        world.reloads.write(CellReloadRequest {
            target: CellTarget {
                worldspace: state.worldspace.clone(),
                cell: state.cell.clone(),
            },
            position: state.position,
            yaw: state.yaw,
            pitch: state.pitch,
            interior: state.interior,
        });
    }
}

/// Returns whether the saved cell differs from the loaded target.
fn needs_reload(world: &SaveWorld, state: &SaveState) -> bool {
    let cell_changed = match (world.current.space, state.interior) {
        (Some(CellSpace::Interior), true) => world.target.cell != state.cell,
        (Some(CellSpace::Exterior { coord }), false) => {
            coord != CellCoord::from_world(state.position)
                || world.target.worldspace != state.worldspace
        }
        _ => true,
    };

    cell_changed || world.picked_up.snapshot() != state.picked_up
}

fn capture_containers(containers: &mut Query<&mut ContainerEntity>) -> Vec<ContainerSave> {
    containers
        .iter_mut()
        .map(|container| ContainerSave {
            reference: container.reference,
            items: saved_items(&container.items),
            looted: container.looted,
        })
        .collect()
}

fn capture_clock(sky: &openfnv_engine::SkyWeather) -> ClockSave {
    ClockSave {
        total_hours: sky.total_hours,
        hour: sky.hour,
        timescale: sky.timescale,
        label: sky.label.clone(),
        climate: sky.climate.clone(),
    }
}

fn restore_clock(sky: &mut openfnv_engine::SkyWeather, clock: &ClockSave) {
    sky.total_hours = clock.total_hours;
    sky.timescale = clock.timescale;
    sky.set_hour(clock.hour);
    sky.label.clone_from(&clock.label);
    sky.climate.clone_from(&clock.climate);
}

/// Applies live container state, keeping unloaded containers for their attach.
fn apply_containers(world: &mut SaveWorld, saved: &[ContainerSave], saved_at: f64) {
    let mut remaining: BTreeMap<FormId, (Vec<InventoryItem>, bool)> = saved
        .iter()
        .map(|container| {
            (
                container.reference,
                (
                    resolve_items(world.order.as_deref(), &container.items),
                    container.looted,
                ),
            )
        })
        .collect();

    for mut container in &mut world.containers {
        let Some((items, looted)) = remaining.remove(&container.reference) else {
            continue;
        };

        container.items = items;
        container.looted = looted;
    }

    for (reference, (items, looted)) in remaining {
        world.reset.save(reference, items, looted, saved_at, false);
    }
}

fn persist_equipped_ammo(world: &mut SaveWorld) {
    let Some(instance) = world.ammo.instance else {
        return;
    };
    let Some(item) = world.inventory.weapon_mut(instance) else {
        return;
    };
    let state = item.weapon.get_or_insert_with(WeaponState::default);
    state.ammo = world.ammo.ammo;
    state.magazine = world.ammo.magazine;
    state.capacity = world.ammo.capacity;
}

fn saved_item(item: &InventoryItem) -> SavedItem {
    SavedItem {
        item: item.item,
        count: item.count,
        instance: item.instance,
        weapon: item.weapon,
    }
}

fn saved_items(items: &[InventoryItem]) -> Vec<SavedItem> {
    items.iter().map(saved_item).collect()
}

fn saved_detached(container: &DetachedContainer) -> DetachedContainerSave {
    DetachedContainerSave {
        reference: container.reference,
        items: saved_items(&container.items),
        looted: container.looted,
        detached_at: container.detached_at,
        never_reset: container.never_reset,
    }
}

fn resolve_item(order: Option<&PluginLoadOrder>, saved: SavedItem) -> InventoryItem {
    let info = order.and_then(|order| {
        let plugin = order.order.plugins().first()?;

        Some(item_info(order.order.as_ref(), plugin, saved.item))
    });
    let (label, mut kind, weight) = info.map_or_else(
        || {
            (
                format!("item {:08x}", saved.item.raw()),
                InventoryKind::Other,
                0.0,
            )
        },
        |info| (info.label, info.kind, info.weight),
    );

    if saved.instance.is_some() || saved.weapon.is_some() {
        kind = InventoryKind::Weapon;
    }

    InventoryItem {
        item: saved.item,
        label,
        count: saved.count,
        kind,
        weight,
        instance: saved.instance,
        weapon: saved.weapon,
    }
}

/// Rebuilds runtime stacks from their saved identities and counts.
fn resolve_items(order: Option<&PluginLoadOrder>, items: &[SavedItem]) -> Vec<InventoryItem> {
    items
        .iter()
        .cloned()
        .map(|item| resolve_item(order, item))
        .collect()
}

/// Rebuilds one detached container from its saved form.
fn resolve_detached(
    order: Option<&PluginLoadOrder>,
    saved: &DetachedContainerSave,
) -> DetachedContainer {
    DetachedContainer {
        reference: saved.reference,
        items: resolve_items(order, &saved.items),
        looted: saved.looted,
        detached_at: saved.detached_at,
        never_reset: saved.never_reset,
    }
}

/// Places the player at the saved pose.
fn place_player(world: &mut SaveWorld, state: &SaveState) {
    let Ok((mut player, mut transform)) = world.players.single_mut() else {
        return;
    };

    player.position = state.position;
    player.yaw = state.yaw;
    player.pitch = state.pitch;
    player.vertical_velocity = 0.0;
    player.grounded = false;
    world
        .physics
        .teleport_character(player.body, player.collider, state.position);
    transform.translation = state.position + Vec3::Y * world.movement.eye_offset();
    transform.rotation = Quat::from_rotation_y(state.yaw) * Quat::from_rotation_x(state.pitch);
}

/// Returns the quick-save path under the OpenFNV data directory.
fn save_path(data: Option<&OpenFnvDataDirectory>) -> Option<PathBuf> {
    data.map(|data| data.path.join(SAVE_DIRECTORY).join(SAVE_FILE))
}

/// Writes bytes through a temporary file and renames it into place.
fn write_atomic(path: &Path, bytes: &[u8]) -> Result<()> {
    let directory = path.parent().context("save path has no parent")?;
    std::fs::create_dir_all(directory).with_context(|| "create save directory")?;

    let temporary = path.with_extension("tmp");

    {
        let mut file = File::create(&temporary).with_context(|| "create temporary save")?;
        file.write_all(bytes)
            .with_context(|| "write temporary save")?;
        file.sync_all().with_context(|| "flush temporary save")?;
    }

    std::fs::rename(&temporary, path).with_context(|| "replace save")?;

    Ok(())
}

#[cfg(test)]
mod test_support {
    use openfnv_formats::FormId;
    use openfnv_game::{InventoryItem, InventoryKind};

    /// Builds one test item stack.
    pub(super) fn item(id: u32, label: &str) -> InventoryItem {
        InventoryItem {
            item: FormId::from_raw(id),
            label: label.to_string(),
            count: 2,
            kind: InventoryKind::Aid,
            weight: 0.0,
            instance: None,
            weapon: None,
        }
    }
}

#[cfg(test)]
mod tests;
