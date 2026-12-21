//! Session-visible inventory, equipment and container state accessors.

use openfnv_core::FormId;
use openfnv_world::World;

use super::ScriptRuntime;
use crate::host::ensure_inventory;
use crate::inventory::{
    InventoryHolderSnapshot, InventorySnapshot, InventoryStack, InventoryState, ItemValueSnapshot,
    ReferenceInventoryEntry, ReferenceInventorySnapshot,
};

impl ScriptRuntime {
    /// Returns a reference's current item stacks, seeding from its base container.
    pub fn inventory(&mut self, world: &World, owner: FormId) -> Vec<InventoryStack> {
        ensure_inventory(world, &mut self.shared, owner, 1);

        self.shared
            .inventory_state
            .inventories
            .get(&owner)
            .map(|inventory| inventory.stacks().to_vec())
            .unwrap_or_default()
    }

    /// Captures dynamic inventory, equipment and barter state for saving.
    #[must_use]
    pub fn inventory_snapshot(&self) -> InventorySnapshot {
        let inventories = self
            .shared
            .inventory_state
            .inventories
            .iter()
            .map(|(form, inventory)| InventoryHolderSnapshot {
                holder: *form,
                stacks: inventory.stacks().to_vec(),
            })
            .collect();
        let item_values = self
            .shared
            .inventory_state
            .item_values
            .iter()
            .map(|(form, value)| ItemValueSnapshot {
                item: *form,
                amount: crate::inventory::ItemBaseValue { value: *value },
            })
            .collect();
        let references = self
            .shared
            .reference_state
            .references
            .iter()
            .filter_map(|(form, state)| {
                let snapshot = ReferenceInventorySnapshot {
                    barter_gold: state.extra.barter_gold,
                    merchant_container: state.extra.merchant_container,
                    minimal_use: state.extra.minimal_use,
                };

                (snapshot != ReferenceInventorySnapshot::default()).then_some(
                    ReferenceInventoryEntry {
                        form: *form,
                        overrides: snapshot,
                    },
                )
            })
            .collect();

        InventorySnapshot {
            inventories,
            item_values,
            references,
            amount_sold_stolen: self.shared.inventory_state.amount_sold_stolen,
            pc_can_use_power_armor: self.shared.inventory_state.pc_can_use_power_armor,
        }
    }

    /// Replaces dynamic inventory, equipment and barter state from a snapshot.
    pub fn restore_inventory_snapshot(&mut self, snapshot: &InventorySnapshot) {
        self.shared.inventory_state.inventories.clear();

        for entry in &snapshot.inventories {
            self.shared.inventory_state.inventories.insert(
                entry.holder,
                InventoryState::from_stacks(entry.stacks.clone()),
            );
        }

        self.shared.inventory_state.item_values.clear();

        for entry in &snapshot.item_values {
            self.shared
                .inventory_state
                .item_values
                .insert(entry.item, *entry.amount);
        }

        for state in self.shared.reference_state.references.values_mut() {
            state.extra.barter_gold = None;
            state.extra.merchant_container = None;
            state.extra.minimal_use = None;
        }

        for entry in &snapshot.references {
            let state = self
                .shared
                .reference_state
                .references
                .entry(entry.form)
                .or_default();
            state.extra.barter_gold = entry.overrides.barter_gold;
            state.extra.merchant_container = entry.overrides.merchant_container;
            state.extra.minimal_use = entry.overrides.minimal_use;
        }

        self.shared.inventory_state.amount_sold_stolen = snapshot.amount_sold_stolen;
        self.shared.inventory_state.pc_can_use_power_armor = snapshot.pc_can_use_power_armor;
    }

    /// Returns one item base form's effective value after script overrides.
    #[must_use]
    pub fn item_value(&self, world: &World, item: FormId) -> Option<i32> {
        let base = world.item_by_form(item)?;

        Some(
            self.shared
                .inventory_state
                .item_values
                .get(&item)
                .copied()
                .unwrap_or(base.value),
        )
    }

    /// Returns the player's cumulative amount sold stolen.
    #[must_use]
    pub const fn amount_sold_stolen(&self) -> i32 {
        self.shared.inventory_state.amount_sold_stolen
    }

    /// Returns whether the player can use power armor.
    #[must_use]
    pub const fn pc_can_use_power_armor(&self) -> bool {
        self.shared.inventory_state.pc_can_use_power_armor
    }

    /// Returns a reference's barter gold override, when set.
    #[must_use]
    pub fn barter_gold(&self, form: FormId) -> Option<i32> {
        self.shared
            .reference_state
            .references
            .get(&form)
            .and_then(|state| state.extra.barter_gold)
    }

    /// Returns a reference's merchant container override, when set.
    #[must_use]
    pub fn merchant_container(&self, form: FormId) -> Option<FormId> {
        self.shared
            .reference_state
            .references
            .get(&form)
            .and_then(|state| state.extra.merchant_container)
    }

    /// Returns a door reference's minimal-use override, when set.
    #[must_use]
    pub fn minimal_use(&self, form: FormId) -> Option<bool> {
        self.shared
            .reference_state
            .references
            .get(&form)
            .and_then(|state| state.extra.minimal_use)
    }
}
