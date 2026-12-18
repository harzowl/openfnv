//! Runtime inventory stacks and container state.

use openfnv_core::FormId;
use openfnv_data::ContainerEntry;

/// One stack of an item held by a reference.
#[derive(Debug, Clone, PartialEq)]
pub struct InventoryStack {
    /// Base item form.
    pub item: FormId,

    /// Number of items in this stack.
    pub count: i32,

    /// Current condition fraction, where one is full health.
    pub condition: f32,

    /// Whether this stack is currently equipped.
    pub equipped: bool,

    /// Original owner form retained across some transfers.
    pub owner: Option<FormId>,
}

impl InventoryStack {
    /// Builds one stack with full health and no owner.
    #[must_use]
    pub const fn new(item: FormId, count: i32) -> Self {
        Self {
            item,
            count,
            condition: 1.0,
            equipped: false,
            owner: None,
        }
    }
}

/// Mutable inventory owned by one reference.
#[derive(Clone, Default)]
pub(crate) struct InventoryState {
    /// Item stacks in insertion order.
    stacks: Vec<InventoryStack>,
}

impl InventoryState {
    /// Seeds runtime inventory from a container's base entries.
    pub(crate) fn from_entries(entries: &[ContainerEntry]) -> Self {
        let stacks = entries
            .iter()
            .filter(|entry| entry.count > 0)
            .map(|entry| InventoryStack {
                item: entry.item,
                count: entry.count,
                condition: entry.condition.unwrap_or(1.0),
                equipped: false,
                owner: entry.owner,
            })
            .collect();

        Self { stacks }
    }

    /// Returns the item stacks in insertion order.
    pub(crate) fn stacks(&self) -> &[InventoryStack] {
        &self.stacks
    }

    /// Sums all stack counts for one base item.
    pub(crate) fn item_count(&self, item: FormId) -> i32 {
        self.stacks
            .iter()
            .filter(|stack| stack.item == item && stack.count > 0)
            .fold(0i32, |total, stack| total.saturating_add(stack.count))
    }

    /// Adds one stack, merging matching condition and ownership.
    pub(crate) fn add(&mut self, stack: InventoryStack) {
        if stack.count <= 0 {
            return;
        }

        if let Some(existing) = self.stacks.iter_mut().find(|existing| {
            existing.item == stack.item
                && existing.owner == stack.owner
                && existing.condition.to_bits() == stack.condition.to_bits()
        }) {
            existing.count = existing.count.saturating_add(stack.count);

            return;
        }

        self.stacks.push(stack);
    }

    /// Removes up to `count` items and returns the removed quantity.
    pub(crate) fn remove(&mut self, item: FormId, count: i32) -> i32 {
        if count <= 0 {
            return 0;
        }

        let mut remaining = count;
        let mut removed = 0;

        for stack in &mut self.stacks {
            if stack.item != item || stack.count <= 0 || remaining <= 0 {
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
