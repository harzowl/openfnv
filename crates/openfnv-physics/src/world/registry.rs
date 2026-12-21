//! Creation-order body handles and placed-reference ownership.

use std::collections::HashMap;

use openfnv_core::FormId;
use rapier3d::prelude::RigidBodyHandle;

use super::BodyHandle;

/// Body creation order and placed-reference ownership keyed by Rapier handle.
pub(super) struct BodyRegistry {
    /// Rapier handles in creation order.
    handles: Vec<RigidBodyHandle>,

    /// Bodies built from placed references, keyed by their Rapier handle.
    owners: HashMap<RigidBodyHandle, FormId>,
}

impl BodyRegistry {
    /// Creates an empty body registry.
    pub(super) fn new() -> Self {
        Self {
            handles: Vec::new(),
            owners: HashMap::new(),
        }
    }

    /// Records a newly created Rapier body and returns its game handle.
    pub(super) fn record(&mut self, body: RigidBodyHandle) -> BodyHandle {
        let index = self.handles.len();
        self.handles.push(body);

        BodyHandle { index }
    }

    /// Returns the Rapier body for a game handle, or `None` for a stale handle.
    pub(super) fn rapier_body(&self, handle: BodyHandle) -> Option<RigidBodyHandle> {
        self.handles.get(handle.index).copied()
    }

    /// Records the placed-reference owner of one Rapier body.
    pub(super) fn set_owner(&mut self, body: RigidBodyHandle, owner: FormId) {
        self.owners.insert(body, owner);
    }

    /// Returns the placed reference that owns one Rapier body, when present.
    pub(super) fn owner(&self, body: RigidBodyHandle) -> Option<FormId> {
        self.owners.get(&body).copied()
    }

    /// Returns the number of bodies ever recorded.
    pub(super) fn count(&self) -> usize {
        self.handles.len()
    }
}
