//! Inventory and equipment operations exposed to script commands.

use openfnv_core::FormId;

use super::super::error::ScriptError;
use super::TypedItemFilter;

/// Inventory, equipment and container operations exposed to commands.
pub trait InventoryHost {
    /// Returns the total count of one item held by a reference.
    fn item_count(&mut self, owner: FormId, item: FormId) -> Result<i32, ScriptError>;

    /// Adds one item stack to a reference inventory.
    fn add_item(
        &mut self,
        owner: FormId,
        item: FormId,
        count: i32,
        health: Option<f32>,
    ) -> Result<(), ScriptError>;

    /// Removes up to `count` items and returns the removed quantity.
    fn remove_item(&mut self, owner: FormId, item: FormId, count: i32) -> Result<i32, ScriptError>;

    /// Moves or clears every item in a reference inventory.
    fn remove_all_items(
        &mut self,
        owner: FormId,
        target: Option<FormId>,
        retain_ownership: bool,
    ) -> Result<(), ScriptError>;

    /// Copies every item in a reference inventory to another inventory.
    fn duplicate_all_items(
        &mut self,
        owner: FormId,
        target: FormId,
        retain_ownership: bool,
    ) -> Result<(), ScriptError>;

    /// Moves or clears items matching one form type or all types.
    fn remove_all_typed_items(&mut self, filter: TypedItemFilter) -> Result<(), ScriptError>;

    /// Restores a reference inventory to its base container contents.
    fn reset_inventory(&mut self, owner: FormId) -> Result<(), ScriptError>;

    /// Returns the number of distinct positive item stacks.
    fn inventory_count(&mut self, owner: FormId) -> Result<i32, ScriptError>;

    /// Marks one item stack equipped or unequipped.
    fn equip_item(
        &mut self,
        owner: FormId,
        item: FormId,
        equipped: bool,
    ) -> Result<(), ScriptError>;

    /// Returns whether one item is equipped on a reference.
    fn is_equipped(&mut self, owner: FormId, item: FormId) -> Result<bool, ScriptError>;

    /// Sets one item base form's value through an item reference.
    fn set_item_value(&mut self, item_ref: FormId, value: i32) -> Result<(), ScriptError>;

    /// Returns a reference's barter gold override or default.
    fn barter_gold(&self, form: FormId) -> Result<i32, ScriptError>;

    /// Sets a reference's barter gold.
    fn set_barter_gold(&mut self, form: FormId, value: i32) -> Result<(), ScriptError>;

    /// Adds a delta to a reference's barter gold.
    fn mod_barter_gold(&mut self, form: FormId, delta: i32) -> Result<(), ScriptError>;

    /// Returns the player's cumulative amount sold stolen.
    fn amount_sold_stolen(&self) -> i32;

    /// Adds a delta to the player's amount sold stolen.
    fn mod_amount_sold_stolen(&mut self, delta: i32);

    /// Sets whether the player can use power armor.
    fn set_pc_can_use_power_armor(&mut self, enabled: bool);

    /// Sets or clears a reference's merchant container.
    fn set_merchant_container(
        &mut self,
        form: FormId,
        container: Option<FormId>,
    ) -> Result<(), ScriptError>;

    /// Sets a door reference's minimal-use flag.
    fn set_minimal_use(&mut self, form: FormId, minimal: bool) -> Result<(), ScriptError>;

    /// Returns the container passed to the running script, when any.
    fn script_container(&self) -> Option<FormId>;

    /// Returns the total equipped armor rating for a reference.
    fn armor_rating(&mut self, owner: FormId) -> Result<f64, ScriptError>;

    /// Returns the upper-body armor class for a reference.
    fn armor_rating_upper_body(&mut self, owner: FormId) -> Result<f64, ScriptError>;

    /// Returns the equipped armor and clothing value for a reference.
    fn clothing_value(&mut self, owner: FormId) -> Result<f64, ScriptError>;
}
