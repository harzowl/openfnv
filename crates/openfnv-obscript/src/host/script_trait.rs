//! Command-side script host operations with default no-op bindings.

use openfnv_core::{FormId, Seconds};
use openfnv_data::ActorValue;

use super::super::error::ScriptError;
use super::super::state::{DisabledControls, PlayerProfile, ScriptAction};
use super::{ActorHost, InventoryHost, ScriptCoreHost, WorldHost};

/// Command side of the script VM, implemented by the session host adapter.
pub trait ScriptHost: ScriptCoreHost + InventoryHost + WorldHost + ActorHost {
    /// Queues one session or host action raised by a script.
    fn push_action(&mut self, _action: ScriptAction) -> Result<(), ScriptError> {
        Ok(())
    }

    /// Returns the selected message-box button and clears it.
    fn take_button_pressed(&mut self) -> i32 {
        -1
    }

    /// Returns the current player identity and character-creation profile.
    fn player_profile(&self) -> PlayerProfile {
        PlayerProfile::default()
    }

    /// Replaces the current player profile.
    fn set_player_profile(&mut self, _profile: PlayerProfile) {}

    /// Changes one actor's sex, updating the player profile for the player.
    fn sex_change(&mut self, _actor: FormId, _male: bool) -> Result<(), ScriptError> {
        Ok(())
    }

    /// Returns whether the player is currently in character generation.
    fn in_chargen(&self) -> bool {
        false
    }

    /// Records whether the player is in character generation.
    fn set_in_chargen(&mut self, _value: bool) {}

    /// Returns whether one skill is a current player tag skill.
    fn is_player_tag_skill(&self, _skill: ActorValue) -> bool {
        false
    }

    /// Sets one player class tag-skill slot.
    fn set_player_tag_skill(&mut self, _skill: ActorValue, _slot: i32) -> Result<(), ScriptError> {
        Ok(())
    }

    /// Returns whether Hardcore mode is enabled.
    fn is_hardcore(&self) -> bool {
        false
    }

    /// Enables or disables Hardcore survival rules.
    fn set_hardcore(&mut self, _enabled: bool) {}

    /// Returns the disabled player control categories.
    fn player_controls(&self) -> DisabledControls {
        DisabledControls::default()
    }

    /// Replaces the disabled player control categories.
    fn set_player_controls(&mut self, _controls: DisabledControls) {}

    /// Returns whether an actor is currently talking.
    fn is_talking(&self, _actor: FormId) -> bool {
        false
    }

    /// Returns whether a reference is the current event action reference.
    fn is_action_ref(&self, _owner: FormId, _target: FormId) -> bool {
        false
    }

    /// Returns the furniture reference currently used by an actor.
    fn current_furniture_ref(&self, _actor: FormId) -> Option<FormId> {
        None
    }

    /// Returns whether an actor currently uses a furniture reference.
    fn is_current_furniture_ref(&self, actor: FormId, furniture: FormId) -> bool {
        self.current_furniture_ref(actor) == Some(furniture)
    }

    /// Returns whether an image-space modifier form is active.
    fn is_image_space_active(&self, _modifier: FormId) -> bool {
        false
    }

    /// Applies one image-space modifier to the active list.
    fn apply_image_space(
        &mut self,
        _modifier: FormId,
        _duration: Option<Seconds>,
    ) -> Result<(), ScriptError> {
        Ok(())
    }

    /// Removes one image-space modifier from the active list.
    fn remove_image_space(&mut self, _modifier: FormId) -> Result<(), ScriptError> {
        Ok(())
    }

    /// Returns the quest stage, or zero before any stage is set.
    fn quest_stage(&self, _quest: FormId) -> Result<i32, ScriptError> {
        Ok(0)
    }

    /// Returns whether one quest stage was set.
    fn stage_done(&self, _quest: FormId, _stage: i32) -> Result<bool, ScriptError> {
        Ok(false)
    }

    /// Returns whether a quest is running.
    fn quest_running(&self, _quest: FormId) -> Result<bool, ScriptError> {
        Ok(false)
    }

    /// Returns whether a quest is completed.
    fn quest_completed(&self, _quest: FormId) -> Result<bool, ScriptError> {
        Ok(false)
    }

    /// Sets a quest stage and queues its stage script.
    fn set_stage(&mut self, _quest: FormId, _stage: i32) -> Result<(), ScriptError> {
        Ok(())
    }

    /// Starts a quest.
    fn start_quest(&mut self, _quest: FormId) -> Result<(), ScriptError> {
        Ok(())
    }

    /// Stops a quest.
    fn stop_quest(&mut self, _quest: FormId) -> Result<(), ScriptError> {
        Ok(())
    }

    /// Completes a quest.
    fn complete_quest(&mut self, _quest: FormId) -> Result<(), ScriptError> {
        Ok(())
    }

    /// Marks one quest objective visible in the HUD.
    fn set_objective_displayed(
        &mut self,
        _quest: FormId,
        _objective: i32,
        _state: bool,
    ) -> Result<(), ScriptError> {
        Ok(())
    }

    /// Marks one quest objective complete on the quest tracker.
    fn set_objective_completed(
        &mut self,
        _quest: FormId,
        _objective: i32,
        _state: bool,
    ) -> Result<(), ScriptError> {
        Ok(())
    }

    /// Reports whether one quest objective is visible in the HUD.
    fn objective_displayed(&self, _quest: FormId, _objective: i32) -> Result<bool, ScriptError> {
        Ok(false)
    }

    /// Reports whether one quest objective is marked complete.
    fn objective_completed(&self, _quest: FormId, _objective: i32) -> Result<bool, ScriptError> {
        Ok(false)
    }

    /// Completes every objective on a quest.
    fn complete_all_objectives(&mut self, _quest: FormId) -> Result<(), ScriptError> {
        Ok(())
    }

    /// Sets whether objectives display automatically.
    fn set_auto_display_objectives(&mut self, _enabled: bool) {}
}
