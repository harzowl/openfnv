//! Per-reference overrides, pending actions, queued moves and weather changes.

use std::collections::BTreeMap;
use std::ops::{Deref, DerefMut};

use openfnv_core::{FormId, Offset};
use openfnv_data::Transform;

/// Spare tombstones tolerated in one pending list before compacting.
///
/// Keeps repeated add and remove churn in a long frame from growing the slot
/// vector without bound while avoiding compaction on every removal.
const PENDING_TOMBSTONE_SLACK: usize = 16;

/// Pending reference action list that drains newest first.
///
/// Removed entries stay as tombstone slots until compaction or drain so
/// removing an arbitrary form does not shift later entries or invalidate
/// insertion order. The index map keeps membership and removal logarithmic
/// instead of scanning every queued reference.
#[derive(Default)]
pub(crate) struct PendingReferences {
    /// Queued forms in insertion order with removed entries marked `None`.
    ///
    /// Tombstones preserve order when a form is removed before draining.
    slots: Vec<Option<FormId>>,

    /// Live forms mapped to their slot index.
    ///
    /// Lookups and removals are logarithmic and never scan tombstone slots.
    live: BTreeMap<FormId, usize>,
}

impl PendingReferences {
    /// Removes one queued form, leaving its slot as a tombstone.
    ///
    /// Removing a form that is not queued is a no-op.
    pub(crate) fn remove(&mut self, form: FormId) {
        let Some(slot) = self.live.remove(&form) else {
            return;
        };

        if let Some(entry) = self.slots.get_mut(slot) {
            *entry = None;
        }
    }

    /// Adds a form as the newest queued action, replacing an earlier entry.
    ///
    /// Appending a fresh slot keeps drain order ordered by latest insertion.
    pub(crate) fn push_newest(&mut self, form: FormId) {
        self.remove(form);

        let slot = self.slots.len();
        self.slots.push(Some(form));
        self.live.insert(form, slot);
        self.compact_if_sparse();
    }

    /// Returns whether a form is currently queued.
    ///
    /// Tombstones left by removed forms do not count as queued.
    pub(crate) fn contains(&self, form: FormId) -> bool {
        self.live.contains_key(&form)
    }

    /// Removes and returns the newest queued form.
    ///
    /// Tombstone slots from earlier removals are skipped.
    pub(crate) fn pop_newest(&mut self) -> Option<FormId> {
        while let Some(entry) = self.slots.pop() {
            if let Some(form) = entry {
                self.live.remove(&form);

                return Some(form);
            }
        }

        None
    }

    /// Rebuilds the slot vector when tombstones outnumber live entries.
    ///
    /// Preserves the relative insertion order of the live forms.
    fn compact_if_sparse(&mut self) {
        let limit = self
            .live
            .len()
            .saturating_mul(2)
            .saturating_add(PENDING_TOMBSTONE_SLACK);

        if self.slots.len() <= limit {
            return;
        }

        self.slots.retain(Option::is_some);
        self.live.clear();

        for (slot, entry) in self.slots.iter().enumerate() {
            if let Some(form) = entry {
                self.live.insert(*form, slot);
            }
        }
    }
}

/// Placement, enable, door, destruction and health overrides for a reference.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ReferenceShapeOverrides {
    /// Explicit enabled state set by `Enable` or `Disable`.
    pub enabled: Option<bool>,

    /// Replacement rotation and position set by `MoveTo`, `SetPos` or `SetAngle`.
    pub transform: Option<Transform>,

    /// Replacement uniform scale set by `SetScale`.
    pub scale: Option<f32>,

    /// Open/close state override set by `SetOpenState` or `SetDefaultOpen`.
    pub open_state: Option<u8>,

    /// Default-open action flag override set by `SetDefaultOpen`.
    pub default_open: Option<bool>,

    /// Destruction state override set by `SetDestroyed` or `ClearDestruction`.
    pub destroyed: Option<bool>,

    /// Health or condition percentage applied by a spawn command.
    pub health: Option<f32>,
}

/// Ownership, barter and door-use overrides for a reference.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct ReferenceExtraOverrides {
    /// Actor barter gold override set by `SetBarterGold` or `ModBarterGold`.
    pub barter_gold: Option<i32>,

    /// Assigned merchant container reference.
    pub merchant_container: Option<FormId>,

    /// Door minimal-use flag set by `SetMinimalUse`.
    pub minimal_use: Option<bool>,
}

/// Script-written state for one placed reference.
#[derive(Default)]
pub(crate) struct ReferenceState {
    /// Placement, enable, door, destruction and health overrides.
    pub(crate) shape: ReferenceShapeOverrides,

    /// Ownership, barter and door-use overrides.
    pub(crate) extra: ReferenceExtraOverrides,

    /// Lock state override set by `Lock` or `UnLock`.
    pub(crate) lock: Option<LockState>,
}

impl Deref for ReferenceState {
    type Target = ReferenceShapeOverrides;

    fn deref(&self) -> &Self::Target {
        &self.shape
    }
}

impl DerefMut for ReferenceState {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.shape
    }
}

/// Key identifying one remote script local variable by kind and compiler ID.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct RemoteVariableKey {
    /// Variable kind tag (`f`, `l` or `s`) deciding float or integer storage.
    pub(crate) kind: u8,

    /// Compiler-assigned variable ID within the target script.
    pub(crate) id: u16,
}

/// Runtime lock state for one reference.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct LockState {
    /// Raw lock level byte shown by `GetLockLevel`.
    pub(crate) level: u8,

    /// Whether the lock is currently locked.
    pub(crate) locked: bool,

    /// Raw broken-lock progress word.
    pub(crate) broken_stage: u32,
}

/// One deferred `MoveTo` task.
pub(crate) struct QueuedMove {
    /// Reference to move.
    pub(crate) form: FormId,

    /// Reference whose transform supplies the destination.
    pub(crate) target: FormId,

    /// X, Y and Z offsets from the target origin.
    pub(crate) offset: Offset,
}

/// Boolean target-selection mode attached to a weather action.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WeatherOverrideFlag {
    /// Whether the requested weather overrides competing selection.
    pub enabled: bool,
}

impl From<bool> for WeatherOverrideFlag {
    fn from(enabled: bool) -> Self {
        Self { enabled }
    }
}

/// One weather side effect requested by a script command.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WeatherAction {
    /// Set the next weather target without forcing it immediately.
    SetWeather {
        /// Weather form to select.
        weather: FormId,

        /// Whether the selection overrides climate and region picks.
        override_others: WeatherOverrideFlag,
    },

    /// Force one weather immediately.
    ForceWeather {
        /// Weather form to force.
        weather: FormId,

        /// Whether the forced weather stays pinned until released.
        override_mode: WeatherOverrideFlag,
    },

    /// Release a pinned weather override.
    ReleaseWeatherOverride,
}
