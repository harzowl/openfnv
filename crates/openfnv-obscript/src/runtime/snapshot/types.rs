//! Serializable script runtime snapshot records.

use openfnv_core::FormId;
use openfnv_data::Transform;

use crate::state::DisabledControls;

/// Saved local variable value.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LocalSnapshot {
    /// Compiler variable ID.
    pub id: u32,

    /// Stored double value.
    pub value: f64,
}

/// Saved locals for one form.
#[derive(Debug, Clone, PartialEq)]
pub struct LocalsSnapshot {
    /// Form owning the locals.
    pub form: FormId,

    /// Variable values.
    pub values: Vec<LocalSnapshot>,
}

/// Saved quest objective flags.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ObjectiveSnapshot {
    /// Objective index in the owning quest record.
    pub index: u16,

    /// Whether the HUD currently shows this objective.
    pub displayed: bool,

    /// Whether this objective has been marked complete.
    pub completed: bool,
}

/// Saved quest state.
#[derive(Debug, Clone, PartialEq)]
pub struct QuestSnapshot {
    /// Quest form identified by this snapshot.
    pub quest: FormId,

    /// Whether the quest has finished.
    pub completed: bool,

    /// Whether the quest is currently active.
    pub running: bool,

    /// Highest stage index set on the quest.
    pub stage: i32,

    /// Objective display and completion flags in quest order.
    pub objectives: Vec<ObjectiveSnapshot>,

    /// Completed stages.
    pub stages: Vec<u16>,

    /// Quest script local variables.
    pub locals: Vec<LocalSnapshot>,
}

/// Saved reference override state.
#[derive(Debug, Clone, PartialEq)]
pub struct ReferenceSnapshot {
    /// Placed reference form owning the overrides.
    pub form: FormId,

    /// Enabled override.
    pub enabled: Option<bool>,

    /// Transform override.
    pub transform: Option<Transform>,

    /// Scale override.
    pub scale: Option<f32>,

    /// Destruction override.
    pub destroyed: Option<bool>,

    /// Open state override.
    pub open_state: Option<u8>,

    /// Default open override.
    pub default_open: Option<bool>,

    /// Lock override as `(level, locked, broken_stage)`.
    pub lock: Option<(u8, bool, u32)>,

    /// Health override.
    pub health: Option<f32>,

    /// Barter gold override.
    pub barter_gold: Option<i32>,

    /// Merchant container override.
    pub merchant_container: Option<FormId>,

    /// Minimal use override.
    pub minimal_use: Option<bool>,
}

/// Saved script runtime state.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ScriptSnapshot {
    /// Script global overrides.
    pub globals: Vec<(FormId, f32)>,

    /// Quest states.
    pub quests: Vec<QuestSnapshot>,

    /// Quest locals keyed by form.
    pub quest_locals: Vec<LocalsSnapshot>,

    /// Reference locals keyed by form.
    pub reference_locals: Vec<LocalsSnapshot>,

    /// Reference overrides.
    pub references: Vec<ReferenceSnapshot>,

    /// Furniture assignments.
    pub furniture: Vec<(FormId, FormId)>,

    /// Disabled controls.
    pub controls: DisabledControls,

    /// Automatic objective display.
    pub auto_display_objectives: bool,

    /// Active image-space modifiers.
    pub image_spaces: Vec<FormId>,

    /// Player scale request.
    pub player_scale: Option<f32>,

    /// Whether an actor is currently in dialogue.
    pub talking: bool,
}
