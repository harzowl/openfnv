//! Inventory stack state shared by runtime inventories and save records.

use std::ops::{Deref, DerefMut};

use openfnv_core::FormId;

/// Default full-health condition fraction for a new inventory stack.
const DEFAULT_CONDITION: f32 = 1.0;

/// Count, condition and equipment state of one inventory stack.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct InventoryItemState {
    /// Number of items in this stack.
    pub count: i32,

    /// Current condition fraction, where one is full health.
    pub condition: f32,

    /// Whether this stack is currently equipped.
    pub equipped: bool,
}

impl Default for InventoryItemState {
    fn default() -> Self {
        Self {
            count: 0,
            condition: DEFAULT_CONDITION,
            equipped: false,
        }
    }
}

impl InventoryItemState {
    /// Builds one stack state from its count, condition and equipment flag.
    #[must_use]
    pub const fn new(count: i32, condition: f32, equipped: bool) -> Self {
        Self {
            count,
            condition,
            equipped,
        }
    }

    /// Returns whether the stored condition is a finite value.
    #[must_use]
    pub fn has_valid_condition(&self) -> bool {
        self.condition.is_finite()
    }
}

/// Identity, state and source links shared by runtime and saved inventory stacks.
#[derive(Debug, Clone, PartialEq)]
pub struct InventoryStackCore {
    /// Form of the stacked item recorded by the inventory source.
    pub item: FormId,

    /// Count, condition and equipment state.
    pub state: InventoryItemState,

    /// Original owner form retained across some transfers.
    pub owner: Option<FormId>,

    /// Originating leveled item list when resolved from an `LVLI`.
    pub leveled_item: Option<FormId>,
}

impl Default for InventoryStackCore {
    fn default() -> Self {
        Self {
            item: FormId::from_raw(0),
            state: InventoryItemState::default(),
            owner: None,
            leveled_item: None,
        }
    }
}

impl Deref for InventoryStackCore {
    type Target = InventoryItemState;

    fn deref(&self) -> &Self::Target {
        &self.state
    }
}

impl DerefMut for InventoryStackCore {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.state
    }
}
