//! Session-visible inventory, equipment and container state accessors.

use openfnv_core::FormId;
use openfnv_world::World;

use super::ScriptRuntime;
use crate::InventoryStack;
use crate::host::base_inventory;

impl ScriptRuntime {
    /// Returns a reference's current item stacks, seeding from its base container.
    #[must_use]
    pub fn inventory(&self, world: &World, owner: FormId) -> Vec<InventoryStack> {
        if let Some(inventory) = self.shared.inventories.get(&owner) {
            return inventory.stacks().to_vec();
        }

        base_inventory(world, owner).stacks().to_vec()
    }

    /// Returns one item base form's effective value after script overrides.
    #[must_use]
    pub fn item_value(&self, world: &World, item: FormId) -> Option<i32> {
        let base = world.item_by_form(item)?;

        Some(
            self.shared
                .item_values
                .get(&item)
                .copied()
                .unwrap_or(base.value),
        )
    }

    /// Returns the player's cumulative amount sold stolen.
    #[must_use]
    pub const fn amount_sold_stolen(&self) -> i32 {
        self.shared.amount_sold_stolen
    }

    /// Returns whether the player can use power armor.
    #[must_use]
    pub const fn pc_can_use_power_armor(&self) -> bool {
        self.shared.pc_can_use_power_armor
    }

    /// Returns a reference's barter gold override, when set.
    #[must_use]
    pub fn barter_gold(&self, form: FormId) -> Option<i32> {
        self.shared
            .references
            .get(&form)
            .and_then(|state| state.barter_gold)
    }

    /// Returns a reference's merchant container override, when set.
    #[must_use]
    pub fn merchant_container(&self, form: FormId) -> Option<FormId> {
        self.shared
            .references
            .get(&form)
            .and_then(|state| state.merchant_container)
    }

    /// Returns a door reference's minimal-use override, when set.
    #[must_use]
    pub fn minimal_use(&self, form: FormId) -> Option<bool> {
        self.shared
            .references
            .get(&form)
            .and_then(|state| state.minimal_use)
    }
}
