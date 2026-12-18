//! Inventory, equipment and container command host implementation.

use openfnv_core::FormId;
use openfnv_data::{Item, ItemKind, RecordKind};

use super::super::error::ScriptError;
use super::super::host::{InventoryHost, TypedItemFilter};
use super::super::inventory::{InventoryStack, InventoryState};
use super::{HostAdapter, PLAYER_REFERENCE};
use forms::{DEFAULT_CLOTHING_ARMOR_SCALE, item_forms, setting_float, shared_inventory};

mod forms;

pub(crate) use forms::{base_inventory, inventory_snapshot};

impl HostAdapter<'_> {
    /// Rejects forms that are not the player or a placed reference.
    fn require_holder(&self, form: FormId) -> Result<(), ScriptError> {
        if form == PLAYER_REFERENCE {
            return Ok(());
        }

        let Some(handle) = self.world.form(form) else {
            return Err(ScriptError::MissingReference);
        };

        if self.world.reference_by_form(handle).is_none() {
            return Err(ScriptError::MissingReference);
        }

        Ok(())
    }

    /// Returns mutable runtime inventory, seeding from the base container once.
    fn inventory_mut(&mut self, form: FormId) -> Result<&mut InventoryState, ScriptError> {
        self.require_holder(form)?;

        let base = base_inventory(self.world, form);

        Ok(self.shared.inventories.entry(form).or_insert(base))
    }

    /// Adds transferred stacks to a target inventory.
    fn move_stacks(
        &mut self,
        target: FormId,
        stacks: Vec<InventoryStack>,
        retain_ownership: bool,
    ) -> Result<(), ScriptError> {
        let target_inventory = self.inventory_mut(target)?;

        for mut stack in stacks {
            if !retain_ownership {
                stack.owner = None;
            }

            stack.equipped = false;

            target_inventory.add(stack);
        }

        Ok(())
    }

    /// Returns whether an item matches a typed-item filter and exception list.
    fn matches_item_type(&self, item: FormId, item_type: i32, exception: Option<FormId>) -> bool {
        if item_type == 0 {
            return false;
        }

        if exception.is_some_and(|list| self.item_in_form_list(item, list)) {
            return false;
        }

        if item_type < 0 {
            return true;
        }

        self.world
            .item_by_form(item)
            .is_some_and(|data| data.kind.form_type() == item_type as u32)
    }

    /// Returns whether an item is present in a loaded form list.
    fn item_in_form_list(&self, item: FormId, list: FormId) -> bool {
        item_forms(self.world, list).contains(&item)
    }

    /// Returns a reference's effective barter gold, defaulting to zero.
    fn barter_value(&self, form: FormId) -> i32 {
        self.shared
            .references
            .get(&form)
            .and_then(|state| state.barter_gold)
            .unwrap_or(0)
    }

    /// Returns the equipped armor stacks for a reference.
    fn equipped_armor(&self, owner: FormId) -> Vec<(Item, InventoryStack)> {
        inventory_snapshot(self.world, self.shared, owner)
            .into_iter()
            .filter(|stack| stack.equipped && stack.count > 0)
            .filter_map(|stack| {
                let item = self.world.item_by_form(stack.item)?.clone();

                (item.kind == ItemKind::Armor).then_some((item, stack))
            })
            .collect()
    }

    /// Returns item forms added by one argument, expanding form lists.
    fn add_item_forms(&self, item: FormId) -> Vec<FormId> {
        item_forms(self.world, item)
    }
}

impl InventoryHost for HostAdapter<'_> {
    fn item_count(&self, owner: FormId, item: FormId) -> Result<i32, ScriptError> {
        self.require_holder(owner)?;

        let forms = self.add_item_forms(item);
        let inventory = shared_inventory(self.world, self.shared, owner);

        Ok(forms
            .iter()
            .map(|form| inventory.item_count(*form))
            .fold(0i32, i32::saturating_add))
    }

    fn add_item(
        &mut self,
        owner: FormId,
        item: FormId,
        count: i32,
        condition: Option<f32>,
    ) -> Result<(), ScriptError> {
        self.require_holder(owner)?;

        if count <= 0 {
            return Ok(());
        }

        let forms = self.add_item_forms(item);
        let condition = condition.map_or(1.0, |value| value.clamp(0.0, 1.0));
        let inventory = self.inventory_mut(owner)?;

        for form in forms {
            inventory.add(InventoryStack {
                item: form,
                count,
                condition,
                equipped: false,
                owner: None,
            });
        }

        Ok(())
    }

    fn remove_item(&mut self, owner: FormId, item: FormId, count: i32) -> Result<i32, ScriptError> {
        let forms = self.add_item_forms(item);

        if forms.is_empty() || count <= 0 {
            return Ok(0);
        }

        let inventory = self.inventory_mut(owner)?;
        let mut removed = 0i32;

        for form in forms {
            removed = removed.saturating_add(inventory.remove(form, count));
        }

        Ok(removed)
    }

    fn remove_all_items(
        &mut self,
        owner: FormId,
        target: Option<FormId>,
        retain_ownership: bool,
    ) -> Result<(), ScriptError> {
        let stacks = self.inventory_mut(owner)?.take_all();

        if let Some(target) = target {
            self.move_stacks(target, stacks, retain_ownership)?;
        }

        Ok(())
    }

    fn duplicate_all_items(
        &mut self,
        owner: FormId,
        target: FormId,
        retain_ownership: bool,
    ) -> Result<(), ScriptError> {
        self.require_holder(owner)?;

        let stacks = inventory_snapshot(self.world, self.shared, owner)
            .into_iter()
            .filter(|stack| stack.count > 0)
            .collect();

        self.move_stacks(target, stacks, retain_ownership)
    }

    fn remove_all_typed_items(&mut self, filter: TypedItemFilter) -> Result<(), ScriptError> {
        if filter.item_type == 0 {
            return Ok(());
        }

        let all = self.inventory_mut(filter.owner)?.take_all();
        let (taken, kept): (Vec<_>, Vec<_>) = all
            .into_iter()
            .filter(|stack| stack.count > 0)
            .partition(|stack| {
                self.matches_item_type(stack.item, filter.item_type, filter.exception)
            });

        for stack in kept {
            self.inventory_mut(filter.owner)?.add(stack);
        }

        if let Some(target) = filter.target {
            self.move_stacks(target, taken, filter.retain_ownership)?;
        }

        Ok(())
    }

    fn reset_inventory(&mut self, owner: FormId) -> Result<(), ScriptError> {
        self.require_holder(owner)?;
        self.shared.inventories.remove(&owner);

        Ok(())
    }

    fn inventory_count(&self, owner: FormId) -> Result<i32, ScriptError> {
        self.require_holder(owner)?;

        let count = shared_inventory(self.world, self.shared, owner).stack_count();

        Ok(i32::try_from(count).unwrap_or(i32::MAX))
    }

    fn equip_item(
        &mut self,
        owner: FormId,
        item: FormId,
        equipped: bool,
    ) -> Result<(), ScriptError> {
        let world = self.world;
        let item_data = world.item_by_form(item).cloned();

        self.inventory_mut(owner)?
            .equip_with(item, equipped, |stack| {
                let Some(data) = world.item_by_form(stack.item) else {
                    return false;
                };
                let Some(item_data) = item_data.as_ref() else {
                    return false;
                };

                data.kind == item_data.kind
                    && (item_data.kind == ItemKind::Weapon
                        || data.biped_slots & item_data.biped_slots != 0)
            });

        Ok(())
    }

    fn is_equipped(&self, owner: FormId, item: FormId) -> Result<bool, ScriptError> {
        self.require_holder(owner)?;

        Ok(shared_inventory(self.world, self.shared, owner).is_equipped(item))
    }

    fn set_item_value(&mut self, item_ref: FormId, value: i32) -> Result<(), ScriptError> {
        let Some(handle) = self.world.form(item_ref) else {
            return Ok(());
        };
        let item = if let Some(handle) = self.world.reference_by_form(handle) {
            self.world
                .reference(handle)
                .map(|reference| reference.data().base)
        } else {
            self.world.item_data(handle).map(|_| item_ref)
        };
        let Some(item) = item else {
            return Ok(());
        };

        if self.world.item_by_form(item).is_none() {
            return Ok(());
        }

        self.shared.item_values.insert(item, value);

        Ok(())
    }

    fn barter_gold(&self, form: FormId) -> Result<i32, ScriptError> {
        self.require_holder(form)?;

        Ok(self.barter_value(form))
    }

    fn set_barter_gold(&mut self, form: FormId, value: i32) -> Result<(), ScriptError> {
        self.require_holder(form)?;
        self.shared.references.entry(form).or_default().barter_gold = Some(value);

        Ok(())
    }

    fn mod_barter_gold(&mut self, form: FormId, delta: i32) -> Result<(), ScriptError> {
        let current = self.barter_value(form);

        self.set_barter_gold(form, current.wrapping_add(delta))
    }

    fn amount_sold_stolen(&self) -> i32 {
        self.shared.amount_sold_stolen
    }

    fn mod_amount_sold_stolen(&mut self, delta: i32) {
        self.shared.amount_sold_stolen = self.shared.amount_sold_stolen.wrapping_add(delta);
    }

    fn set_pc_can_use_power_armor(&mut self, enabled: bool) {
        self.shared.pc_can_use_power_armor = enabled;
    }

    fn set_merchant_container(
        &mut self,
        form: FormId,
        container: Option<FormId>,
    ) -> Result<(), ScriptError> {
        self.require_holder(form)?;

        if let Some(container) = container {
            self.require_holder(container)?;
        }

        self.shared
            .references
            .entry(form)
            .or_default()
            .merchant_container = container;

        Ok(())
    }

    fn set_minimal_use(&mut self, form: FormId, minimal: bool) -> Result<(), ScriptError> {
        self.require_holder(form)?;

        let Some(handle) = self.world.form(form) else {
            return Ok(());
        };
        let Some(reference_handle) = self.world.reference_by_form(handle) else {
            return Ok(());
        };
        let Some(reference) = self.world.reference(reference_handle) else {
            return Ok(());
        };
        let is_door = self
            .world
            .form(reference.data().base)
            .and_then(|form| self.world.form_data(form))
            .is_some_and(|form| form.kind() == RecordKind::Door);

        if !is_door {
            return Ok(());
        }

        self.shared.references.entry(form).or_default().minimal_use = Some(minimal);

        Ok(())
    }

    fn script_container(&self) -> Option<FormId> {
        self.view.container
    }

    fn armor_rating(&self, owner: FormId) -> Result<f64, ScriptError> {
        self.require_holder(owner)?;

        Ok(self
            .equipped_armor(owner)
            .into_iter()
            .map(|(item, stack)| f64::from(item.armor_rating) * f64::from(stack.condition.max(0.0)))
            .sum())
    }

    fn armor_rating_upper_body(&self, owner: FormId) -> Result<f64, ScriptError> {
        self.require_holder(owner)?;

        Ok(self
            .equipped_armor(owner)
            .into_iter()
            .find(|(item, _)| item.biped_slots & 0x0000_0004 != 0)
            .map_or(0.0, |(item, _)| if item.heavy_armor { 2.0 } else { 1.0 }))
    }

    fn clothing_value(&self, owner: FormId) -> Result<f64, ScriptError> {
        self.require_holder(owner)?;

        let scale = f64::from(setting_float(
            self.world,
            "fClothingArmorScale",
            DEFAULT_CLOTHING_ARMOR_SCALE,
        ));
        let base = f64::from(setting_float(self.world, "fClothingArmorBase", 0.0));
        let value: f64 = self
            .equipped_armor(owner)
            .into_iter()
            .map(|(item, _)| f64::from(item.weight) * scale + base)
            .sum();

        Ok(value.clamp(0.0, 100.0))
    }
}
