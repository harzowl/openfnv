//! Runtime inventory stacks and container state.

use std::ops::{Deref, DerefMut};

use openfnv_core::FormId;
use openfnv_data::{InventoryItemState, InventoryStackCore};
use openfnv_world::World;

use crate::vm::locals::Locals;

/// Full-health condition fraction for a new inventory stack.
const DEFAULT_CONDITION: f32 = 1.0;

/// One stack of an item held by a reference.
#[derive(Debug, Clone, PartialEq)]
pub struct InventoryStack {
    /// Shared item, count, condition, equipment and source links.
    pub core: InventoryStackCore,

    /// Per-stack locals when the base item carries an attached script.
    pub(crate) script_locals: Option<Locals>,
}

impl Deref for InventoryStack {
    type Target = InventoryStackCore;

    fn deref(&self) -> &Self::Target {
        &self.core
    }
}

impl DerefMut for InventoryStack {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.core
    }
}

#[bon::bon]
impl InventoryStack {
    /// Builds one runtime stack from decoded inventory fields.
    #[builder(start_fn = builder, finish_fn = build)]
    pub fn new(
        item: FormId,
        count: i32,

        #[builder(default = DEFAULT_CONDITION)] condition: f32,

        #[builder(default = false)] equipped: bool,

        #[builder(required)] owner: Option<FormId>,

        #[builder(required)] leveled_item: Option<FormId>,
    ) -> Self {
        Self {
            core: InventoryStackCore {
                item,
                state: InventoryItemState::new(count, condition, equipped),
                owner,
                leveled_item,
            },
            script_locals: None,
        }
    }

    /// Attaches initial local values when the item base has a loaded script.
    pub(crate) fn ensure_script_locals(&mut self, world: &World) {
        if self.script_locals.is_some() {
            return;
        }

        let Some(script_form) = world.script_attachment(self.item) else {
            return;
        };
        let Some(script) = world.script_by_form(script_form) else {
            return;
        };

        self.script_locals = Some(Locals::from_script(script));
    }

    /// Returns this stack's item script locals, when attached.
    pub(crate) const fn script_locals(&self) -> Option<&Locals> {
        self.script_locals.as_ref()
    }
}

/// Saved inventory-related fields for one reference override.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ReferenceInventorySnapshot {
    /// Barter gold override set by scripts.
    pub barter_gold: Option<i32>,

    /// Merchant container reference override.
    pub merchant_container: Option<FormId>,

    /// Door minimal-use flag override.
    pub minimal_use: Option<bool>,
}

/// Saved runtime inventory stacks for one holder reference.
#[derive(Debug, Clone, PartialEq)]
pub struct InventoryHolderSnapshot {
    /// Reference form that owns these runtime inventory stacks.
    pub holder: FormId,

    /// Item stacks in insertion order, including condition and ownership data.
    pub stacks: Vec<InventoryStack>,
}

/// Overridden base value stored by `SetItemValue` or `ModItemValue`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ItemBaseValue {
    /// Replacement base value in bottle caps.
    pub value: i32,
}

impl Deref for ItemBaseValue {
    type Target = i32;

    fn deref(&self) -> &Self::Target {
        &self.value
    }
}

/// Saved base item value override for one item form.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ItemValueSnapshot {
    /// Item base form whose value was overridden.
    pub item: FormId,

    /// Overridden base value.
    pub amount: ItemBaseValue,
}

/// Saved inventory-related overrides for one placed reference.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReferenceInventoryEntry {
    /// Reference form that owns these inventory-related overrides.
    pub form: FormId,

    /// Barter gold, merchant container and minimal-use override set.
    pub overrides: ReferenceInventorySnapshot,
}

/// Serializable snapshot of dynamic inventory state owned by a script runtime.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct InventorySnapshot {
    /// Runtime inventory stacks keyed by holder form.
    pub inventories: Vec<InventoryHolderSnapshot>,

    /// Item base value overrides keyed by item form.
    pub item_values: Vec<ItemValueSnapshot>,

    /// Inventory-specific reference overrides keyed by reference form.
    pub references: Vec<ReferenceInventoryEntry>,

    /// Cumulative value of stolen goods sold by the player.
    pub amount_sold_stolen: i32,

    /// Whether the player can use power armor.
    pub pc_can_use_power_armor: bool,
}

/// Mutable inventory owned by one reference.
#[derive(Clone, Default)]
pub(crate) struct InventoryState {
    /// Item stacks in insertion order.
    stacks: Vec<InventoryStack>,
}

impl InventoryState {
    /// Builds an inventory from already resolved stacks.
    pub(crate) fn from_stacks(stacks: Vec<InventoryStack>) -> Self {
        Self { stacks }
    }

    /// Returns the item stacks in insertion order.
    pub(crate) fn stacks(&self) -> &[InventoryStack] {
        &self.stacks
    }

    /// Returns mutable item stacks in insertion order.
    pub(crate) fn stacks_mut(&mut self) -> &mut Vec<InventoryStack> {
        &mut self.stacks
    }

    /// Sums all stack counts for one base item.
    pub(crate) fn item_count(&self, item: FormId) -> i32 {
        self.stacks
            .iter()
            .filter(|stack| stack.item == item && stack.count > 0)
            .fold(0i32, |total, stack| total.saturating_add(stack.count))
    }

    /// Sums all stack counts resolved from one leveled list form.
    pub(crate) fn source_count(&self, source: FormId) -> i32 {
        self.stacks
            .iter()
            .filter(|stack| stack.leveled_item == Some(source) && stack.count > 0)
            .fold(0i32, |total, stack| total.saturating_add(stack.count))
    }

    /// Adds one stack, merging matching condition, ownership and leveled source.
    pub(crate) fn add(&mut self, stack: InventoryStack) {
        if stack.count <= 0 {
            return;
        }

        if let Some(existing) = self.stacks.iter_mut().find(|existing| {
            existing.item == stack.item
                && existing.owner == stack.owner
                && existing.leveled_item == stack.leveled_item
                && existing.condition.to_bits() == stack.condition.to_bits()
                && existing.script_locals == stack.script_locals
        }) {
            existing.count = existing.count.saturating_add(stack.count);

            return;
        }

        self.stacks.push(stack);
    }

    /// Removes up to `count` items by base item form.
    pub(crate) fn remove(&mut self, item: FormId, count: i32) -> i32 {
        self.remove_matching(count, |stack| stack.item == item)
    }

    /// Removes up to `count` stacks that were resolved from one leveled list.
    pub(crate) fn remove_by_source(&mut self, source: FormId, count: i32) -> i32 {
        self.remove_matching(count, |stack| stack.leveled_item == Some(source))
    }

    /// Removes up to `count` items accepted by a predicate.
    fn remove_matching(
        &mut self,
        count: i32,
        mut matches: impl FnMut(&InventoryStack) -> bool,
    ) -> i32 {
        if count <= 0 {
            return 0;
        }

        let mut remaining = count;
        let mut removed = 0;

        for stack in &mut self.stacks {
            if stack.count <= 0 || remaining <= 0 || !matches(stack) {
                continue;
            }

            let take = stack.count.min(remaining);
            stack.count -= take;
            remaining -= take;
            removed += take;
        }

        self.stacks.retain(|stack| stack.count > 0);

        removed
    }

    /// Marks the first matching stack as equipped or unequipped.
    ///
    /// When equipping, other stacks accepted by `conflicts` are unequipped so
    /// one biped slot or weapon hand is never worn twice.
    pub(crate) fn equip_with(
        &mut self,
        item: FormId,
        equipped: bool,
        mut conflicts: impl FnMut(&InventoryStack) -> bool,
    ) -> bool {
        let Some(index) = self
            .stacks
            .iter()
            .position(|stack| stack.item == item && stack.count > 0)
        else {
            return false;
        };

        if equipped {
            for (slot, stack) in self.stacks.iter_mut().enumerate() {
                if slot != index && stack.equipped && conflicts(stack) {
                    stack.equipped = false;
                }
            }
        }

        if let Some(stack) = self.stacks.get_mut(index) {
            stack.equipped = equipped;
        }

        true
    }

    /// Returns whether any positive stack of the item is equipped.
    pub(crate) fn is_equipped(&self, item: FormId) -> bool {
        self.stacks
            .iter()
            .any(|stack| stack.item == item && stack.count > 0 && stack.equipped)
    }

    /// Removes all stacks and returns them in insertion order.
    pub(crate) fn take_all(&mut self) -> Vec<InventoryStack> {
        std::mem::take(&mut self.stacks)
    }

    /// Returns the number of positive stacks.
    pub(crate) fn stack_count(&self) -> usize {
        self.stacks.iter().filter(|stack| stack.count > 0).count()
    }
}
