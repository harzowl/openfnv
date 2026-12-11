//! Equipped-weapon magazine and reload state.

use bevy::prelude::*;
use openfnv_engine::CellOverlay;
use openfnv_formats::FormId;
use openfnv_formats::esm::{Record, Signature};
use serde::{Deserialize, Serialize};

use super::resolve_weapon;
use crate::cell::{PluginLoadOrder, item_info, resolve_record};
use crate::containers::{InventoryItem, PlayerInventory, WeaponState};
use crate::inventory::Equipment;

/// Current magazine state for the equipped weapon.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, Resource)]
pub struct PlayerAmmo {
    /// Equipped weapon instance.
    pub instance: Option<u64>,

    /// Equipped weapon base.
    pub weapon: Option<FormId>,

    /// Selected ammo base.
    pub ammo: Option<FormId>,

    /// Rounds in the magazine.
    pub magazine: u32,

    /// Magazine capacity.
    pub capacity: u32,
}

/// Refreshes magazine state when the equipped weapon changes.
///
/// The original reloads a weapon when it is equipped, drawing the rounds from
/// the carried ammunition. The rounds left in the previous weapon return to
/// the carried pool first, so switching does not create or destroy ammo.
pub(super) fn sync_weapon_ammo(
    order: Option<Res<PluginLoadOrder>>,
    equipment: Res<Equipment>,
    mut inventory: ResMut<PlayerInventory>,
    mut ammo: ResMut<PlayerAmmo>,
) {
    if ammo.instance == equipment.weapon {
        return;
    }

    let Some(order) = order else {
        return;
    };

    if let Some(instance) = ammo.instance {
        persist_ammo(&mut inventory, &ammo);

        if let Some(item) = inventory.weapon_mut(instance)
            && let Some(state) = item.weapon.as_mut()
        {
            state.magazine = 0;
        }
    }

    unload_magazine(&order, *ammo, &mut inventory);
    *ammo = PlayerAmmo::default();

    let Some(instance) = equipment.weapon else {
        return;
    };
    let Some(item) = inventory.weapon(instance) else {
        return;
    };
    let weapon_id = item.item;

    if let Some(mut loaded) = load_magazine(&order, weapon_id, &mut inventory) {
        loaded.instance = Some(instance);
        persist_ammo(&mut inventory, &loaded);
        *ammo = loaded;
    }
}

/// Copies the live magazine into its inventory weapon instance.
pub(super) fn persist_ammo(inventory: &mut PlayerInventory, ammo: &PlayerAmmo) {
    let Some(instance) = ammo.instance else {
        return;
    };
    let Some(item) = inventory.weapon_mut(instance) else {
        return;
    };
    let state = item.weapon.get_or_insert_with(WeaponState::default);
    state.ammo = ammo.ammo;
    state.magazine = ammo.magazine;
    state.capacity = ammo.capacity;
}

/// Swaps the loaded ammo type with the `2` hotkey.
pub(super) fn swap(
    keys: Option<Res<ButtonInput<KeyCode>>>,
    order: Option<Res<PluginLoadOrder>>,
    mut ammo: ResMut<PlayerAmmo>,
    mut overlay: Option<ResMut<CellOverlay>>,
    mut inventory: ResMut<PlayerInventory>,
) {
    let Some(keys) = keys else {
        return;
    };

    if !keys.just_pressed(KeyCode::Digit2) && !keys.just_pressed(KeyCode::Numpad2) {
        return;
    }

    let Some(order) = order else {
        return;
    };

    let notice = swap_ammo(&order, &mut ammo, &mut inventory);

    if let Some(overlay) = overlay.as_mut() {
        overlay.loot = Some(notice);
    }
}

/// Refills the magazine from ammo in the player inventory with `R`.
pub(super) fn reload(
    keys: Option<Res<ButtonInput<KeyCode>>>,
    order: Option<Res<PluginLoadOrder>>,
    mut ammo: ResMut<PlayerAmmo>,
    mut inventory: ResMut<PlayerInventory>,
    mut overlay: Option<ResMut<CellOverlay>>,
) {
    let Some(keys) = keys else {
        return;
    };

    if !keys.just_pressed(KeyCode::KeyR) {
        return;
    }

    let notice = order.as_deref().map_or_else(
        || "No weapon ammo".to_string(),
        |order| reload_magazine(order, &mut ammo, &mut inventory),
    );

    if let Some(overlay) = overlay.as_mut() {
        overlay.loot = Some(notice);
    }
}

/// Cycles to the next carried ammo type and reloads the weapon.
fn swap_ammo(
    order: &PluginLoadOrder,
    ammo: &mut PlayerAmmo,
    inventory: &mut PlayerInventory,
) -> String {
    let Some(weapon_id) = ammo.weapon else {
        return "No weapon".to_string();
    };
    let candidates = resolve_weapon(order, weapon_id)
        .map_or_else(Vec::new, |weapon| ammo_candidates(order, weapon.ammo));
    let Some(next) = next_ammo(&candidates, ammo.ammo, inventory) else {
        return "No other ammo".to_string();
    };

    if Some(next) == ammo.ammo {
        return "No other ammo".to_string();
    }

    unload_magazine(order, *ammo, inventory);
    ammo.magazine = 0;
    ammo.ammo = Some(next);

    reload_magazine(order, ammo, inventory)
}

/// Returns the next carried ammo type after the current one.
fn next_ammo(
    candidates: &[FormId],
    current: Option<FormId>,
    inventory: &PlayerInventory,
) -> Option<FormId> {
    let start = current
        .and_then(|current| {
            candidates
                .iter()
                .position(|candidate| *candidate == current)
        })
        .map_or(0, |index| (index + 1) % candidates.len().max(1));

    (0..candidates.len())
        .map(|offset| candidates[(start + offset) % candidates.len()])
        .find(|candidate| inventory.count_of(*candidate) > 0)
}

/// Returns a weapon's loaded rounds to the carried ammunition.
fn unload_magazine(order: &PluginLoadOrder, ammo: PlayerAmmo, inventory: &mut PlayerInventory) {
    let (Some(ammo_type), rounds) = (ammo.ammo, ammo.magazine) else {
        return;
    };

    if rounds == 0 {
        return;
    }

    let Some(plugin) = order.order.plugins().first() else {
        return;
    };
    let info = item_info(order.order.as_ref(), plugin, ammo_type);

    inventory.add(InventoryItem {
        item: ammo_type,
        label: info.label,
        count: rounds as i32,
        kind: info.kind,
        weight: info.weight,
        instance: None,
        weapon: None,
    });
}

/// Builds a magazine from a weapon record, drawing rounds from the inventory.
fn load_magazine(
    order: &PluginLoadOrder,
    weapon_id: FormId,
    inventory: &mut PlayerInventory,
) -> Option<PlayerAmmo> {
    let weapon = resolve_weapon(order, weapon_id)?;
    let candidates = ammo_candidates(order, weapon.ammo);
    let ammo = select_ammo(&candidates, inventory);
    let capacity = u32::from(weapon.clip_size);
    let magazine = fill_magazine(ammo, capacity, inventory);

    Some(PlayerAmmo {
        instance: None,
        weapon: Some(weapon_id),
        ammo,
        magazine,
        capacity,
    })
}

/// Refills the current weapon's magazine.
pub(super) fn reload_magazine(
    order: &PluginLoadOrder,
    ammo: &mut PlayerAmmo,
    inventory: &mut PlayerInventory,
) -> String {
    let candidates = ammo
        .weapon
        .and_then(|weapon_id| resolve_weapon(order, weapon_id))
        .map_or_else(Vec::new, |weapon| ammo_candidates(order, weapon.ammo));
    let selected = ammo
        .ammo
        .filter(|ammo_type| inventory.count_of(*ammo_type) > 0)
        .or_else(|| select_ammo(&candidates, inventory));

    let Some(ammo_type) = selected else {
        return "No weapon ammo".to_string();
    };

    ammo.ammo = Some(ammo_type);

    let need = ammo.capacity.saturating_sub(ammo.magazine);

    if need == 0 {
        return "Magazine full".to_string();
    }

    let take = fill_magazine(Some(ammo_type), need, inventory);

    if take == 0 {
        return "No ammo".to_string();
    }

    ammo.magazine += take;

    format!("Reloaded {take}")
}

/// Draws up to `need` rounds of one ammo type from the inventory.
fn fill_magazine(ammo: Option<FormId>, need: u32, inventory: &mut PlayerInventory) -> u32 {
    let Some(ammo) = ammo else {
        return 0;
    };
    let available = inventory.count_of(ammo).max(0) as u32;
    let take = need.min(available);

    if take > 0 {
        inventory.consume_count(ammo, take as i32);
    }

    take
}

/// Returns the ammo candidates in the weapon's list order.
fn ammo_candidates(order: &PluginLoadOrder, ammo: Option<FormId>) -> Vec<FormId> {
    let Some(ammo) = ammo else {
        return Vec::new();
    };
    let Some(plugin) = order.order.plugins().first() else {
        return Vec::new();
    };
    let Some((ammo_plugin, local)) = resolve_record(order.order.as_ref(), plugin, ammo) else {
        return Vec::new();
    };

    match ammo_plugin.record(local).ok().flatten() {
        Some(Record::FormList { form_list }) => form_list.items,
        Some(Record::Model { model_record }) if model_record.signature == Signature::AMMO => {
            vec![ammo]
        }
        _ => Vec::new(),
    }
}

/// Selects the first carried ammo type, or the list's first type.
fn select_ammo(candidates: &[FormId], inventory: &PlayerInventory) -> Option<FormId> {
    candidates
        .iter()
        .copied()
        .find(|ammo| inventory.count_of(*ammo) > 0)
        .or_else(|| candidates.first().copied())
}

#[cfg(test)]
mod tests;
