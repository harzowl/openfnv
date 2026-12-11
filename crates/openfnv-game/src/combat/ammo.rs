//! Equipped-weapon magazine and reload state.

use bevy::prelude::*;
use openfnv_engine::CellOverlay;
use openfnv_formats::FormId;
use openfnv_formats::esm::{Record, Signature};

use super::resolve_weapon;
use crate::cell::{PluginLoadOrder, resolve_record};
use crate::containers::PlayerInventory;
use crate::inventory::Equipment;

/// Current magazine state for the equipped weapon.
#[derive(Debug, Default, Resource)]
pub struct PlayerAmmo {
    /// Equipped weapon base.
    pub weapon: Option<FormId>,

    /// Resolved ammo base.
    pub ammo: Option<FormId>,

    /// Rounds in the magazine.
    pub magazine: u32,

    /// Magazine capacity.
    pub capacity: u32,
}

/// Refreshes magazine state when the equipped weapon changes.
pub(super) fn sync_weapon_ammo(
    order: Option<Res<PluginLoadOrder>>,
    equipment: Res<Equipment>,
    mut ammo: ResMut<PlayerAmmo>,
) {
    if ammo.weapon == equipment.weapon {
        return;
    }

    ammo.weapon = equipment.weapon;
    ammo.ammo = None;
    ammo.magazine = 0;
    ammo.capacity = 0;

    let (Some(weapon_id), Some(order)) = (equipment.weapon, order) else {
        return;
    };
    let Some(weapon) = resolve_weapon(&order, weapon_id) else {
        return;
    };

    ammo.ammo = resolve_ammo(&order, weapon.ammo);
    ammo.capacity = u32::from(weapon.clip_size);
    ammo.magazine = ammo.capacity;
}

/// Refills the magazine from ammo in the player inventory with `R`.
pub(super) fn reload(
    keys: Option<Res<ButtonInput<KeyCode>>>,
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

    let notice = reload_magazine(&mut ammo, &mut inventory);

    if let Some(overlay) = overlay.as_mut() {
        overlay.loot = Some(notice);
    }
}

/// Moves rounds from inventory into the magazine and returns a notice.
fn reload_magazine(ammo: &mut PlayerAmmo, inventory: &mut PlayerInventory) -> String {
    let Some(ammo_type) = ammo.ammo else {
        return "No weapon ammo".to_string();
    };
    let need = ammo.capacity.saturating_sub(ammo.magazine);

    if need == 0 {
        return "Magazine full".to_string();
    }

    let available = inventory.count_of(ammo_type).max(0) as u32;
    let take = need.min(available);

    if take == 0 {
        return "No ammo".to_string();
    }

    inventory.consume_count(ammo_type, take as i32);
    ammo.magazine += take;

    format!("Reloaded {take}")
}

/// Resolves a weapon's ammo field, including form lists.
fn resolve_ammo(order: &PluginLoadOrder, ammo: Option<FormId>) -> Option<FormId> {
    let ammo = ammo?;
    let plugin = order.order.plugins().first()?;
    let (ammo_plugin, local) = resolve_record(order.order.as_ref(), plugin, ammo)?;

    match ammo_plugin.record(local).ok().flatten()? {
        Record::FormList { form_list } => form_list.items.first().copied(),
        Record::Model { model_record } if model_record.signature == Signature::AMMO => Some(ammo),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reload_takes_only_the_missing_rounds() {
        let mut ammo = PlayerAmmo {
            weapon: Some(FormId::from_raw(1)),
            ammo: Some(FormId::from_raw(2)),
            magazine: 8,
            capacity: 12,
        };
        let mut inventory = PlayerInventory::default();
        inventory.add(crate::containers::InventoryItem {
            item: FormId::from_raw(2),
            label: "10mm Round".to_string(),
            count: 10,
            kind: crate::containers::InventoryKind::Other,
            weight: 0.0,
        });

        assert_eq!(reload_magazine(&mut ammo, &mut inventory), "Reloaded 4");
        assert_eq!(ammo.magazine, 12);
        assert_eq!(inventory.count_of(FormId::from_raw(2)), 6);
    }
}
