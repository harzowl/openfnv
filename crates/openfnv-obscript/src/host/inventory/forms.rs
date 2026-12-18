//! Inventory form-list expansion and base container helpers.

use std::collections::HashSet;

use openfnv_core::FormId;
use openfnv_data::ItemKind;
use openfnv_world::World;

use super::super::super::inventory::{InventoryStack, InventoryState};
use super::super::super::state::SharedState;

/// Default armor-weight scale when `fClothingArmorScale` is absent.
pub(super) const DEFAULT_CLOTHING_ARMOR_SCALE: f32 = 0.25;

/// Expands one item or form-list form into concrete item base forms.
pub(crate) fn item_forms(world: &World, form: FormId) -> Vec<FormId> {
    let mut forms = Vec::new();
    let mut seen = HashSet::new();
    push_item_forms(world, form, &mut forms, &mut seen);

    forms
}

/// Recursively appends item forms from one item or form list.
fn push_item_forms(
    world: &World,
    form: FormId,
    forms: &mut Vec<FormId>,
    seen: &mut HashSet<FormId>,
) {
    if !seen.insert(form) {
        return;
    }

    if world.item_by_form(form).is_some() {
        forms.push(form);

        return;
    }

    if let Some(list) = world.form_list_by_form(form) {
        for entry in &list.forms {
            push_item_forms(world, *entry, forms, seen);
        }
    }
}

/// Returns an item-form container's default runtime inventory.
pub(crate) fn base_inventory(world: &World, form: FormId) -> InventoryState {
    let Some(handle) = world.form(form) else {
        return InventoryState::default();
    };
    let base = world
        .reference_by_form(handle)
        .and_then(|reference| world.reference(reference))
        .map_or(form, |reference| reference.data().base);
    let Some(item) = world.item_by_form(base) else {
        return InventoryState::default();
    };

    if item.kind != ItemKind::Container {
        return InventoryState::default();
    }

    InventoryState::from_entries(&item.contained_items)
}

/// Returns a reference's current inventory, seeding from its base container.
pub(crate) fn inventory_snapshot(
    world: &World,
    shared: &SharedState,
    form: FormId,
) -> Vec<InventoryStack> {
    if let Some(inventory) = shared.inventories.get(&form) {
        return inventory.stacks().to_vec();
    }

    base_inventory(world, form).stacks().to_vec()
}

/// Returns the effective inventory state, seeding a copy from the base container.
pub(super) fn shared_inventory(
    world: &World,
    shared: &SharedState,
    form: FormId,
) -> InventoryState {
    if let Some(inventory) = shared.inventories.get(&form) {
        return inventory.clone();
    }

    base_inventory(world, form)
}

/// Reads a float game setting with a fallback when absent or non-finite.
pub(super) fn setting_float(world: &World, name: &str, fallback: f32) -> f32 {
    match world.game_setting_float(name) {
        Some(value) if value.is_finite() => value,
        _ => fallback,
    }
}
