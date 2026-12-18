//! Conversion between runtime inventory snapshots and saved inventory state.

use openfnv_obscript::{InventorySnapshot, InventoryStack, ReferenceInventorySnapshot};
use openfnv_save::{
    SaveInventoryState, SavedInventory, SavedInventoryStack, SavedItemValue,
    SavedReferenceInventory,
};

/// Converts runtime inventory state into the save document representation.
pub(super) fn save_inventory(snapshot: &InventorySnapshot) -> SaveInventoryState {
    SaveInventoryState {
        inventories: snapshot
            .inventories
            .iter()
            .map(|(holder, stacks)| SavedInventory {
                holder: *holder,
                stacks: stacks.iter().map(save_stack).collect(),
            })
            .collect(),
        item_values: snapshot
            .item_values
            .iter()
            .map(|(item, value)| SavedItemValue {
                item: *item,
                value: *value,
            })
            .collect(),
        references: snapshot
            .references
            .iter()
            .map(|(form, state)| save_reference(*form, state))
            .collect(),
        amount_sold_stolen: snapshot.amount_sold_stolen,
        pc_can_use_power_armor: snapshot.pc_can_use_power_armor,
    }
}

/// Converts one runtime stack into its saved fields.
fn save_stack(stack: &InventoryStack) -> SavedInventoryStack {
    SavedInventoryStack {
        item: stack.item,
        count: stack.count,
        condition: stack.condition,
        equipped: stack.equipped,
        owner: stack.owner,
        leveled_item: stack.leveled_item,
    }
}

/// Converts one runtime reference override into saved fields.
fn save_reference(
    form: openfnv_core::FormId,
    state: &ReferenceInventorySnapshot,
) -> SavedReferenceInventory {
    SavedReferenceInventory {
        form,
        barter_gold: state.barter_gold,
        merchant_container: state.merchant_container,
        minimal_use: state.minimal_use,
    }
}

/// Converts saved inventory state back into a runtime snapshot.
pub(super) fn restore_inventory(saved: &SaveInventoryState) -> InventorySnapshot {
    InventorySnapshot {
        inventories: saved
            .inventories
            .iter()
            .map(|inventory| {
                (
                    inventory.holder,
                    inventory.stacks.iter().map(restore_stack).collect(),
                )
            })
            .collect(),
        item_values: saved
            .item_values
            .iter()
            .map(|item| (item.item, item.value))
            .collect(),
        references: saved
            .references
            .iter()
            .map(|reference| {
                (
                    reference.form,
                    ReferenceInventorySnapshot {
                        barter_gold: reference.barter_gold,
                        merchant_container: reference.merchant_container,
                        minimal_use: reference.minimal_use,
                    },
                )
            })
            .collect(),
        amount_sold_stolen: saved.amount_sold_stolen,
        pc_can_use_power_armor: saved.pc_can_use_power_armor,
    }
}

/// Converts one saved stack back into runtime stack state.
fn restore_stack(stack: &SavedInventoryStack) -> InventoryStack {
    InventoryStack {
        item: stack.item,
        count: stack.count,
        condition: stack.condition,
        equipped: stack.equipped,
        owner: stack.owner,
        leveled_item: stack.leveled_item,
    }
}
