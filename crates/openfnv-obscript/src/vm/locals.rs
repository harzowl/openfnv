//! Per-script local variable storage keyed by compiler variable ID.

use std::collections::HashMap;

use openfnv_data::Script;

/// Values for one running script instance.
#[derive(Debug, Clone, Default)]
pub(crate) struct Locals {
    /// Variable values keyed by variable ID; missing IDs read as zero.
    values: HashMap<u32, f64>,
}

impl Locals {
    /// Creates the instance local store from a script's variable templates.
    pub(crate) fn from_script(script: &Script) -> Self {
        let values = script
            .variables
            .iter()
            .map(|variable| (variable.id, variable.initial_value))
            .collect();

        Self { values }
    }

    /// Returns a variable value, or zero when its ID is absent.
    pub(crate) fn get(&self, id: u32) -> f64 {
        self.values.get(&id).copied().unwrap_or(0.0)
    }

    /// Writes one variable value by ID.
    pub(crate) fn set(&mut self, id: u32, value: f64) {
        self.values.insert(id, value);
    }
}
