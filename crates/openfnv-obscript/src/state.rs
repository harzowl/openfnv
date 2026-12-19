//! Mutable script state shared by command execution and post-frame drains.

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use openfnv_core::FormId;
use openfnv_data::{ActorAttributes, ActorValue, Transform};

use crate::actor_state::{ActorState, FactionRuntimeState};
use crate::inventory::InventoryState;
use crate::random::RandomGenerator;
use crate::vm::locals::Locals;

mod reference;

pub use reference::WeatherAction;
pub(crate) use reference::{LockState, PendingReferences, QueuedMove, ReferenceState};

/// Player identity and character-creation state visible to scripts.
#[derive(Debug, Clone, PartialEq)]
pub struct PlayerProfile {
    /// Player full name returned by name entry and saved in headers.
    pub name: String,

    /// Whether the player is male (`Player.SexChange male`).
    pub sex_male: bool,

    /// Player race form selected in the appearance screen.
    pub race: FormId,

    /// Allocated SPECIAL attributes.
    pub special: ActorAttributes,

    /// Tagged skills in slot order (up to three).
    pub tag_skills: Vec<ActorValue>,

    /// Selected trait perk forms (up to two).
    pub traits: Vec<FormId>,

    /// Whether Hardcore mode is enabled.
    pub hardcore: bool,

    /// Player level.
    pub level: u32,

    /// Current experience points.
    pub xp: u32,

    /// Whether the player is currently in character generation.
    pub in_chargen: bool,
}

impl Default for PlayerProfile {
    fn default() -> Self {
        Self {
            name: "Courier".to_string(),
            sex_male: true,
            race: FormId::from_raw(0x0000_0019),
            special: ActorAttributes {
                strength: 5,
                perception: 5,
                endurance: 5,
                charisma: 5,
                intelligence: 5,
                agility: 5,
                luck: 5,
            },
            tag_skills: Vec::new(),
            traits: Vec::new(),
            hardcore: false,
            level: 1,
            xp: 0,
            in_chargen: false,
        }
    }
}

/// Player control categories disabled by `DisablePlayerControls`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct DisabledControls {
    /// Movement is disabled.
    pub movement: bool,

    /// Pip-Boy use is disabled.
    pub pipboy: bool,

    /// Fighting is disabled.
    pub fighting: bool,

    /// Point-of-view switching is disabled.
    pub pov: bool,

    /// Looking is disabled.
    pub looking: bool,

    /// Rollover text is disabled.
    pub rollover: bool,

    /// Sneaking is disabled.
    pub sneaking: bool,
}

/// One UI or presentation request raised by a script command.
#[derive(Debug, Clone, PartialEq)]
pub enum ScriptAction {
    /// Show a modal message box and wait for `GetButtonPressed`.
    ShowMessage {
        /// Message form displayed.
        message: FormId,

        /// Optional flags argument.
        flags: i32,
    },

    /// Open the centered player name entry dialog.
    RequestPlayerName,

    /// Open the appearance editor.
    ShowRaceMenu,

    /// Open the tag-skill selection screen.
    SetTagSkills {
        /// Number of tags to assign.
        count: i32,

        /// Whether the selection screen is shown.
        show_menu: bool,
    },

    /// Open the SPECIAL allocator with the given budget.
    ShowLoveTesterMenu {
        /// Allocation points shared across the seven SPECIAL attributes.
        budget: i32,
    },

    /// Open the trait selection screen.
    ShowTraitMenu,

    /// Create the stage-55 opening autosave.
    Autosave,

    /// Play one topic line from a speaker.
    SayTo {
        /// Speaking reference.
        speaker: FormId,

        /// Listening reference.
        target: FormId,

        /// Topic form started.
        topic: FormId,
    },

    /// Start a conversation with an actor.
    StartConversation {
        /// Speaking reference.
        speaker: FormId,

        /// Optional conversation partner reference form.
        target: Option<FormId>,

        /// Optional starting topic.
        topic: Option<FormId>,
    },

    /// Push a music selection onto the audio request queue.
    PlayMusic {
        /// Music form requested.
        music: FormId,
    },

    /// Push a screen effect onto the active modifier list.
    ApplyImageSpaceModifier {
        /// Screen-effect form added to or removed from the active list.
        modifier: FormId,

        /// Optional duration in seconds.
        duration: Option<f32>,
    },

    /// Remove a screen effect from the active modifier list.
    RemoveImageSpaceModifier {
        /// Screen-effect form added to or removed from the active list.
        modifier: FormId,
    },

    /// Play an idle on one actor.
    PlayIdle {
        /// Actor playing the idle.
        actor: FormId,

        /// Idle editor ID.
        idle: String,
    },

    /// Make one actor look at another.
    LookAt {
        /// Actor looking.
        actor: FormId,

        /// Target looked at.
        target: FormId,
    },

    /// Stop an actor's look-at target.
    StopLook {
        /// Actor stopping its look.
        actor: FormId,
    },

    /// Assign a script package to one actor.
    AddScriptPackage {
        /// Actor receiving the package.
        actor: FormId,

        /// Script package form assigned to the actor.
        package: FormId,
    },

    /// Remove the current script package from one actor.
    RemoveScriptPackage {
        /// Actor losing the package.
        actor: FormId,
    },

    /// Reset an actor's AI/package selection.
    ResetAi {
        /// Actor reset.
        actor: FormId,
    },

    /// Add a note item to the player.
    AddNote {
        /// Note form added.
        note: FormId,
    },

    /// Award an achievement ID.
    AddAchievement {
        /// Achievement identifier.
        id: i32,
    },

    /// Activates one placed reference with an activating reference.
    Activate {
        /// Reference being activated.
        reference: FormId,

        /// Activating reference, usually the player.
        activator: FormId,
    },

    /// Hardcore mode changed.
    SetHardcore {
        /// New Hardcore state.
        enabled: bool,
    },
}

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

/// One stage script queued by `SetStage` for execution after the current script.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct QueuedStage {
    /// Quest owning the stage.
    pub(crate) quest: FormId,

    /// Stage index whose script should run.
    pub(crate) stage: u16,
}

/// Dynamic state written by scripts and drained by the runtime.
#[derive(Default)]
pub(crate) struct SharedState {
    /// Global variable overrides keyed by form.
    pub(crate) globals: BTreeMap<FormId, f32>,

    /// Reference enabled, scale and transform overrides keyed by form.
    pub(crate) references: BTreeMap<FormId, ReferenceState>,

    /// Latest quest script locals keyed by quest and script form.
    pub(crate) quest_locals: BTreeMap<FormId, Locals>,

    /// Remote local writes made by scripts during the current update.
    ///
    /// Keyed by target quest or script form, then variable kind and ID; the
    /// runtime applies them to the owning quest instance after each run.
    pub(crate) remote_writes: BTreeMap<FormId, BTreeMap<(u8, u16), f64>>,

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

    /// Quest stage, completion and objective state keyed by quest form.
    pub(crate) quests: BTreeMap<FormId, QuestRuntime>,

    /// Whether objectives are automatically displayed when stages pass them.
    pub(crate) auto_display_objectives: bool,

    /// Stage scripts queued by `SetStage` for the current frame.
    pub(crate) queued_stages: VecDeque<QueuedStage>,

    /// Quests requested to start by scripts.
    pub(crate) quest_starts: Vec<FormId>,

    /// Quests requested to stop by scripts.
    pub(crate) quest_stops: Vec<FormId>,

    /// Player identity and character-creation state visible to scripts.
    pub(crate) player: PlayerProfile,

    /// Player control categories disabled by scripts.
    pub(crate) controls: DisabledControls,

    /// UI, dialogue and progression actions queued for the session and host.
    pub(crate) actions: Vec<ScriptAction>,

    /// Selected message-box button index, or `-1` when none is waiting.
    pub(crate) button_pressed: i32,

    /// Replacement player feet pose requested by `MoveTo`/`SetPos`/`SetAngle`.
    pub(crate) player_transform: Option<Transform>,

    /// Replacement player scale requested by `SetScale`/`ModScale`.
    pub(crate) player_scale: Option<f32>,

    /// Reference that triggered the currently executing event script.
    pub(crate) action_ref: Option<FormId>,

    /// Whether an actor is currently in dialogue.
    pub(crate) talking: bool,

    /// Current furniture reference used by each actor.
    pub(crate) furniture: BTreeMap<FormId, FormId>,

    /// Active image-space modifier forms in apply order.
    pub(crate) image_spaces: Vec<FormId>,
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

    /// Marks a quest running at a stage and records the stage as done.
    pub(crate) fn record_stage(
        &mut self,
        quest: FormId,
        stage: i32,
        stage_index: u16,
    ) -> &mut QuestRuntime {
        let state = self.quests.entry(quest).or_default();

        state.running = true;
        state.stage = stage;
        state.stages_done.insert(stage_index);

        state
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
