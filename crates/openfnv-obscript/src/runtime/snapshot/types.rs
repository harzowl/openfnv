//! Serializable script runtime snapshot records.

use std::ops::{Deref, DerefMut};

use openfnv_core::FormId;
use openfnv_data::DisabledControls;

use crate::state::{ReferenceExtraOverrides, ReferenceShapeOverrides};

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

/// Saved active, completion and highest-stage state of one quest.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct QuestSnapshotProgress {
    /// Whether the quest has finished.
    pub completed: bool,

    /// Whether the quest is currently active.
    pub running: bool,

    /// Highest stage index set on the quest.
    pub stage: i32,
}

/// Saved quest state.
#[derive(Debug, Clone, PartialEq)]
pub struct QuestSnapshot {
    /// Quest form identified by this snapshot.
    pub quest: FormId,

    /// Active, completion and highest-stage state.
    pub progress: QuestSnapshotProgress,

    /// Objective display and completion flags in quest order.
    pub objectives: Vec<ObjectiveSnapshot>,

    /// Completed stages.
    pub stages: Vec<u16>,

    /// Quest script local variables.
    pub locals: Vec<LocalSnapshot>,
}

impl Deref for QuestSnapshot {
    type Target = QuestSnapshotProgress;

    fn deref(&self) -> &Self::Target {
        &self.progress
    }
}

impl DerefMut for QuestSnapshot {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.progress
    }
}

/// Saved door lock override for one placed reference.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReferenceLockSnapshot {
    /// Lock difficulty level byte reported by `GetLockLevel`.
    pub level: u8,

    /// Whether the lock currently blocks activation.
    pub locked: bool,

    /// Broken-lock progress word retained across unlock operations.
    pub broken_stage: u32,
}

/// Saved reference override state.
#[derive(Debug, Clone, PartialEq)]
pub struct ReferenceSnapshot {
    /// Placed reference form owning the overrides.
    pub form: FormId,

    /// Placement, enable, door, destruction and health overrides.
    pub shape: ReferenceShapeOverrides,

    /// Ownership, barter and door-use overrides.
    pub extra: ReferenceExtraOverrides,

    /// Lock override recorded by `Lock` or `UnLock`.
    pub lock: Option<ReferenceLockSnapshot>,
}

impl Deref for ReferenceSnapshot {
    type Target = ReferenceShapeOverrides;

    fn deref(&self) -> &Self::Target {
        &self.shape
    }
}

impl DerefMut for ReferenceSnapshot {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.shape
    }
}

/// Floating-point value stored by one global override.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct SnapshotValue {
    /// Floating-point value stored by the script.
    pub value: f32,
}

/// Saved global variable override for one global form.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GlobalSnapshot {
    /// Global form whose runtime value was overridden.
    pub form: FormId,

    /// Floating-point value stored by the script.
    pub amount: SnapshotValue,
}

impl Deref for GlobalSnapshot {
    type Target = SnapshotValue;

    fn deref(&self) -> &Self::Target {
        &self.amount
    }
}

impl DerefMut for GlobalSnapshot {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.amount
    }
}

/// Saved furniture assignment for one actor reference.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FurnitureSnapshot {
    /// Actor reference using the furniture.
    pub actor: FormId,

    /// Furniture reference assigned to the actor.
    pub furniture: FormId,
}

/// Objective, dialogue and audio-timing flags captured in a script snapshot.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ScriptSnapshotFlags {
    /// Automatic objective display.
    pub auto_display_objectives: bool,

    /// Whether an actor is currently in dialogue.
    pub talking: bool,
}

/// Saved script runtime state.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ScriptSnapshot {
    /// Script global overrides in form-key order.
    pub globals: Vec<GlobalSnapshot>,

    /// Quest states.
    pub quests: Vec<QuestSnapshot>,

    /// Quest locals keyed by form.
    pub quest_locals: Vec<LocalsSnapshot>,

    /// Reference locals keyed by form.
    pub reference_locals: Vec<LocalsSnapshot>,

    /// Reference overrides.
    pub references: Vec<ReferenceSnapshot>,

    /// Furniture assignments in actor-key order.
    pub furniture: Vec<FurnitureSnapshot>,

    /// Disabled controls.
    pub controls: DisabledControls,

    /// Automatic objective display and dialogue flags.
    pub flags: ScriptSnapshotFlags,

    /// Active image-space modifiers.
    pub image_spaces: Vec<FormId>,

    /// Player scale request.
    pub player_scale: Option<f32>,
}

impl Deref for ScriptSnapshot {
    type Target = ScriptSnapshotFlags;

    fn deref(&self) -> &Self::Target {
        &self.flags
    }
}

impl DerefMut for ScriptSnapshot {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.flags
    }
}
