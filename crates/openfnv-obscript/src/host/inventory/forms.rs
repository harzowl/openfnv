//! Inventory form-list expansion, base container seeding and settings helpers.

use std::collections::{BTreeMap, HashSet};

use openfnv_core::FormId;
use openfnv_data::ItemKind;
use openfnv_world::World;

use super::super::super::inventory::{InventoryStack, InventoryState};
use super::super::super::random::RandomGenerator;
use super::super::super::state::SharedState;
use super::leveled::LeveledContext;

/// Default armor-weight scale when `fClothingArmorScale` is absent.
pub(super) const DEFAULT_CLOTHING_ARMOR_SCALE: f32 = 0.25;

/// Expands one item, leveled-list or form-list form into concrete forms.
pub(crate) fn item_forms(world: &World, form: FormId) -> Vec<FormId> {
    let mut forms = Vec::new();
    let mut seen = HashSet::new();
    push_item_forms(world, form, &mut forms, &mut seen);

    forms
}

/// Recursively appends item, leveled-list and form-list forms.
fn push_item_forms(
    world: &World,
    form: FormId,
    forms: &mut Vec<FormId>,
    seen: &mut HashSet<FormId>,
) {
    if !seen.insert(form) {
        return;
    }

    if world.item_by_form(form).is_some() || world.leveled_item_by_form(form).is_some() {
        forms.push(form);

        return;
    }

    if let Some(list) = world.form_list_by_form(form) {
        for entry in &list.forms {
            push_item_forms(world, *entry, forms, seen);
        }
    }
}

impl InventoryState {
    /// Seeds a holder's inventory from its base container record.
    pub(crate) fn seed_base(
        world: &World,
        form: FormId,
        level: u32,
        random: &mut RandomGenerator,
        globals: &BTreeMap<FormId, f32>,
    ) -> Self {
        let Some(handle) = world.form(form) else {
            return Self::default();
        };
        let base = world
            .reference_by_form(handle)
            .and_then(|reference| world.reference(reference))
            .map_or(form, |reference| reference.data().base);
        let Some(item) = world.item_by_form(base) else {
            return Self::default();
        };

        if item.kind != ItemKind::Container {
            return Self::default();
        }

        let entries = item.contained_items.clone();
        let mut stacks = Vec::new();
        let mut context = LeveledContext {
            world,
            globals,
            random,
        };

        for entry in entries {
            if entry.count <= 0 {
                continue;
            }

            if world.leveled_item_by_form(entry.item).is_some() {
                let mut resolved = context.resolve(entry.item, level, entry.count, entry.item);
                apply_base_entry(&mut resolved, &entry);
                stacks.extend(resolved);
            } else if world.item_by_form(entry.item).is_some() {
                stacks.push(
                    InventoryStack::builder()
                        .item(entry.item)
                        .count(entry.count)
                        .condition(entry.condition.unwrap_or(1.0))
                        .equipped(false)
                        .owner(entry.owner)
                        .leveled_item(None)
                        .build(),
                );
            }
        }

        for stack in &mut stacks {
            stack.ensure_script_locals(world);
        }

        Self::from_stacks(stacks)
    }
}

/// Applies a base container entry's condition and ownership to resolved stacks.
fn apply_base_entry(stacks: &mut [InventoryStack], entry: &openfnv_data::ContainerEntry) {
    for stack in stacks {
        if let Some(condition) = entry.condition {
            stack.condition = condition;
        }

        if entry.owner.is_some() {
            stack.owner = entry.owner;
        }
    }
}

/// Ensures one holder has a cached runtime inventory, seeding from its base.
pub(crate) fn ensure_inventory(world: &World, shared: &mut SharedState, form: FormId, level: u32) {
    if shared.inventory_state.inventories.contains_key(&form) {
        return;
    }

    let base = InventoryState::seed_base(
        world,
        form,
        level,
        &mut shared.clock.random,
        &shared.global_vars.globals,
    );
    shared.inventory_state.inventories.insert(form, base);
}

/// Returns a reference's barter gold override or base actor value.
pub(super) fn barter_value(world: &World, shared: &SharedState, form: FormId) -> i32 {
    if let Some(value) = shared
        .reference_state
        .references
        .get(&form)
        .and_then(|state| state.extra.barter_gold)
    {
        return value;
    }

    let Some(handle) = world.form(form) else {
        return 0;
    };
    let base = world
        .reference_by_form(handle)
        .and_then(|handle| world.reference(handle))
        .map(|reference| reference.data().base);

    base.and_then(|base| world.actor_base_by_form(base))
        .map_or(0, |actor| i32::from(actor.barter_gold))
}

/// Reads a float game setting with a fallback when absent or non-finite.
pub(super) fn setting_float(world: &World, name: &str, fallback: f32) -> f32 {
    match world.game_setting_float(name) {
        Some(value) if value.is_finite() => value,
        _ => fallback,
    }
}
