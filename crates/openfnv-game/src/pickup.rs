//! Loose world items and the references the player has taken.

use std::collections::BTreeSet;

use bevy::prelude::*;
use openfnv_engine::ColliderHandle;
use openfnv_formats::FormId;

use crate::containers::InventoryKind;

/// A loose item reference that can be picked up.
#[derive(Debug, Clone, Component)]
pub struct WorldItem {
    /// The reference FormID.
    pub reference: FormId,

    /// The item base FormID.
    pub item: FormId,

    /// The display label from the base record.
    pub label: String,

    /// Unit weight from the base record.
    pub weight: f32,

    /// How the item is used.
    pub kind: InventoryKind,

    /// Spawned model roots to remove with the pickup.
    pub roots: Vec<Entity>,

    /// Static colliders owned by the model roots.
    pub colliders: Vec<ColliderHandle>,
}

/// References the player has picked up.
#[derive(Debug, Default, Resource)]
pub struct PickedUpItems {
    references: BTreeSet<FormId>,
}

impl PickedUpItems {
    /// Returns whether one reference has been taken.
    #[must_use]
    pub fn contains(&self, reference: FormId) -> bool {
        self.references.contains(&reference)
    }

    /// Records one taken reference.
    pub fn insert(&mut self, reference: FormId) {
        self.references.insert(reference);
    }

    /// Returns every taken reference for a save.
    #[must_use]
    pub fn snapshot(&self) -> Vec<FormId> {
        self.references.iter().copied().collect()
    }

    /// Replaces every taken reference from a save.
    pub fn restore(&mut self, references: Vec<FormId>) {
        self.references = references.into_iter().collect();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn taken_references_round_trip() {
        let mut picked = PickedUpItems::default();
        picked.insert(FormId::from_raw(3));

        let snapshot = picked.snapshot();
        picked.restore(Vec::new());
        assert!(!picked.contains(FormId::from_raw(3)));

        picked.restore(snapshot);
        assert!(picked.contains(FormId::from_raw(3)));
    }
}
