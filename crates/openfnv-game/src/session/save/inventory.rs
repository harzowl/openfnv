//! Conversion between runtime inventory snapshots and saved inventory state.

use openfnv_obscript::{
    InventoryHolderSnapshot, InventorySnapshot, InventoryStack, ItemValueSnapshot,
    ReferenceInventoryEntry, ReferenceInventorySnapshot,
};
use openfnv_save::{
    SaveInventoryState, SavedInventory, SavedInventoryStack, SavedItemValue,
    SavedReferenceInventory,
};

/// Converts runtime inventory state into the save document representation.
pub(crate) fn save_inventory(snapshot: &InventorySnapshot) -> SaveInventoryState {
    SaveInventoryState {
        inventories: snapshot
            .inventories
            .iter()
            .map(|entry| SavedInventory {
                holder: entry.holder,
                stacks: entry.stacks.iter().map(save_stack).collect(),
            })
            .collect(),
        item_values: snapshot
            .item_values
            .iter()
            .map(|entry| SavedItemValue {
                item: entry.item,
                amount: openfnv_save::ItemBaseValue {
                    value: *entry.amount,
                },
            })
            .collect(),
        references: snapshot.references.iter().map(save_reference).collect(),
        amount_sold_stolen: snapshot.amount_sold_stolen,
        pc_can_use_power_armor: snapshot.pc_can_use_power_armor,
    }
}

/// Converts one runtime stack into its saved fields.
fn save_stack(stack: &InventoryStack) -> SavedInventoryStack {
    SavedInventoryStack {
        core: openfnv_data::InventoryStackCore {
            item: stack.item,
            state: openfnv_data::InventoryItemState::new(
                stack.count,
                stack.condition,
                stack.equipped,
            ),
            owner: stack.owner,
            leveled_item: stack.leveled_item,
        },
    }
}

/// Converts one runtime reference override into saved fields.
fn save_reference(entry: &ReferenceInventoryEntry) -> SavedReferenceInventory {
    SavedReferenceInventory {
        form: entry.form,
        barter_gold: entry.overrides.barter_gold,
        merchant_container: entry.overrides.merchant_container,
        minimal_use: entry.overrides.minimal_use,
    }
}

/// Converts saved inventory state back into a runtime snapshot.
pub(crate) fn restore_inventory(saved: &SaveInventoryState) -> InventorySnapshot {
    InventorySnapshot {
        inventories: saved
            .inventories
            .iter()
            .map(|inventory| InventoryHolderSnapshot {
                holder: inventory.holder,
                stacks: inventory.stacks.iter().map(restore_stack).collect(),
            })
            .collect(),
        item_values: saved
            .item_values
            .iter()
            .map(|item| ItemValueSnapshot {
                item: item.item,
                amount: openfnv_obscript::ItemBaseValue { value: item.value },
            })
            .collect(),
        references: saved
            .references
            .iter()
            .map(|reference| ReferenceInventoryEntry {
                form: reference.form,
                overrides: ReferenceInventorySnapshot {
                    barter_gold: reference.barter_gold,
                    merchant_container: reference.merchant_container,
                    minimal_use: reference.minimal_use,
                },
            })
            .collect(),
        amount_sold_stolen: saved.amount_sold_stolen,
        pc_can_use_power_armor: saved.pc_can_use_power_armor,
    }
}

/// Converts one saved stack back into runtime stack state.
fn restore_stack(stack: &SavedInventoryStack) -> InventoryStack {
    InventoryStack::builder()
        .item(stack.item)
        .count(stack.count)
        .condition(stack.condition)
        .equipped(stack.equipped)
        .owner(stack.owner)
        .leveled_item(stack.leveled_item)
        .build()
}
