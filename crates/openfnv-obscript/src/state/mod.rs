//! Mutable script state shared by command execution and post-frame drains.

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::ops::{Deref, DerefMut};

use openfnv_core::FormId;
use openfnv_data::Transform;

use crate::actor_state::{ActorState, FactionRuntimeState};
use crate::inventory::InventoryState;
use crate::random::RandomGenerator;
use crate::vm::locals::Locals;

mod actions;
mod reference;

pub use actions::*;
pub use reference::*;

/// Persistent quest stage, completion and objective state.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct QuestRuntime {
    /// Whether the quest is currently running.
    pub(crate) running: bool,

    /// Whether the quest has completed.
    pub(crate) completed: bool,

    /// Highest stage set, or zero before any stage.
    pub(crate) stage: i32,

    /// Stage indices that have been set.
    pub(crate) stages_done: BTreeSet<u16>,

    /// Objective state keyed by objective index.
    pub(crate) objectives: BTreeMap<u16, ObjectiveRuntime>,
}

/// Displayed and completed flags for one quest objective.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct ObjectiveRuntime {
    /// Whether the objective is displayed in the HUD.
    pub(crate) displayed: bool,

    /// Whether the objective is marked complete.
    pub(crate) completed: bool,
}

/// Stage index queued for execution after the current script.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct QueuedStageIndex {
    /// Stage index whose script should run.
    pub(crate) stage: u16,
}

/// One stage script queued by `SetStage` for execution after the current script.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct QueuedStage {
    /// Quest owning the stage.
    pub(crate) quest: FormId,

    /// Scheduled stage payload executed by the next script drain.
    pub(crate) stage_index: QueuedStageIndex,
}

impl Deref for QueuedStage {
    type Target = QueuedStageIndex;

    fn deref(&self) -> &Self::Target {
        &self.stage_index
    }
}

impl DerefMut for QueuedStage {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.stage_index
    }
}

/// Global overrides, quest locals and remote variable writes.
#[derive(Default)]
pub(crate) struct SharedGlobals {
    /// Global variable overrides keyed by form.
    pub(crate) globals: BTreeMap<FormId, f32>,

    /// Latest quest script locals keyed by quest and script form.
    pub(crate) quest_locals: BTreeMap<FormId, Locals>,

    /// Remote local writes made by scripts during the current update.
    pub(crate) remote_writes: BTreeMap<FormId, BTreeMap<RemoteVariableKey, f64>>,

    /// Per-reference script locals keyed by placed reference form.
    pub(crate) reference_locals: BTreeMap<FormId, Locals>,

    /// Counts quest-local snapshot publications for allocation tests.
    #[cfg(test)]
    pub(crate) quest_local_snapshot_updates: usize,
}

/// Reference state, pending activation lists, queued moves and weather actions.
#[derive(Default)]
pub(crate) struct SharedReferences {
    /// Reference enabled, scale and transform overrides keyed by form.
    pub(crate) references: BTreeMap<FormId, ReferenceState>,

    /// References queued for post-frame enable, newest first.
    pub(crate) pending_enabled: PendingReferences,

    /// References queued for post-frame disable, newest first.
    pub(crate) pending_disabled: PendingReferences,

    /// References queued for post-frame disable after their fade ends.
    pub(crate) pending_fade_disabled: PendingReferences,

    /// Moves queued through the task queue in call order.
    pub(crate) queued_moves: Vec<QueuedMove>,

    /// Weather changes requested by scripts in call order.
    pub(crate) weather_actions: Vec<WeatherAction>,

    /// Last exterior door recorded by `SetLastExtDoorActivated`.
    pub(crate) last_exterior_door: Option<FormId>,

    /// Current furniture reference used by each actor.
    pub(crate) furniture: BTreeMap<FormId, FormId>,
}

/// Dynamic inventory and barter state shared by scripts.
#[derive(Default)]
pub(crate) struct SharedInventory {
    /// Runtime inventory overrides keyed by holder form.
    pub(crate) inventories: BTreeMap<FormId, InventoryState>,

    /// Base item value overrides keyed by item form.
    pub(crate) item_values: BTreeMap<FormId, i32>,

    /// Total value of stolen goods sold by the player.
    pub(crate) amount_sold_stolen: i32,

    /// Whether the player can use power armor.
    pub(crate) pc_can_use_power_armor: bool,
}

/// Runtime actor values, factions, dispositions and crime state.
#[derive(Default)]
pub(crate) struct SharedActors {
    /// Runtime actor values, factions, perks, dispositions and death state.
    pub(crate) actors: BTreeMap<FormId, ActorState>,

    /// Runtime faction-reaction modifier overrides keyed by faction then target.
    pub(crate) faction_reactions: BTreeMap<FormId, BTreeMap<FormId, i32>>,

    /// Runtime faction fight-reaction overrides keyed by faction then target.
    pub(crate) faction_fight_reactions: BTreeMap<FormId, BTreeMap<FormId, i32>>,

    /// Runtime faction flags and crime counts keyed by faction form.
    pub(crate) faction_states: BTreeMap<FormId, FactionRuntimeState>,
}

/// Quest runtime state, delays, starts, stops and queued stages.
#[derive(Default)]
pub(crate) struct SharedQuests {
    /// Quest stage, completion and objective state keyed by quest form.
    pub(crate) quests: BTreeMap<FormId, QuestRuntime>,

    /// Quest script delay overrides set by `SetQuestDelay`.
    pub(crate) quest_delays: BTreeMap<FormId, f32>,

    /// Whether objectives are automatically displayed when stages pass them.
    pub(crate) auto_display_objectives: bool,

    /// Stage scripts queued by `SetStage` for the current frame.
    pub(crate) queued_stages: VecDeque<QueuedStage>,

    /// Quests requested to start by scripts.
    pub(crate) quest_starts: Vec<FormId>,

    /// Quests requested to stop by scripts.
    pub(crate) quest_stops: Vec<FormId>,
}

/// Message-box selection and dialogue flags.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct SharedUiFlags {
    /// Selected message-box button index, or `-1` when none is waiting.
    pub(crate) button_pressed: i32,

    /// Whether an actor is currently in dialogue.
    pub(crate) talking: bool,
}

impl Default for SharedUiFlags {
    fn default() -> Self {
        Self {
            button_pressed: -1,
            talking: false,
        }
    }
}

/// Player profile, controls, presentation transforms, actions and UI flags.
#[derive(Default)]
pub(crate) struct SharedPresentation {
    /// Player identity and character-creation state visible to scripts.
    pub(crate) player: PlayerProfile,

    /// Player control categories disabled by scripts.
    pub(crate) controls: DisabledControls,

    /// UI, dialogue and progression actions queued for the session and host.
    pub(crate) actions: Vec<ScriptAction>,

    /// Message-box and dialogue flags.
    pub(crate) ui_flags: SharedUiFlags,

    /// Replacement player feet pose requested by `MoveTo`/`SetPos`/`SetAngle`.
    pub(crate) player_transform: Option<Transform>,

    /// Replacement player scale requested by `SetScale`/`ModScale`.
    pub(crate) player_scale: Option<f32>,

    /// Reference that triggered the currently executing event script.
    pub(crate) action_ref: Option<FormId>,

    /// Active image-space modifier forms in apply order.
    pub(crate) image_spaces: Vec<FormId>,
}

/// Shared random stream and latest requested time multiplier.
#[derive(Default)]
pub(crate) struct SharedClock {
    /// Latest time multiplier requested by a script.
    pub(crate) time_multiplier: Option<TimeMultiplierAction>,

    /// Shared random stream used by `GetRandomPercent`.
    pub(crate) random: RandomGenerator,
}

/// Dynamic state written by scripts and drained by the runtime.
#[derive(Default)]
pub(crate) struct SharedState {
    /// Global overrides, quest locals and remote writes.
    pub(crate) global_vars: SharedGlobals,

    /// Reference overrides, pending lists, moves and weather actions.
    pub(crate) reference_state: SharedReferences,

    /// Inventory and barter state.
    pub(crate) inventory_state: SharedInventory,

    /// Actor, faction and crime state.
    pub(crate) actor_state: SharedActors,

    /// Quest state, delays and queued stages.
    pub(crate) quest_state: SharedQuests,

    /// Player, controls, actions and presentation state.
    pub(crate) presentation: SharedPresentation,

    /// Shared random stream and time multiplier request.
    pub(crate) clock: SharedClock,
}

/// One global time multiplier change requested by a script command.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TimeMultiplierAction {
    /// New global time multiplier.
    pub multiplier: f32,

    /// Whether audio playback ignores the multiplier.
    pub ignore_audio: bool,
}

impl SharedState {
    /// Removes a reference from every delayed action list.
    ///
    /// Enables and disables use this so at most one delayed action per form
    /// remains queued across the enabled, disabled and fade-disabled lists.
    pub(crate) fn remove_delayed(&mut self, form: FormId) {
        self.reference_state.pending_enabled.remove(form);
        self.reference_state.pending_disabled.remove(form);
        self.reference_state.pending_fade_disabled.remove(form);
    }

    /// Adds a reference as the newest pending enable.
    ///
    /// Any pending enable, disable or fade-disable for the same form is
    /// removed first so the post-frame drain applies only the newest action.
    pub(crate) fn add_pending_enabled(&mut self, form: FormId) {
        self.remove_delayed(form);
        self.reference_state.pending_enabled.push_newest(form);
    }

    /// Adds a reference as the newest entry in one pending-disable list.
    ///
    /// The fade flag selects the fade-disable list; all other pending actions
    /// for the same form are removed first so the lists stay disjoint.
    pub(crate) fn add_pending_disabled(&mut self, form: FormId, fade: bool) {
        self.remove_delayed(form);

        if fade {
            self.reference_state.pending_fade_disabled.push_newest(form);
        } else {
            self.reference_state.pending_disabled.push_newest(form);
        }
    }

    /// Marks a quest running at a stage and records the stage as done.
    pub(crate) fn record_stage(
        &mut self,
        quest: FormId,
        stage: i32,
        stage_index: u16,
    ) -> &mut QuestRuntime {
        let state = self.quest_state.quests.entry(quest).or_default();

        state.running = true;
        state.stage = stage;
        state.stages_done.insert(stage_index);

        state
    }

    /// Returns whether a reference is queued for enable.
    ///
    /// Reads the current run's pending list before the post-frame drain applies it.
    pub(crate) fn is_pending_enabled(&self, form: FormId) -> bool {
        self.reference_state.pending_enabled.contains(form)
    }

    /// Returns whether a reference is queued for disable.
    ///
    /// Fade-disables are tracked separately and do not count as pending here.
    pub(crate) fn is_pending_disabled(&self, form: FormId) -> bool {
        self.reference_state.pending_disabled.contains(form)
    }

    /// Stores one quest's locals under its quest and script forms.
    ///
    /// Both keys share the same copy-on-write value map, so the next write
    /// copies the map once instead of cloning it twice per run.
    pub(crate) fn publish_quest_locals(&mut self, quest: FormId, script: FormId, locals: &Locals) {
        self.global_vars.quest_locals.insert(quest, locals.clone());
        self.global_vars.quest_locals.insert(script, locals.clone());

        #[cfg(test)]
        {
            self.global_vars.quest_local_snapshot_updates = self
                .global_vars
                .quest_local_snapshot_updates
                .saturating_add(1);
        }
    }
}
