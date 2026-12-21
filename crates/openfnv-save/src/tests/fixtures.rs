//! Shared document fixture builders for save codec tests.

use openfnv_core::{FormId, Position, Radians};
use openfnv_data::{Rotation, Transform};

use crate::{
    SaveInventoryState, SavedInventory, SavedInventoryStack, SavedItemValue,
    SavedReferenceInventory,
};

/// Test transform shared by the document fixtures.
pub(super) fn sample_transform() -> Transform {
    Transform::new(
        Position::new(-67_912.0, 3054.0, 8358.0),
        Rotation::new(Radians::new(0.1), Radians::ZERO, Radians::new(2.25)),
    )
}

/// Builds sample dynamic inventory state for the document fixture.
pub(super) fn sample_inventory() -> SaveInventoryState {
    let stack = SavedInventoryStack {
        core: openfnv_data::InventoryStackCore {
            item: FormId::from_raw(0x0100_0800),
            state: openfnv_data::InventoryItemState::new(2, 0.75, true),
            owner: Some(FormId::from_raw(0x0100_0801)),
            leveled_item: Some(FormId::from_raw(0x0100_0802)),
        },
    };
    let inventory = SavedInventory {
        holder: FormId::from_raw(0x0000_0014),
        stacks: vec![stack],
    };
    let item_value = SavedItemValue {
        item: FormId::from_raw(0x0100_0800),
        amount: crate::ItemBaseValue { value: 999 },
    };
    let reference = SavedReferenceInventory {
        form: FormId::from_raw(0x0100_0803),
        barter_gold: Some(75),
        merchant_container: Some(FormId::from_raw(0x0100_0804)),
        minimal_use: Some(true),
    };

    SaveInventoryState {
        inventories: vec![inventory],
        item_values: vec![item_value],
        references: vec![reference],
        amount_sold_stolen: 50,
        pc_can_use_power_armor: true,
    }
}
