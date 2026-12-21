//! Per-script local variable storage keyed by compiler variable ID.

use std::collections::HashMap;
use std::sync::Arc;

use openfnv_data::Script;

use crate::runtime::LocalSnapshot;

/// Values for one running script instance.
///
/// The value map is shared with the published remote-locals snapshot and is
/// copied on the first write after a run publishes it. Unchanged runs share
/// the map with the snapshot and skip republishing.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Locals {
    /// Variable values keyed by variable ID; missing IDs read as zero.
    ///
    /// Reference counting lets published snapshots share the map until a write.
    values: Arc<HashMap<u32, f64>>,

    /// Whether writes changed values since the scheduler last published.
    ///
    /// Cleared by `take_dirty` when the runtime publishes a snapshot.
    dirty: bool,

    /// Counts copy-on-write map clones forced by a shared snapshot in tests.
    ///
    /// Test-only so tests can verify unchanged scripts do not copy locals.
    #[cfg(test)]
    map_copies: usize,
}

impl Locals {
    /// Creates the instance local store from a script's variable templates.
    pub(crate) fn from_script(script: &Script) -> Self {
        let values = script
            .variables
            .iter()
            .map(|variable| (variable.id, variable.initial_value))
            .collect();

        Self {
            values: Arc::new(values),
            dirty: false,

            #[cfg(test)]
            map_copies: 0,
        }
    }

    /// Returns sorted variable snapshots for persistence.
    pub fn snapshot_values(&self) -> Vec<LocalSnapshot> {
        let mut values: Vec<LocalSnapshot> = self
            .values
            .iter()
            .map(|(id, value)| LocalSnapshot {
                id: *id,
                value: *value,
            })
            .collect();
        values.sort_by_key(|entry| entry.id);

        values
    }

    /// Returns a variable value, or zero when its ID is absent.
    pub(crate) fn get(&self, id: u32) -> f64 {
        self.values.get(&id).copied().unwrap_or(0.0)
    }

    /// Writes one variable value by ID.
    ///
    /// Bit-identical writes are ignored so a script that stores the same value
    /// again does not force a map copy or a snapshot republish.
    pub(crate) fn set(&mut self, id: u32, value: f64) {
        if self.get(id).to_bits() == value.to_bits() {
            return;
        }

        self.map_mut().insert(id, value);
        self.dirty = true;
    }

    /// Returns whether writes changed locals since the previous call.
    ///
    /// The scheduler clears the flag before cloning a snapshot for publication.
    pub(crate) fn take_dirty(&mut self) -> bool {
        std::mem::take(&mut self.dirty)
    }

    /// Returns a mutable value map, copying it when snapshots share it.
    ///
    /// The copy happens at most once per run because the source becomes unique
    /// after replacing the shared map.
    fn map_mut(&mut self) -> &mut HashMap<u32, f64> {
        if Arc::get_mut(&mut self.values).is_none() {
            #[cfg(test)]
            {
                self.map_copies = self.map_copies.saturating_add(1);
            }

            let copied = self.values.as_ref().clone();
            self.values = Arc::new(copied);
        }

        Arc::make_mut(&mut self.values)
    }

    /// Returns how many map copies this instance forced in tests.
    ///
    /// Scheduler tests use this to prove unchanged runs do not copy locals.
    #[cfg(test)]
    pub(crate) fn map_copy_count(&self) -> usize {
        self.map_copies
    }
}
