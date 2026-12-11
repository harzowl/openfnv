//! Containers, the player inventory and the first loot interaction.

use std::collections::BTreeMap;

use bevy::prelude::*;
use openfnv_engine::CellOverlay;
use openfnv_formats::FormId;

use crate::Player;

/// Maximum distance from the player to loot a container, in game units.
const LOOT_RANGE: f32 = 250.0;

/// One item stack in the player inventory.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InventoryItem {
    /// The item base FormID.
    pub item: FormId,

    /// The display label from the base record.
    pub label: String,

    /// The stack count.
    pub count: i32,
}

/// Items the player currently carries.
#[derive(Debug, Default, Resource)]
pub struct PlayerInventory {
    items: BTreeMap<FormId, InventoryItem>,
}

impl PlayerInventory {
    /// Adds a stack, merging by item FormID.
    pub fn add(&mut self, item: InventoryItem) {
        if let Some(existing) = self.items.get_mut(&item.item) {
            existing.count += item.count;
        } else {
            self.items.insert(item.item, item);
        }
    }

    /// Returns the total item count.
    #[must_use]
    pub fn total(&self) -> i32 {
        self.items.values().map(|item| item.count).sum()
    }

    /// Returns the distinct item stacks.
    pub fn stacks(&self) -> impl Iterator<Item = &InventoryItem> {
        self.items.values()
    }
}

/// A lootable container anchored at a reference.
#[derive(Debug, Clone, Component)]
pub struct ContainerEntity {
    /// The display label.
    pub label: String,

    /// The items still inside.
    pub items: Vec<InventoryItem>,

    /// Whether the player has emptied it.
    pub looted: bool,
}

/// Registers the loot interaction and the inventory overlay sync.
pub struct ContainerPlugin;

impl Plugin for ContainerPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PlayerInventory>()
            .add_systems(Update, (loot_nearby, sync_overlay));
    }
}

/// Takes every item from the nearest container when `E` is pressed.
fn loot_nearby(
    keys: Option<Res<ButtonInput<KeyCode>>>,
    mut inventory: ResMut<PlayerInventory>,
    mut overlay: Option<ResMut<CellOverlay>>,
    players: Query<&Player>,
    mut containers: Query<(Entity, &GlobalTransform, &mut ContainerEntity)>,
) {
    let Some(keys) = keys else {
        return;
    };

    if !keys.just_pressed(KeyCode::KeyE) {
        return;
    }

    let Ok(player) = players.single() else {
        return;
    };

    let mut nearest: Option<(Entity, f32)> = None;

    for (entity, transform, container) in containers.iter() {
        if container.looted || container.items.is_empty() {
            continue;
        }

        let distance = transform.translation().distance(player.position);

        if distance <= LOOT_RANGE && nearest.is_none_or(|(_, best)| distance < best) {
            nearest = Some((entity, distance));
        }
    }

    let Some((entity, _)) = nearest else {
        return;
    };
    let Ok((_, _, mut container)) = containers.get_mut(entity) else {
        return;
    };

    let items = std::mem::take(&mut container.items);
    let total: i32 = items.iter().map(|item| item.count).sum();
    let label = container.label.clone();
    container.looted = true;

    for item in items {
        inventory.add(item);
    }

    if let Some(overlay) = overlay.as_mut() {
        overlay.loot = Some(format!("Looted {total} from {label}"));
    }

    info!(container = %label, total, "container looted");
}

/// Keeps the overlay inventory count current.
fn sync_overlay(inventory: Res<PlayerInventory>, mut overlay: Option<ResMut<CellOverlay>>) {
    if let Some(overlay) = overlay.as_mut() {
        overlay.inventory = inventory.total().max(0) as usize;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(id: u32, count: i32) -> InventoryItem {
        InventoryItem {
            item: FormId::from_raw(id),
            label: format!("item-{id}"),
            count,
        }
    }

    #[test]
    fn inventory_merges_stacks_and_counts() {
        let mut inventory = PlayerInventory::default();
        inventory.add(item(1, 2));
        inventory.add(item(1, 3));
        inventory.add(item(2, 1));

        assert_eq!(inventory.total(), 6);
        assert_eq!(inventory.stacks().count(), 2);
    }
}
