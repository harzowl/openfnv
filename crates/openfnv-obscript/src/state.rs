//! Mutable script state shared by command execution and post-frame drains.

use std::collections::BTreeMap;

use openfnv_core::{FormId, Offset};
use openfnv_data::Transform;

use crate::vm::locals::Locals;

/// Dynamic state written by scripts and drained by the runtime.
#[derive(Default)]
pub(crate) struct SharedState {
    /// Global variable overrides keyed by form.
    pub(crate) globals: BTreeMap<FormId, f32>,

    /// Reference enabled, scale and transform overrides keyed by form.
    pub(crate) references: BTreeMap<FormId, ReferenceState>,

    /// Latest quest script locals keyed by quest and script form.
    pub(crate) quest_locals: BTreeMap<FormId, Locals>,

    /// Quest script delay overrides set by `SetQuestDelay`.
    pub(crate) quest_delays: BTreeMap<FormId, f32>,

    /// References queued for post-frame enable, head first.
    pub(crate) pending_enabled: Vec<FormId>,

    /// References queued for post-frame disable, head first.
    pub(crate) pending_disabled: Vec<FormId>,

    /// References queued for post-frame disable after their fade ends.
    pub(crate) pending_fade_disabled: Vec<FormId>,

    /// Moves queued through the task queue in call order.
    pub(crate) queued_moves: Vec<QueuedMove>,

    /// Weather changes requested by scripts in call order.
    pub(crate) weather_actions: Vec<WeatherAction>,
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
    pub(crate) fn remove_delayed(&mut self, form: FormId) {
        self.pending_enabled.retain(|item| *item != form);
        self.pending_disabled.retain(|item| *item != form);
        self.pending_fade_disabled.retain(|item| *item != form);
    }

    /// Adds a reference at the head of the pending-enabled list once.
    pub(crate) fn add_pending_enabled(&mut self, form: FormId) {
        self.remove_delayed(form);

        if !self.pending_enabled.contains(&form) {
            self.pending_enabled.insert(0, form);
        }
    }

    /// Adds a reference at the head of one pending-disable list once.
    pub(crate) fn add_pending_disabled(&mut self, form: FormId, fade: bool) {
        self.remove_delayed(form);

        if fade {
            if !self.pending_fade_disabled.contains(&form) {
                self.pending_fade_disabled.insert(0, form);
            }
        } else if !self.pending_disabled.contains(&form) {
            self.pending_disabled.insert(0, form);
        }
    }

    /// Returns whether a reference is queued for enable.
    pub(crate) fn is_pending_enabled(&self, form: FormId) -> bool {
        self.pending_enabled.contains(&form)
    }

    /// Returns whether a reference is queued for disable.
    pub(crate) fn is_pending_disabled(&self, form: FormId) -> bool {
        self.pending_disabled.contains(&form)
    }
}
