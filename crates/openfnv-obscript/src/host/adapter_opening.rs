//! Opening, dialogue and quest host methods on the script adapter.

use openfnv_core::FormId;

use super::super::error::ScriptError;
use super::super::state::{DisabledControls, PlayerProfile, ScriptAction};
use super::actor::support::require_actor;
use super::adapter::HostAdapter;
use super::{PLAYER_REFERENCE, ScriptHost};

impl ScriptHost for HostAdapter<'_> {
    fn push_action(&mut self, action: ScriptAction) -> Result<(), ScriptError> {
        self.shared.presentation.actions.push(action);

        Ok(())
    }

    fn take_button_pressed(&mut self) -> i32 {
        let value = self.shared.presentation.ui_flags.button_pressed;
        self.shared.presentation.ui_flags.button_pressed = -1;

        value
    }

    fn player_profile(&self) -> PlayerProfile {
        self.shared.presentation.player.clone()
    }

    fn set_player_profile(&mut self, profile: PlayerProfile) {
        self.shared.presentation.player = profile;
    }

    fn sex_change(&mut self, actor: FormId, male: bool) -> Result<(), ScriptError> {
        if actor == PLAYER_REFERENCE {
            self.shared.presentation.player.sex_male = male;
        } else if require_actor(self.world, actor)? {
            self.shared
                .actor_state
                .actors
                .entry(actor)
                .or_default()
                .sex_override = Some(!male);
        }

        Ok(())
    }

    fn in_chargen(&self) -> bool {
        self.shared.presentation.player.in_chargen
    }

    fn set_in_chargen(&mut self, value: bool) {
        self.shared.presentation.player.in_chargen = value;
    }

    fn is_player_tag_skill(&self, skill: openfnv_data::ActorValue) -> bool {
        self.shared.presentation.player.tag_skills.contains(&skill)
    }

    fn set_player_tag_skill(
        &mut self,
        skill: openfnv_data::ActorValue,
        slot: i32,
    ) -> Result<(), ScriptError> {
        let slot = usize::try_from(slot).ok();

        if let Some(slot) = slot
            && slot < 3
        {
            let tags = &mut self.shared.presentation.player.tag_skills;

            while tags.len() <= slot {
                tags.push(skill);
            }

            if let Some(entry) = tags.get_mut(slot) {
                *entry = skill;
            }

            tags.truncate(3);
        }

        Ok(())
    }

    fn is_hardcore(&self) -> bool {
        self.shared.presentation.player.hardcore
    }

    fn set_hardcore(&mut self, enabled: bool) {
        self.shared.presentation.player.hardcore = enabled;
    }

    fn player_controls(&self) -> DisabledControls {
        self.shared.presentation.controls
    }

    fn set_player_controls(&mut self, controls: DisabledControls) {
        self.shared.presentation.controls = controls;
    }

    fn is_talking(&self, actor: FormId) -> bool {
        let _ = actor;

        self.shared.presentation.ui_flags.talking
    }

    fn is_action_ref(&self, owner: FormId, target: FormId) -> bool {
        let _ = owner;

        self.shared.presentation.action_ref == Some(target)
    }

    fn current_furniture_ref(&self, actor: FormId) -> Option<FormId> {
        self.shared.reference_state.furniture.get(&actor).copied()
    }

    fn is_image_space_active(&self, modifier: FormId) -> bool {
        self.shared.presentation.image_spaces.contains(&modifier)
    }

    fn apply_image_space(
        &mut self,
        modifier: FormId,
        duration: Option<openfnv_core::Seconds>,
    ) -> Result<(), ScriptError> {
        if !self.shared.presentation.image_spaces.contains(&modifier) {
            self.shared.presentation.image_spaces.push(modifier);
        }

        let duration = duration.map(|seconds| seconds.value());

        self.shared
            .presentation
            .actions
            .push(ScriptAction::ApplyImageSpaceModifier { modifier, duration });

        Ok(())
    }

    fn remove_image_space(&mut self, modifier: FormId) -> Result<(), ScriptError> {
        self.shared
            .presentation
            .image_spaces
            .retain(|entry| *entry != modifier);
        self.shared
            .presentation
            .actions
            .push(ScriptAction::RemoveImageSpaceModifier { modifier });

        Ok(())
    }

    fn quest_stage(&self, quest: FormId) -> Result<i32, ScriptError> {
        Ok(self.quest_state(quest)?.map_or(0, |state| state.stage))
    }

    fn stage_done(&self, quest: FormId, stage: i32) -> Result<bool, ScriptError> {
        let state = self.quest_state(quest)?;

        Ok(u16::try_from(stage)
            .is_ok_and(|stage| state.is_some_and(|state| state.stages_done.contains(&stage))))
    }

    fn quest_running(&self, quest: FormId) -> Result<bool, ScriptError> {
        Ok(self.quest_state(quest)?.is_some_and(|state| state.running))
    }

    fn quest_completed(&self, quest: FormId) -> Result<bool, ScriptError> {
        Ok(self
            .quest_state(quest)?
            .is_some_and(|state| state.completed))
    }

    fn set_stage(&mut self, quest: FormId, stage: i32) -> Result<(), ScriptError> {
        self.check_quest(quest)?;

        let Ok(stage_index) = u16::try_from(stage) else {
            return Err(ScriptError::BadArguments);
        };
        self.shared.record_stage(quest, stage, stage_index);

        self.shared
            .quest_state
            .queued_stages
            .push_back(super::super::state::QueuedStage {
                quest,
                stage_index: crate::state::QueuedStageIndex { stage: stage_index },
            });

        Ok(())
    }

    fn start_quest(&mut self, quest: FormId) -> Result<(), ScriptError> {
        let state = self.entry_quest(quest)?;

        if !state.running {
            state.running = true;
            self.shared.quest_state.quest_starts.push(quest);
        }

        Ok(())
    }

    fn stop_quest(&mut self, quest: FormId) -> Result<(), ScriptError> {
        self.entry_quest(quest)?.running = false;
        self.request_quest_stop(quest);

        Ok(())
    }

    fn complete_quest(&mut self, quest: FormId) -> Result<(), ScriptError> {
        let state = self.entry_quest(quest)?;

        state.running = false;
        state.completed = true;
        self.request_quest_stop(quest);

        Ok(())
    }

    fn set_objective_displayed(
        &mut self,
        quest: FormId,
        objective: i32,
        state: bool,
    ) -> Result<(), ScriptError> {
        self.objective_entry(quest, objective)?.displayed = state;

        Ok(())
    }

    fn set_objective_completed(
        &mut self,
        quest: FormId,
        objective: i32,
        state: bool,
    ) -> Result<(), ScriptError> {
        self.objective_entry(quest, objective)?.completed = state;

        Ok(())
    }

    fn objective_displayed(&self, quest: FormId, objective: i32) -> Result<bool, ScriptError> {
        self.objective_flag(quest, objective, false)
    }

    fn objective_completed(&self, quest: FormId, objective: i32) -> Result<bool, ScriptError> {
        self.objective_flag(quest, objective, true)
    }

    fn complete_all_objectives(&mut self, quest: FormId) -> Result<(), ScriptError> {
        self.check_quest(quest)?;

        if let Some(runtime) = self.shared.quest_state.quests.get_mut(&quest) {
            for objective in runtime.objectives.values_mut() {
                objective.completed = true;
            }
        }

        let objectives: Vec<u16> = self
            .world
            .form(quest)
            .and_then(|handle| self.world.quest_data(handle))
            .map(|quest| quest.objectives.iter().map(|entry| entry.index).collect())
            .unwrap_or_default();

        for objective in objectives {
            self.shared
                .quest_state
                .quests
                .entry(quest)
                .or_default()
                .objectives
                .entry(objective)
                .or_default()
                .completed = true;
        }

        Ok(())
    }

    fn set_auto_display_objectives(&mut self, enabled: bool) {
        self.shared.quest_state.auto_display_objectives = enabled;
    }
}
