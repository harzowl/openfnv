//! Saved quest, script and opening state records.

use std::ops::{Deref, DerefMut};

use openfnv_core::FormId;
use openfnv_data::{DisabledControls, Transform};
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

/// Saved active, completion and stage state of one quest.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub struct SavedQuestProgress {
    /// Whether the quest is currently active.
    #[serde(default)]
    pub running: bool,

    /// Whether the quest has finished.
    #[serde(default)]
    pub completed: bool,

    /// Highest stage index set on the quest.
    #[serde(default)]
    pub stage: i32,
}

/// Saved quest runtime state.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SavedQuestState {
    /// Quest form identified by the saved quest state.
    #[serde(with = "crate::serde_fields::form_id")]
    pub quest: FormId,

    /// Active, completion and stage state.
    #[serde(flatten)]
    pub progress: SavedQuestProgress,

    /// Completed stage indices.
    #[serde(default)]
    pub stages: Vec<u16>,

    /// Objective flags.
    #[serde(default)]
    pub objectives: Vec<SavedObjective>,
}

impl Deref for SavedQuestState {
    type Target = SavedQuestProgress;

    fn deref(&self) -> &Self::Target {
        &self.progress
    }
}

impl DerefMut for SavedQuestState {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.progress
    }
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

/// Saved placement, enable, scale and destruction overrides for one reference.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct SavedReferencePlacement {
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
}

/// Saved open-state overrides for one reference door.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct SavedReferenceDoor {
    /// Open/close state override.
    #[serde(default)]
    pub open_state: Option<u8>,

    /// Default-open override.
    #[serde(default)]
    pub default_open: Option<bool>,
}

/// Saved lock and health overrides for one reference.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub struct SavedReferenceCondition {
    /// Lock override.
    #[serde(default)]
    pub lock: Option<SavedLockState>,

    /// Health or condition percentage override.
    #[serde(default)]
    pub health: Option<f32>,
}

/// Saved script override for one placed reference.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SavedReferenceOverride {
    /// Placed reference form owning these overrides.
    #[serde(with = "crate::serde_fields::form_id")]
    pub form: FormId,

    /// Placement, enable, scale and destruction overrides.
    #[serde(flatten)]
    pub placement: SavedReferencePlacement,

    /// Door open-state overrides.
    #[serde(flatten)]
    pub door: SavedReferenceDoor,

    /// Lock and health overrides.
    #[serde(flatten)]
    pub condition: SavedReferenceCondition,
}

impl Default for SavedReferenceOverride {
    fn default() -> Self {
        Self {
            form: FormId::from_raw(0),
            placement: SavedReferencePlacement::default(),
            door: SavedReferenceDoor::default(),
            condition: SavedReferenceCondition::default(),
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
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SavedControls {
    /// Shared disabled-control flags.
    pub controls: DisabledControls,
}

impl Deref for SavedControls {
    type Target = DisabledControls;

    fn deref(&self) -> &Self::Target {
        &self.controls
    }
}

impl DerefMut for SavedControls {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.controls
    }
}

impl From<DisabledControls> for SavedControls {
    fn from(controls: DisabledControls) -> Self {
        Self { controls }
    }
}

impl From<SavedControls> for DisabledControls {
    fn from(saved: SavedControls) -> Self {
        saved.controls
    }
}

/// Saved script override, quest, local and furniture collections.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct SaveScriptRecords {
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
}

/// Saved script flags controlling objective display, dialogue and audio timing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct SaveScriptFlags {
    /// Automatic objective display flag.
    #[serde(default)]
    pub auto_display_objectives: bool,

    /// Whether an actor is in dialogue.
    #[serde(default)]
    pub talking: bool,

    /// Whether audio ignores the time multiplier.
    #[serde(default)]
    pub audio_ignore_time_multiplier: bool,
}

/// Dynamic script runtime state stored in a save.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct SaveScriptState {
    /// Script global, quest, local and reference collections.
    #[serde(flatten)]
    pub records: SaveScriptRecords,

    /// Disabled player controls.
    #[serde(default)]
    pub controls: SavedControls,

    /// Objective, dialogue and audio timing flags.
    #[serde(flatten)]
    pub flags: SaveScriptFlags,

    /// Active image-space modifiers.
    #[serde(default, with = "crate::serde_fields::form_id_list")]
    pub image_spaces: Vec<FormId>,

    /// Script-requested player scale.
    #[serde(default)]
    pub player_scale: Option<f32>,

    /// Global script time multiplier.
    #[serde(default)]
    pub time_multiplier: Option<f32>,
}

impl Deref for SaveScriptState {
    type Target = SaveScriptRecords;

    fn deref(&self) -> &Self::Target {
        &self.records
    }
}

impl DerefMut for SaveScriptState {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.records
    }
}

impl SaveScriptState {
    /// Returns whether every script field is at its default value.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.records == SaveScriptRecords::default()
            && self.controls == SavedControls::default()
            && self.flags == SaveScriptFlags::default()
            && self.image_spaces.is_empty()
            && self.player_scale.is_none()
            && self.time_multiplier.is_none()
    }
}

/// Opening-scene dialogue and trigger state stored in a save.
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
}

impl SaveOpeningState {
    /// Returns whether every opening field is at its default value.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.said_once.is_empty() && !self.exit_conversation_started && self.triggers.is_empty()
    }
}
