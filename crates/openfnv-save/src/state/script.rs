//! Saved quest, script and opening state records.

use openfnv_core::FormId;
use openfnv_data::Transform;
use serde::{Deserialize, Serialize};

use super::ChangedGlobal;

/// One saved local variable value.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct SavedLocalValue {
    /// Compiler variable ID.
    pub id: u32,

    /// Stored double value.
    pub value: f64,
}

/// Saved locals for one quest or reference script.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SavedLocals {
    /// Form owning the local snapshot.
    #[serde(with = "crate::serde_fields::form_id")]
    pub form: FormId,

    /// Variable values in ascending ID order.
    #[serde(default)]
    pub values: Vec<SavedLocalValue>,
}

/// Saved display and completion flags for one quest objective.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct SavedObjective {
    /// Objective index in the owning quest record.
    pub index: u16,

    /// Whether the HUD currently shows this objective.
    pub displayed: bool,

    /// Whether this objective has been marked complete.
    pub completed: bool,
}

/// Saved quest runtime state.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SavedQuestState {
    /// Quest form identified by the saved quest state.
    #[serde(with = "crate::serde_fields::form_id")]
    pub quest: FormId,

    /// Whether the quest is currently active.
    pub running: bool,

    /// Whether the quest has finished.
    pub completed: bool,

    /// Highest stage index set on the quest.
    pub stage: i32,

    /// Completed stage indices.
    #[serde(default)]
    pub stages: Vec<u16>,

    /// Objective flags.
    #[serde(default)]
    pub objectives: Vec<SavedObjective>,
}

/// Saved lock override fields.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct SavedLockState {
    /// Lock level.
    pub level: u8,

    /// Whether the lock currently blocks activation.
    pub locked: bool,

    /// Broken progress word.
    pub broken_stage: u32,
}

/// Saved script override for one placed reference.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SavedReferenceOverride {
    /// Placed reference form owning these overrides.
    #[serde(with = "crate::serde_fields::form_id")]
    pub form: FormId,

    /// Explicit enabled state.
    #[serde(default)]
    pub enabled: Option<bool>,

    /// Replacement transform.
    #[serde(default, with = "crate::serde_fields::option_transform")]
    pub transform: Option<Transform>,

    /// Replacement scale.
    #[serde(default)]
    pub scale: Option<f32>,

    /// Destruction state override.
    #[serde(default)]
    pub destroyed: Option<bool>,

    /// Open/close state override.
    #[serde(default)]
    pub open_state: Option<u8>,

    /// Default-open override.
    #[serde(default)]
    pub default_open: Option<bool>,

    /// Lock override.
    #[serde(default)]
    pub lock: Option<SavedLockState>,

    /// Health or condition percentage override.
    #[serde(default)]
    pub health: Option<f32>,
}

impl Default for SavedReferenceOverride {
    fn default() -> Self {
        Self {
            form: FormId::from_raw(0),
            enabled: None,
            transform: None,
            scale: None,
            destroyed: None,
            open_state: None,
            default_open: None,
            lock: None,
            health: None,
        }
    }
}

/// Saved furniture assignment.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct SavedFurniture {
    /// Actor reference occupying the furniture.
    #[serde(with = "crate::serde_fields::form_id")]
    pub actor: FormId,

    /// Furniture reference currently used by the actor.
    #[serde(with = "crate::serde_fields::form_id")]
    pub furniture: FormId,
}

/// Saved disabled player control categories.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct SavedControls {
    /// Movement disabled.
    #[serde(default)]
    pub movement: bool,

    /// Pip-Boy disabled.
    #[serde(default)]
    pub pipboy: bool,

    /// Fighting disabled.
    #[serde(default)]
    pub fighting: bool,

    /// Point-of-view disabled.
    #[serde(default)]
    pub pov: bool,

    /// Looking disabled.
    #[serde(default)]
    pub looking: bool,

    /// Rollover disabled.
    #[serde(default)]
    pub rollover: bool,

    /// Sneaking disabled.
    #[serde(default)]
    pub sneaking: bool,
}

/// Dynamic script runtime state stored in a save.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct SaveScriptState {
    /// Script global overrides.
    #[serde(default)]
    pub globals: Vec<ChangedGlobal>,

    /// Quest runtime states.
    #[serde(default)]
    pub quests: Vec<SavedQuestState>,

    /// Quest and script local variable snapshots.
    #[serde(default)]
    pub quest_locals: Vec<SavedLocals>,

    /// Reference script local snapshots.
    #[serde(default)]
    pub reference_locals: Vec<SavedLocals>,

    /// Reference overrides.
    #[serde(default)]
    pub references: Vec<SavedReferenceOverride>,

    /// Actor furniture assignments.
    #[serde(default)]
    pub furniture: Vec<SavedFurniture>,

    /// Disabled player controls.
    #[serde(default)]
    pub controls: SavedControls,

    /// Automatic objective display flag.
    #[serde(default)]
    pub auto_display_objectives: bool,

    /// Active image-space modifiers.
    #[serde(default, with = "crate::serde_fields::form_id_list")]
    pub image_spaces: Vec<FormId>,

    /// Script-requested player scale.
    #[serde(default)]
    pub player_scale: Option<f32>,

    /// Whether an actor is in dialogue.
    #[serde(default)]
    pub talking: bool,

    /// Global script time multiplier.
    #[serde(default)]
    pub time_multiplier: Option<f32>,

    /// Whether audio ignores the time multiplier.
    #[serde(default)]
    pub audio_ignore_time_multiplier: bool,
}

impl SaveScriptState {
    /// Returns whether every script field is at its default value.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.globals.is_empty()
            && self.quests.is_empty()
            && self.quest_locals.is_empty()
            && self.reference_locals.is_empty()
            && self.references.is_empty()
            && self.furniture.is_empty()
            && self.controls == SavedControls::default()
            && !self.auto_display_objectives
            && self.image_spaces.is_empty()
            && self.player_scale.is_none()
            && !self.talking
            && self.time_multiplier.is_none()
            && !self.audio_ignore_time_multiplier
    }
}

/// Saved AI package and idle assignment for one placed actor.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SavedActorAi {
    /// Actor reference owning this state.
    #[serde(with = "crate::serde_fields::form_id")]
    pub actor: FormId,

    /// Script package assigned through `AddScriptPackage`.
    #[serde(default, with = "crate::serde_fields::option_form_id")]
    pub script_package: Option<FormId>,

    /// Currently selected package.
    #[serde(default, with = "crate::serde_fields::option_form_id")]
    pub package: Option<FormId>,

    /// Current idle animation form.
    #[serde(default, with = "crate::serde_fields::option_form_id")]
    pub idle: Option<FormId>,

    /// Reference target selected by `LookAt` until `StopLook`.
    #[serde(default, with = "crate::serde_fields::option_form_id")]
    pub look_target: Option<FormId>,
}

impl Default for SavedActorAi {
    fn default() -> Self {
        Self {
            actor: FormId::from_raw(0),
            script_package: None,
            package: None,
            idle: None,
            look_target: None,
        }
    }
}

/// Opening-scene dialogue, trigger and actor AI state stored in a save.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct SaveOpeningState {
    /// Dialogue responses that are marked say-once and already played.
    #[serde(default, with = "crate::serde_fields::form_id_list")]
    pub said_once: Vec<FormId>,

    /// Whether the exit conversation has already started.
    #[serde(default)]
    pub exit_conversation_started: bool,

    /// Trigger references currently containing the player.
    #[serde(default, with = "crate::serde_fields::form_id_list")]
    pub triggers: Vec<FormId>,

    /// Actor package and idle presentation assignments.
    #[serde(default)]
    pub actor_ai: Vec<SavedActorAi>,

    /// Message forms already shown by opening tutorial message boxes.
    #[serde(default, with = "crate::serde_fields::form_id_list")]
    pub tutorial_flags: Vec<FormId>,
}

impl SaveOpeningState {
    /// Returns whether every opening field is at its default value.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.said_once.is_empty()
            && !self.exit_conversation_started
            && self.triggers.is_empty()
            && self.actor_ai.is_empty()
            && self.tutorial_flags.is_empty()
    }
}
