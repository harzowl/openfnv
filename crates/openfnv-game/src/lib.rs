#![deny(unsafe_code)]

//! The playable session: world, physics, character and the fixed step.
//!
//! The host supplies input and a frame delta. The session owns the step order
//! so a headless test and the Bevy app run the same loop.

mod character;
mod error;
mod session;
mod startup;

#[cfg(test)]
mod tests;

pub use character::{
    Appearance, CharacterSheet, CombatSkillValues, DerivedStats, ExtremeSpecial,
    GeneralSkillValues, Sex, Skill, SkillSheet, Special, SpecialDeviation, StatSettings,
};
pub use error::{Result, SessionError};
pub use openfnv_obscript::{
    ActiveActivator, InventoryStack, ScriptLocalsView, ScriptVariableKind, ScriptVariableValue,
    ShowVarsSnapshot,
};
pub use session::{
    AppearanceModal, DialogueCameraView, DialogueLineView, DialogueTopicChoice, DialogueVoiceAsset,
    Input, InputControls, LipError, LipSync, LipWeights, MessageModal, MouseMotion, NameModal,
    OpeningModal, PhonemeChannel, Pose, Session, SpecialModal, TagsModal, TraitsModal,
    eye_color_label, face_preset_label, hair_style_label, race_label, sex_label, skin_tone_label,
    special_attribute, special_label,
};
pub use session::{TerrainAddStats, TerrainCellSnapshot, TerrainWindowSnapshot};
pub use startup::StartupWorld;
