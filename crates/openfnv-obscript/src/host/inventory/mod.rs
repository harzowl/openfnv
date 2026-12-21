//! Inventory, equipment and container command host implementation.

use openfnv_core::FormId;
use openfnv_data::{Item, ItemKind, RecordKind};

use super::super::error::ScriptError;
use super::super::host::{InventoryHost, TypedItemFilter};
use super::super::inventory::{InventoryStack, InventoryState};
use super::{HostAdapter, PLAYER_REFERENCE};
use forms::{DEFAULT_CLOTHING_ARMOR_SCALE, barter_value, item_forms, setting_float};
use leveled::LeveledContext;

mod forms;
mod host_impl;
mod leveled;

pub(crate) use forms::ensure_inventory;

/// One equipped armor item record paired with its runtime stack.
struct EquippedArmor {
    /// Armor item record supplying rating, slots and weight.
    item: Item,

    /// Runtime stack supplying condition and count.
    stack: InventoryStack,
}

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

    /// Ensures one holder has a seeded runtime inventory.
    fn seed_inventory(&mut self, form: FormId) -> Result<(), ScriptError> {
        self.require_holder(form)?;
        ensure_inventory(self.world, self.shared, form, self.view.player_level.max(1));

        Ok(())
    }

    /// Returns a clone of one holder's seeded runtime inventory.
    fn inventory_state(&mut self, form: FormId) -> Result<InventoryState, ScriptError> {
        self.seed_inventory(form)?;

        Ok(self
            .shared
            .inventory_state
            .inventories
            .get(&form)
            .cloned()
            .unwrap_or_default())
    }

    /// Returns mutable runtime inventory, seeding from the base container once.
    fn inventory_mut(&mut self, form: FormId) -> Result<&mut InventoryState, ScriptError> {
        self.seed_inventory(form)?;

        Ok(self
            .shared
            .inventory_state
            .inventories
            .entry(form)
            .or_default())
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

    /// Returns the equipped armor stacks for a reference.
    fn equipped_armor(&mut self, owner: FormId) -> Result<Vec<EquippedArmor>, ScriptError> {
        let stacks = self.inventory_state(owner)?.stacks().to_vec();

        Ok(stacks
            .into_iter()
            .filter(|stack| stack.equipped && stack.count > 0)
            .filter_map(|stack| {
                let item = self.world.item_by_form(stack.item)?.clone();

                (item.kind == ItemKind::Armor).then_some(EquippedArmor { item, stack })
            })
            .collect())
    }

    /// Builds stacks for one AddItem argument, resolving leveled lists.
    fn resolve_added_stacks(
        &mut self,
        item: FormId,
        count: i32,
        condition: Option<f32>,
    ) -> Vec<InventoryStack> {
        let level = self.view.player_level.max(1);
        let health = condition.map(|value| value.clamp(0.0, 1.0));
        let forms = item_forms(self.world, item);
        let mut stacks = Vec::new();

        for form in forms {
            if self.world.leveled_item_by_form(form).is_some() {
                let resolved = LeveledContext {
                    world: self.world,
                    globals: &self.shared.global_vars.globals,
                    random: &mut self.shared.clock.random,
                }
                .resolve(form, level, count, form);

                for mut stack in resolved {
                    if let Some(health) = health {
                        stack.condition = health;
                    }

                    stacks.push(stack);
                }
            } else if self.world.item_by_form(form).is_some() {
                stacks.push(
                    InventoryStack::builder()
                        .item(form)
                        .count(count)
                        .condition(health.unwrap_or(1.0))
                        .equipped(false)
                        .owner(None)
                        .leveled_item(None)
                        .build(),
                );
            }
        }

        for stack in &mut stacks {
            stack.ensure_script_locals(self.world);
        }

        stacks
    }
}
