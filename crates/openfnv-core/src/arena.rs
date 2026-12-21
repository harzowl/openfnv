//! Typed generational handles and insertion-ordered arenas.

use std::fmt;
use std::hash::{Hash, Hasher};
use std::marker::PhantomData;
use std::sync::atomic::{AtomicU64, Ordering};

/// Source of unique arena identifiers.
static NEXT_ARENA_ID: AtomicU64 = AtomicU64::new(1);

/// Identifies one value in one arena without borrowing it.
///
/// The generation invalidates handles to removed values. A handle is only
/// valid for the arena and value it was created for.
pub struct Handle<T> {
    /// Arena that created the handle; a handle from another arena always misses.
    arena: u64,

    /// Index into the arena's slot vector.
    ///
    /// Slots are never reused, so the index stays valid for the lifetime of the
    /// arena.
    slot: usize,

    /// Generation compared on lookup to reject handles from removed values.
    generation: u32,

    /// Ties the handle to the stored type without owning it.
    marker: PhantomData<fn() -> T>,
}

impl<T> Handle<T> {
    /// Returns the insertion slot within the owning arena.
    ///
    /// Slots are monotonic because they are never reused, so sorting handles
    /// from one arena by this value reproduces insertion order.
    #[must_use]
    pub const fn slot(self) -> usize {
        self.slot
    }
}

impl<T> Clone for Handle<T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T> Copy for Handle<T> {}

impl<T> PartialEq for Handle<T> {
    fn eq(&self, other: &Self) -> bool {
        self.arena == other.arena && self.slot == other.slot && self.generation == other.generation
    }
}

impl<T> Eq for Handle<T> {}

impl<T> Hash for Handle<T> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.arena.hash(state);
        self.slot.hash(state);
        self.generation.hash(state);
    }
}

impl<T> fmt::Debug for Handle<T> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "{}:{}:{}",
            self.arena, self.slot, self.generation
        )
    }
}

/// One arena slot that stores a value or its tombstone.
///
/// Removing a value leaves a tombstone and bumps the generation.
struct Slot<T> {
    /// Version that rejects handles from earlier values in this slot.
    ///
    /// Removal or replacement bumps the generation so a stale handle cannot
    /// read the new occupant of the same slot.
    generation: u32,

    /// The value, or `None` after removal.
    value: Option<T>,
}

/// An insertion-ordered arena addressed by generational handles.
///
/// Slots are never reused. Removing a value leaves a tombstone and invalidates
/// its handle; a later insert receives a new slot. Iteration follows insertion
/// order and skips removed values.
pub struct Arena<T> {
    /// Identifier carried by every handle this arena creates.
    id: u64,

    /// Slot storage, including tombstones.
    slots: Vec<Slot<T>>,

    /// Live handles in insertion order.
    order: Vec<Handle<T>>,
}

impl<T> Default for Arena<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> Arena<T> {
    /// Empty arena whose identifier keeps foreign handles from matching.
    #[must_use]
    pub fn new() -> Self {
        Self {
            id: NEXT_ARENA_ID.fetch_add(1, Ordering::Relaxed),
            slots: Vec::new(),
            order: Vec::new(),
        }
    }

    /// Appends the value at the end of insertion order.
    ///
    /// The slot is never reused; removing it later leaves a tombstone.
    pub fn insert(&mut self, value: T) -> Handle<T> {
        let handle = Handle {
            arena: self.id,
            slot: self.slots.len(),
            generation: 0,
            marker: PhantomData,
        };

        self.slots.push(Slot {
            generation: handle.generation,
            value: Some(value),
        });
        self.order.push(handle);

        handle
    }

    /// Returns the slot only when the handle belongs to this arena and generation.
    fn slot(&self, handle: Handle<T>) -> Option<&Slot<T>> {
        if handle.arena != self.id {
            return None;
        }

        let slot = self.slots.get(handle.slot)?;

        (slot.generation == handle.generation).then_some(slot)
    }

    /// Returns the slot mutably under the same arena and generation checks.
    fn slot_mut(&mut self, handle: Handle<T>) -> Option<&mut Slot<T>> {
        if handle.arena != self.id {
            return None;
        }

        let slot = self.slots.get_mut(handle.slot)?;

        (slot.generation == handle.generation).then_some(slot)
    }

    /// Returns `None` for a stale handle or one from another arena.
    #[must_use]
    pub fn get(&self, handle: Handle<T>) -> Option<&T> {
        self.slot(handle)?.value.as_ref()
    }

    /// Returns `None` for a stale handle or one from another arena.
    pub fn get_mut(&mut self, handle: Handle<T>) -> Option<&mut T> {
        self.slot_mut(handle)?.value.as_mut()
    }

    /// Removes a value and invalidates its handle.
    ///
    /// Returns `None` when the handle is stale or already removed.
    pub fn remove(&mut self, handle: Handle<T>) -> Option<T> {
        let slot = self.slot_mut(handle)?;
        let value = slot.value.take();
        slot.generation = slot.generation.wrapping_add(1);
        self.order.retain(|entry| *entry != handle);

        value
    }

    /// Counts live values only; tombstones do not contribute.
    #[must_use]
    pub fn len(&self) -> usize {
        self.order.len()
    }

    /// True once every inserted value has been removed.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.order.is_empty()
    }

    /// Iterates live values in insertion order, skipping removed slots.
    pub fn iter(&self) -> impl Iterator<Item = ArenaEntry<'_, T>> {
        self.order.iter().filter_map(|handle| {
            self.get(*handle).map(|value| ArenaEntry {
                handle: *handle,
                value: ArenaValue { value },
            })
        })
    }
}

/// One live value borrowed from an arena slot.
#[derive(Debug)]
pub struct ArenaValue<'a, T> {
    /// Borrowed value stored in the slot.
    value: &'a T,
}

impl<'a, T> ArenaValue<'a, T> {
    /// Returns the borrowed value.
    #[must_use]
    pub const fn get(self) -> &'a T {
        self.value
    }
}

impl<T> Clone for ArenaValue<'_, T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T> Copy for ArenaValue<'_, T> {}

/// One live arena value borrowed together with the handle that addresses it.
#[derive(Debug)]
pub struct ArenaEntry<'a, T> {
    /// Handle identifying the live slot and its generation.
    pub handle: Handle<T>,

    /// Borrowed value stored in that slot.
    pub value: ArenaValue<'a, T>,
}

#[cfg(test)]
mod tests;
