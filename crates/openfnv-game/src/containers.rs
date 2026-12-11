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

/// One item stack in the player inventory.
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
}

/// Items the player currently carries.
#[derive(Debug, Default, Resource)]
pub struct PlayerInventory {
    items: BTreeMap<FormId, InventoryItem>,
}

impl PlayerInventory {
    /// Returns a stable snapshot of every stack.
    #[must_use]
    pub fn snapshot(&self) -> Vec<InventoryItem> {
        self.items.values().cloned().collect()
    }

    /// Replaces every stack with a saved snapshot.
    pub fn restore(&mut self, items: Vec<InventoryItem>) {
        self.items = items.into_iter().map(|item| (item.item, item)).collect();
    }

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

    /// Returns the total carried weight.
    #[must_use]
    pub fn total_weight(&self) -> f32 {
        self.items
            .values()
            .map(|item| item.weight * item.count as f32)
            .sum()
    }

    /// Returns the distinct item stacks.
    pub fn stacks(&self) -> impl Iterator<Item = &InventoryItem> {
        self.items.values()
    }

    /// Returns the item at one display index.
    #[must_use]
    pub fn nth(&self, index: usize) -> Option<&InventoryItem> {
        self.items.values().nth(index)
    }

    /// Returns the count of one item stack.
    #[must_use]
    pub fn count_of(&self, item: FormId) -> i32 {
        self.items.get(&item).map_or(0, |stack| stack.count)
    }

    /// Consumes one unit of an item.
    pub fn consume_one(&mut self, item: FormId) {
        self.consume_count(item, 1);
    }

    /// Consumes up to `count` units of an item.
    pub fn consume_count(&mut self, item: FormId, count: i32) {
        let Some(stack) = self.items.get_mut(&item) else {
            return;
        };

        stack.count -= count.max(0);

        if stack.count <= 0 {
            self.items.remove(&item);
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
