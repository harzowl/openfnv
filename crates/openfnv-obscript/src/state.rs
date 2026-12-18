//! Mutable script state shared by command execution and post-frame drains.

use std::collections::BTreeMap;

use openfnv_core::{FormId, Offset};
use openfnv_data::Transform;

use crate::actor_state::{ActorState, FactionRuntimeState};
use crate::inventory::InventoryState;
use crate::random::RandomGenerator;
use crate::vm::locals::Locals;

/// Spare tombstones tolerated in one pending list before compacting.
///
/// Keeps repeated add and remove churn in a long frame from growing the slot
/// vector without bound while avoiding compaction on every removal.
const PENDING_TOMBSTONE_SLACK: usize = 16;

/// Dynamic state written by scripts and drained by the runtime.
#[derive(Default)]
pub(crate) struct SharedState {
    /// Global variable overrides keyed by form.
    pub(crate) globals: BTreeMap<FormId, f32>,

    /// Reference enabled, scale and transform overrides keyed by form.
    pub(crate) references: BTreeMap<FormId, ReferenceState>,

    /// Latest quest script locals keyed by quest and script form.
    pub(crate) quest_locals: BTreeMap<FormId, Locals>,

    /// Per-reference script locals keyed by placed reference form.
    pub(crate) reference_locals: BTreeMap<FormId, Locals>,

    /// Counts quest-local snapshot publications for allocation tests.
    ///
    /// Test-only; unchanged runs skip publication and leave this unchanged.
    #[cfg(test)]
    pub(crate) quest_local_snapshot_updates: usize,

    /// Quest script delay overrides set by `SetQuestDelay`.
    pub(crate) quest_delays: BTreeMap<FormId, f32>,

    /// References queued for post-frame enable, newest first.
    ///
    /// The post-frame pass drains entries in reverse insertion order.
    pub(crate) pending_enabled: PendingReferences,

    /// References queued for post-frame disable, newest first.
    ///
    /// The post-frame pass drains entries in reverse insertion order.
    pub(crate) pending_disabled: PendingReferences,

    /// References queued for post-frame disable after their fade ends.
    ///
    /// The post-frame pass drains entries newest first once no fade node
    /// blocks completion.
    pub(crate) pending_fade_disabled: PendingReferences,

    /// Moves queued through the task queue in call order.
    pub(crate) queued_moves: Vec<QueuedMove>,

    /// Weather changes requested by scripts in call order.
    pub(crate) weather_actions: Vec<WeatherAction>,

    /// Latest time multiplier requested by a script.
    pub(crate) time_multiplier: Option<TimeMultiplierAction>,

    /// Shared random stream used by `GetRandomPercent`.
    pub(crate) random: RandomGenerator,

    /// Runtime inventory overrides keyed by holder form.
    pub(crate) inventories: BTreeMap<FormId, InventoryState>,

    /// Base item value overrides keyed by item form.
    pub(crate) item_values: BTreeMap<FormId, i32>,

    /// Total value of stolen goods sold by the player.
    pub(crate) amount_sold_stolen: i32,

    /// Whether the player can use power armor.
    pub(crate) pc_can_use_power_armor: bool,

    /// Last exterior door recorded by `SetLastExtDoorActivated`.
    pub(crate) last_exterior_door: Option<FormId>,

    /// Runtime actor values, factions, perks, dispositions and death state.
    pub(crate) actors: BTreeMap<FormId, ActorState>,

    /// Runtime faction-reaction modifier overrides keyed by faction then target.
    pub(crate) faction_reactions: BTreeMap<FormId, BTreeMap<FormId, i32>>,

    /// Runtime faction fight-reaction overrides keyed by faction then target.
    pub(crate) faction_fight_reactions: BTreeMap<FormId, BTreeMap<FormId, i32>>,

    /// Runtime faction flags and crime counts keyed by faction form.
    pub(crate) faction_states: BTreeMap<FormId, FactionRuntimeState>,
}

/// One global time multiplier change requested by a script command.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TimeMultiplierAction {
    /// New global time multiplier.
    pub multiplier: f32,

    /// Whether audio playback ignores the multiplier.
    pub ignore_audio: bool,
}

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

/// Script-written state for one placed reference.
#[derive(Default)]
pub(crate) struct ReferenceState {
    /// Explicit enabled state set by `Enable` or `Disable`.
    pub(crate) enabled: Option<bool>,

    /// Replacement rotation and position set by `MoveTo`, `SetPos` or `SetAngle`.
    pub(crate) transform: Option<Transform>,

    /// Replacement uniform scale set by `SetScale`.
    pub(crate) scale: Option<f32>,

    /// Actor barter gold override set by `SetBarterGold` or `ModBarterGold`.
    pub(crate) barter_gold: Option<i32>,

    /// Assigned merchant container reference.
    pub(crate) merchant_container: Option<FormId>,

    /// Door minimal-use flag set by `SetMinimalUse`.
    pub(crate) minimal_use: Option<bool>,

    /// Open/close state override set by `SetOpenState` or `SetDefaultOpen`.
    pub(crate) open_state: Option<u8>,

    /// Default-open action flag override set by `SetDefaultOpen`.
    pub(crate) default_open: Option<bool>,

    /// Destruction state override set by `SetDestroyed` or `ClearDestruction`.
    pub(crate) destroyed: Option<bool>,

    /// Lock state override set by `Lock` or `UnLock`.
    pub(crate) lock: Option<LockState>,

    /// Health or condition percentage applied by a spawn command.
    pub(crate) health: Option<f32>,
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

/// One weather side effect requested by a script command.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WeatherAction {
    /// Set the next weather target without forcing it immediately.
    SetWeather {
        /// Weather form to select.
        weather: FormId,

        /// Whether the selection overrides climate and region picks.
        override_others: bool,
    },

    /// Force one weather immediately.
    ForceWeather {
        /// Weather form to force.
        weather: FormId,

        /// Whether the forced weather stays pinned until released.
        override_mode: bool,
    },

    /// Release a pinned weather override.
    ReleaseWeatherOverride,
}

impl SharedState {
    /// Removes a reference from every delayed action list.
    ///
    /// Enables and disables use this so at most one delayed action per form
    /// remains queued across the enabled, disabled and fade-disabled lists.
    pub(crate) fn remove_delayed(&mut self, form: FormId) {
        self.pending_enabled.remove(form);
        self.pending_disabled.remove(form);
        self.pending_fade_disabled.remove(form);
    }

    /// Adds a reference as the newest pending enable.
    ///
    /// Any pending enable, disable or fade-disable for the same form is
    /// removed first so the post-frame drain applies only the newest action.
    pub(crate) fn add_pending_enabled(&mut self, form: FormId) {
        self.remove_delayed(form);
        self.pending_enabled.push_newest(form);
    }

    /// Adds a reference as the newest entry in one pending-disable list.
    ///
    /// The fade flag selects the fade-disable list; all other pending actions
    /// for the same form are removed first so the lists stay disjoint.
    pub(crate) fn add_pending_disabled(&mut self, form: FormId, fade: bool) {
        self.remove_delayed(form);

        if fade {
            self.pending_fade_disabled.push_newest(form);
        } else {
            self.pending_disabled.push_newest(form);
        }
    }

    /// Returns whether a reference is queued for enable.
    ///
    /// Reads the current run's pending list before the post-frame drain applies it.
    pub(crate) fn is_pending_enabled(&self, form: FormId) -> bool {
        self.pending_enabled.contains(form)
    }

    /// Returns whether a reference is queued for disable.
    ///
    /// Fade-disables are tracked separately and do not count as pending here.
    pub(crate) fn is_pending_disabled(&self, form: FormId) -> bool {
        self.pending_disabled.contains(form)
    }

    /// Stores one quest's locals under its quest and script forms.
    ///
    /// Both keys share the same copy-on-write value map, so the next write
    /// copies the map once instead of cloning it twice per run.
    pub(crate) fn publish_quest_locals(&mut self, quest: FormId, script: FormId, locals: &Locals) {
        self.quest_locals.insert(quest, locals.clone());
        self.quest_locals.insert(script, locals.clone());

        #[cfg(test)]
        {
            self.quest_local_snapshot_updates = self.quest_local_snapshot_updates.saturating_add(1);
        }
    }
}
