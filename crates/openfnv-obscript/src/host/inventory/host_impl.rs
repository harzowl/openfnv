//! Inventory, equipment and container trait implementation for the host adapter.

use super::*;

impl InventoryHost for HostAdapter<'_> {
    fn item_count(&mut self, owner: FormId, item: FormId) -> Result<i32, ScriptError> {
        let inventory = self.inventory_state(owner)?;
        let forms = item_forms(self.world, item);
        let mut total = 0i32;

        for form in forms {
            let count = if self.world.leveled_item_by_form(form).is_some() {
                inventory.source_count(form)
            } else {
                inventory.item_count(form)
            };
            total = total.saturating_add(count);
        }

        Ok(total)
    }

    fn add_item(
        &mut self,
        owner: FormId,
        item: FormId,
        count: i32,
        condition: Option<f32>,
    ) -> Result<(), ScriptError> {
        self.seed_inventory(owner)?;

        if count <= 0 {
            return Ok(());
        }

        let stacks = self.resolve_added_stacks(item, count, condition);
        let inventory = self.inventory_mut(owner)?;

        for stack in stacks {
            inventory.add(stack);
        }

        Ok(())
    }

    fn remove_item(&mut self, owner: FormId, item: FormId, count: i32) -> Result<i32, ScriptError> {
        let forms = item_forms(self.world, item);

        if forms.is_empty() || count <= 0 {
            return Ok(0);
        }

        let leveled: Vec<bool> = forms
            .iter()
            .map(|form| self.world.leveled_item_by_form(*form).is_some())
            .collect();
        let inventory = self.inventory_mut(owner)?;
        let mut removed = 0i32;

        for (form, is_leveled) in forms.into_iter().zip(leveled) {
            let amount = if is_leveled {
                inventory.remove_by_source(form, count)
            } else {
                inventory.remove(form, count)
            };
            removed = removed.saturating_add(amount);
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
        let stacks = self
            .inventory_state(owner)?
            .stacks()
            .iter()
            .filter(|stack| stack.count > 0)
            .cloned()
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
        self.seed_inventory(owner)?;
        self.shared.inventory_state.inventories.remove(&owner);

        Ok(())
    }

    fn inventory_count(&mut self, owner: FormId) -> Result<i32, ScriptError> {
        let count = self.inventory_state(owner)?.stack_count();

        Ok(i32::try_from(count).unwrap_or(i32::MAX))
    }

    fn equip_item(
        &mut self,
        owner: FormId,
        item: FormId,
        equipped: bool,
    ) -> Result<(), ScriptError> {
        self.seed_inventory(owner)?;

        let HostAdapter { world, shared, .. } = self;
        let item_data = world.item_by_form(item).cloned();
        let inventory = shared.inventory_state.inventories.entry(owner).or_default();

        inventory.equip_with(item, equipped, |stack| {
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

    fn is_equipped(&mut self, owner: FormId, item: FormId) -> Result<bool, ScriptError> {
        Ok(self.inventory_state(owner)?.is_equipped(item))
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

        self.shared.inventory_state.item_values.insert(item, value);

        Ok(())
    }

    fn barter_gold(&self, form: FormId) -> Result<i32, ScriptError> {
        self.require_holder(form)?;

        Ok(barter_value(self.world, self.shared, form))
    }

    fn set_barter_gold(&mut self, form: FormId, value: i32) -> Result<(), ScriptError> {
        self.require_holder(form)?;
        self.shared
            .reference_state
            .references
            .entry(form)
            .or_default()
            .extra
            .barter_gold = Some(value);

        Ok(())
    }

    fn mod_barter_gold(&mut self, form: FormId, delta: i32) -> Result<(), ScriptError> {
        let current = barter_value(self.world, self.shared, form);

        self.set_barter_gold(form, current.wrapping_add(delta))
    }

    fn amount_sold_stolen(&self) -> i32 {
        self.shared.inventory_state.amount_sold_stolen
    }

    fn mod_amount_sold_stolen(&mut self, delta: i32) {
        self.shared.inventory_state.amount_sold_stolen = self
            .shared
            .inventory_state
            .amount_sold_stolen
            .wrapping_add(delta);
    }

    fn set_pc_can_use_power_armor(&mut self, enabled: bool) {
        self.shared.inventory_state.pc_can_use_power_armor = enabled;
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
            .reference_state
            .references
            .entry(form)
            .or_default()
            .extra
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

        self.shared
            .reference_state
            .references
            .entry(form)
            .or_default()
            .extra
            .minimal_use = Some(minimal);

        Ok(())
    }

    fn script_container(&self) -> Option<FormId> {
        self.view.container
    }

    fn armor_rating(&mut self, owner: FormId) -> Result<f64, ScriptError> {
        Ok(self
            .equipped_armor(owner)?
            .into_iter()
            .map(|armor| {
                f64::from(armor.item.armor_rating) * f64::from(armor.stack.condition.max(0.0))
            })
            .sum())
    }

    fn armor_rating_upper_body(&mut self, owner: FormId) -> Result<f64, ScriptError> {
        Ok(self
            .equipped_armor(owner)?
            .into_iter()
            .find(|armor| armor.item.biped_slots & 0x0000_0004 != 0)
            .map_or(0.0, |armor| if armor.item.heavy_armor { 2.0 } else { 1.0 }))
    }

    fn clothing_value(&mut self, owner: FormId) -> Result<f64, ScriptError> {
        let scale = f64::from(setting_float(
            self.world,
            "fClothingArmorScale",
            DEFAULT_CLOTHING_ARMOR_SCALE,
        ));
        let base = f64::from(setting_float(self.world, "fClothingArmorBase", 0.0));
        let value: f64 = self
            .equipped_armor(owner)?
            .into_iter()
            .map(|armor| f64::from(armor.item.weight) * scale + base)
            .sum();

        Ok(value.clamp(0.0, 100.0))
    }
}
