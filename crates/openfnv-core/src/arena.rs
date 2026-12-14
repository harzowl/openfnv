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

    /// Index into the arena's slot vector. Slots are never reused.
    slot: usize,

    /// Generation compared on lookup to reject handles from removed values.
    generation: u32,

    /// Ties the handle to the stored type without owning it.
    marker: PhantomData<fn() -> T>,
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

/// One arena slot. A removed value leaves a tombstone and bumps the generation.
struct Slot<T> {
    /// Generation of the current value.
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

    /// Appends the value at the end of insertion order. The slot is never reused.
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
    pub fn iter(&self) -> impl Iterator<Item = (Handle<T>, &T)> {
        self.order
            .iter()
            .filter_map(|handle| self.get(*handle).map(|value| (*handle, value)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn three() -> (Arena<i32>, Handle<i32>, Handle<i32>, Handle<i32>) {
        let mut arena = Arena::new();
        let first = arena.insert(1);
        let second = arena.insert(2);
        let third = arena.insert(3);

        (arena, first, second, third)
    }

    #[test]
    fn inserts_and_reads_in_order() {
        let mut arena = Arena::new();
        let first = arena.insert("first");
        let second = arena.insert("second");

        assert_eq!(arena.get(first), Some(&"first"));
        assert_eq!(arena.get(second), Some(&"second"));
        assert_eq!(arena.len(), 2);
        assert!(!arena.is_empty());
    }

    #[test]
    fn iterates_in_insertion_order() {
        let (arena, first, second, third) = three();

        let order: Vec<_> = arena.iter().map(|(handle, _)| handle).collect();

        assert_eq!(order, [first, second, third]);
    }

    #[test]
    fn remove_invalidates_the_handle_and_keeps_order() {
        let (mut arena, first, second, third) = three();

        assert_eq!(arena.remove(second), Some(2));
        assert_eq!(arena.get(second), None);
        assert_eq!(arena.len(), 2);
        assert_eq!(
            arena.iter().map(|(_, value)| *value).collect::<Vec<_>>(),
            [1, 3]
        );
        assert_eq!(
            arena.iter().map(|(handle, _)| handle).collect::<Vec<_>>(),
            [first, third]
        );
    }

    #[test]
    fn removing_twice_returns_none() {
        let mut arena = Arena::new();
        let handle = arena.insert(1);

        assert_eq!(arena.remove(handle), Some(1));
        assert_eq!(arena.remove(handle), None);
    }

    #[test]
    fn a_forged_generation_does_not_read_the_value() {
        let mut arena = Arena::new();
        let handle = arena.insert(1);
        let forged = Handle {
            arena: handle.arena,
            slot: handle.slot,
            generation: handle.generation + 1,
            marker: PhantomData,
        };

        assert_eq!(arena.get(forged), None);
        assert_eq!(arena.remove(forged), None);
    }

    #[test]
    fn a_handle_from_another_arena_does_not_read_a_value() {
        let mut first = Arena::new();
        let mut second = Arena::new();
        let handle = first.insert(1);
        second.insert(2);

        assert_eq!(second.get(handle), None);
    }

    #[test]
    fn default_arena_is_empty() {
        let arena: Arena<u8> = Arena::default();

        assert!(arena.is_empty());
        assert_eq!(arena.len(), 0);
    }
}
