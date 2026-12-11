//! Containers, the player inventory and the first loot interaction.

use std::collections::BTreeMap;

use bevy::prelude::*;
use openfnv_engine::CellOverlay;
use openfnv_formats::FormId;
use serde::{Deserialize, Serialize};

use crate::doors::DoorActivation;

/// Game hours a detached cell keeps its container contents.
///
/// Documented default 72. Read `iHoursToRespawnCell` instead in #348.
const RESPAWN_HOURS: f64 = 72.0;

/// Saved container state for one detached reference.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DetachedContainer {
    /// The reference FormID.
    pub reference: FormId,

    /// Remaining item stacks.
    pub items: Vec<InventoryItem>,

    /// Whether it was emptied.
    pub looted: bool,

    /// Game hour when the owning cell detached.
    pub detached_at: f64,

    /// Whether the owning zone vetoes resets.
    pub never_reset: bool,
}

/// TEMPORARY: debug switches for reset testing. Remove with #118.
#[derive(Debug, Clone, Copy, Default, Resource)]
pub struct DebugResetSettings {
    /// Treat every cell as a never-reset zone.
    pub force_never_reset: bool,
}

/// Container state that survives cell unload.
#[derive(Resource, Default)]
pub struct ContainerResetState {
    saved: BTreeMap<FormId, DetachedContainer>,
}

impl ContainerResetState {
    /// Saves one container at cell detach time.
    pub fn save(
        &mut self,
        reference: FormId,
        items: Vec<InventoryItem>,
        looted: bool,
        detached_at: f64,
        never_reset: bool,
    ) {
        self.saved.insert(
            reference,
            DetachedContainer {
                reference,
                items,
                looted,
                detached_at,
                never_reset,
            },
        );
    }

    /// Takes one saved container, returning it only before the reset interval.
    fn take(&mut self, reference: FormId, now: f64) -> Option<DetachedContainer> {
        let saved = self.saved.remove(&reference)?;

        (saved.never_reset || now - saved.detached_at < RESPAWN_HOURS).then_some(saved)
    }

    /// Returns every detached container for a save.
    #[must_use]
    pub fn snapshot(&self) -> Vec<DetachedContainer> {
        self.saved.values().cloned().collect()
    }

    /// Replaces every detached container from a save.
    pub fn restore(&mut self, containers: Vec<DetachedContainer>) {
        self.saved = containers
            .into_iter()
            .map(|container| (container.reference, container))
            .collect();
    }
}

/// What the player can do with one item.
///
/// Append variants only; the binary save uses the declaration order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum InventoryKind {
    /// A weapon.
    Weapon,

    /// Apparel.
    Apparel,

    /// An aid item.
    Aid,

    /// Anything else.
    Other,
}

/// One carried weapon's mutable state.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct WeaponState {
    /// Condition in `0..=1`.
    pub condition: f32,

    /// Loaded ammo base.
    pub ammo: Option<FormId>,

    /// Rounds in the magazine.
    pub magazine: u32,

    /// Magazine capacity.
    pub capacity: u32,

    /// Installed mods, when they land.
    pub mods: [Option<FormId>; 3],
}

impl Default for WeaponState {
    fn default() -> Self {
        Self {
            condition: 1.0,
            ammo: None,
            magazine: 0,
            capacity: 0,
            mods: [None; 3],
        }
    }
}

/// One inventory entry.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InventoryItem {
    /// The item base FormID.
    pub item: FormId,

    /// The display label from the base record.
    pub label: String,

    /// The stack count.
    pub count: i32,

    /// What the item is used for.
    pub kind: InventoryKind,

    /// Unit weight from the base record.
    pub weight: f32,

    /// Per-instance identity for weapons.
    pub instance: Option<u64>,

    /// Per-instance weapon state.
    pub weapon: Option<WeaponState>,
}

/// The key that keeps stackable items and weapon instances apart.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum InventoryKey {
    /// A stack of identical non-weapon items.
    Stack {
        /// The item base.
        item: FormId,
    },

    /// One carried weapon instance.
    Instance {
        /// The weapon instance ID.
        id: u64,
    },
}

/// Items the player currently carries.
#[derive(Debug, Default, Resource)]
pub struct PlayerInventory {
    items: BTreeMap<InventoryKey, InventoryItem>,
    next_instance: u64,
}

impl PlayerInventory {
    /// Returns a stable snapshot of every entry.
    #[must_use]
    pub fn snapshot(&self) -> Vec<InventoryItem> {
        self.items.values().cloned().collect()
    }

    /// Replaces every entry with a saved snapshot.
    pub fn restore(&mut self, items: Vec<InventoryItem>) {
        self.items.clear();

        for mut item in items {
            if item.kind == InventoryKind::Weapon
                || item.instance.is_some()
                || item.weapon.is_some()
            {
                let instance = item.instance.unwrap_or_else(|| self.take_instance());
                item.instance = Some(instance);
                item.weapon.get_or_insert_with(WeaponState::default);
                item.count = item.count.max(1);
                self.next_instance = self.next_instance.max(instance.saturating_add(1));
                self.items
                    .insert(InventoryKey::Instance { id: instance }, item);
            } else {
                self.add_stack(item);
            }
        }
    }

    /// Adds one entry, assigning instances to weapons and merging stacks.
    pub fn add(&mut self, item: InventoryItem) {
        if item.kind == InventoryKind::Weapon {
            let count = item.count.max(1);

            for _ in 0..count {
                let mut instance = item.clone();
                let id = instance.instance.unwrap_or_else(|| self.take_instance());
                instance.instance = Some(id);
                instance.count = 1;
                instance.weapon.get_or_insert_with(WeaponState::default);
                self.next_instance = self.next_instance.max(id.saturating_add(1));
                self.items.insert(InventoryKey::Instance { id }, instance);
            }

            return;
        }

        self.add_stack(item);
    }

    /// Merges one stackable entry.
    fn add_stack(&mut self, item: InventoryItem) {
        let key = InventoryKey::Stack { item: item.item };

        if let Some(existing) = self.items.get_mut(&key) {
            existing.count += item.count;
        } else {
            self.items.insert(key, item);
        }
    }

    /// Allocates a new weapon instance ID.
    fn take_instance(&mut self) -> u64 {
        let id = self.next_instance;
        self.next_instance = self.next_instance.saturating_add(1);

        id
    }

    /// Returns one weapon instance.
    #[must_use]
    pub fn weapon(&self, instance: u64) -> Option<&InventoryItem> {
        self.items.get(&InventoryKey::Instance { id: instance })
    }

    /// Returns one weapon instance with mutable state.
    pub fn weapon_mut(&mut self, instance: u64) -> Option<&mut InventoryItem> {
        self.items.get_mut(&InventoryKey::Instance { id: instance })
    }

    /// Returns the total item count.
    #[must_use]
    pub fn total(&self) -> i32 {
        self.items.values().map(|item| item.count).sum()
    }

    /// Returns the total carried weight.
    #[must_use]
    pub fn total_weight(&self) -> f32 {
        self.items
            .values()
            .map(|item| item.weight * item.count as f32)
            .sum()
    }

    /// Returns the distinct inventory entries.
    pub fn stacks(&self) -> impl Iterator<Item = &InventoryItem> {
        self.items.values()
    }

    /// Returns the entry at one display index.
    #[must_use]
    pub fn nth(&self, index: usize) -> Option<&InventoryItem> {
        self.items.values().nth(index)
    }

    /// Returns the count of one stackable item.
    #[must_use]
    pub fn count_of(&self, item: FormId) -> i32 {
        self.items
            .get(&InventoryKey::Stack { item })
            .map_or(0, |stack| stack.count)
    }

    /// Consumes one unit of a stackable item.
    pub fn consume_one(&mut self, item: FormId) {
        self.consume_count(item, 1);
    }

    /// Consumes up to `count` units of a stackable item.
    pub fn consume_count(&mut self, item: FormId, count: i32) {
        let key = InventoryKey::Stack { item };
        let Some(stack) = self.items.get_mut(&key) else {
            return;
        };

        stack.count -= count.max(0);

        if stack.count <= 0 {
            self.items.remove(&key);
        }
    }
}

/// A lootable container anchored at a reference.
#[derive(Debug, Clone, Component)]
pub struct ContainerEntity {
    /// The reference FormID.
    pub reference: FormId,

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
            .init_resource::<ContainerResetState>()
            .init_resource::<DebugResetSettings>()
            .init_resource::<crate::interaction::InteractionTarget>()
            .init_resource::<crate::highlight::ActiveOutline>()
            .add_message::<DoorActivation>()
            .add_systems(
                Update,
                (
                    crate::interaction::update_crosshair,
                    crate::highlight::sync_outline,
                    crate::interaction::interact,
                    restore_containers,
                    sync_overlay,
                )
                    .chain(),
            );
    }
}

/// Restores container contents saved when their cell detached.
fn restore_containers(
    mut reset: ResMut<ContainerResetState>,
    weather: Res<openfnv_engine::SkyWeather>,
    mut containers: Query<&mut ContainerEntity, Added<ContainerEntity>>,
) {
    for mut container in &mut containers {
        let Some(saved) = reset.take(container.reference, weather.total_hours) else {
            continue;
        };

        container.items = saved.items;
        container.looted = saved.looted;
    }
}

/// Keeps the overlay inventory count current.
fn sync_overlay(inventory: Res<PlayerInventory>, mut overlay: Option<ResMut<CellOverlay>>) {
    if let Some(overlay) = overlay.as_mut() {
        overlay.inventory = inventory.total().max(0) as usize;
        overlay.weight = inventory.total_weight();
    }
}

#[cfg(test)]
mod tests;
