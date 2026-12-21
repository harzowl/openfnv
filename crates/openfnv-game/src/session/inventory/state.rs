//! Session inventory, equipment and container observable state.

use openfnv_core::FormId;
use openfnv_obscript::InventoryStack;

use super::super::Session;

impl Session {
    /// Returns one reference's current inventory stacks.
    pub fn inventory(&mut self, owner: FormId) -> Vec<InventoryStack> {
        let world = self
            .world_state
            .world
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner);

        self.script.inventory(&world, owner)
    }

    /// Returns one item base form's effective value after script overrides.
    #[must_use]
    pub fn item_value(&self, item: FormId) -> Option<i32> {
        let world = self
            .world_state
            .world
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner);

        self.script.item_value(&world, item)
    }

    /// Returns the player's cumulative amount sold stolen.
    #[must_use]
    pub const fn amount_sold_stolen(&self) -> i32 {
        self.script.amount_sold_stolen()
    }

    /// Returns whether the player can use power armor.
    #[must_use]
    pub const fn pc_can_use_power_armor(&self) -> bool {
        self.script.pc_can_use_power_armor()
    }

    /// Returns a reference's barter gold override, when set.
    #[must_use]
    pub fn barter_gold(&self, form: FormId) -> Option<i32> {
        self.script.barter_gold(form)
    }

    /// Returns a reference's merchant container override, when set.
    #[must_use]
    pub fn merchant_container(&self, form: FormId) -> Option<FormId> {
        self.script.merchant_container(form)
    }

    /// Returns a door reference's minimal-use override, when set.
    #[must_use]
    pub fn minimal_use(&self, form: FormId) -> Option<bool> {
        self.script.minimal_use(form)
    }
}
