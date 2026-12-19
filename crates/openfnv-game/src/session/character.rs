//! Session access to player identity, character-creation state and opening startup.

use openfnv_core::FormId;
use openfnv_data::ActorAttributes;
use openfnv_obscript::{DisabledControls, PlayerProfile, ScriptAction};

use crate::character::{CharacterRestore, CharacterSheet, Sex, Skill, Special};

use super::Session;

impl Session {
    /// Returns the current player identity and character-creation state.
    #[must_use]
    pub const fn character(&self) -> &CharacterSheet {
        &self.character_sheet
    }

    /// Replaces the player identity and character-creation state.
    pub fn set_character(&mut self, character: CharacterSheet) {
        self.character_sheet = character;
        self.push_character_profile();
    }

    /// Pushes the current character sheet into the script player profile.
    pub(crate) fn push_character_profile(&mut self) {
        let sheet = &self.character_sheet;
        let profile = PlayerProfile {
            name: sheet.name().to_string(),
            sex_male: !sheet.sex().is_female(),
            race: sheet.race(),
            special: ActorAttributes::from(*sheet.special()),
            tag_skills: sheet.tag_actor_values(),
            traits: sheet.traits().to_vec(),
            hardcore: sheet.hardcore(),
            level: sheet.level(),
            xp: sheet.xp(),
            in_chargen: self.script.profile().in_chargen,
        };

        self.script.set_profile(profile);
    }

    /// Copies script-driven identity and progression changes back to the sheet.
    pub(crate) fn sync_profile_to_character(&mut self) {
        let profile = self.script.profile().clone();
        let appearance = *self.character_sheet.appearance();
        let sex = if profile.sex_male {
            Sex::Male
        } else {
            Sex::Female
        };
        let special = Special::from(profile.special);
        let tags: Vec<Skill> = profile
            .tag_skills
            .iter()
            .filter_map(|value| Skill::from_actor_value(*value))
            .collect();
        let restored = CharacterSheet::restore(CharacterRestore {
            name: profile.name,
            sex,
            race: profile.race,
            special,
            tags,
            traits: profile.traits,
            hardcore: profile.hardcore,
            level: profile.level,
            xp: profile.xp,
            appearance,
        });

        if self.character_sheet != restored {
            self.character_sheet = restored;
        }
    }

    /// Returns and clears the script actions queued for the host.
    pub fn take_script_actions(&mut self) -> Vec<ScriptAction> {
        std::mem::take(&mut self.script_actions)
    }

    /// Returns the active image-space modifier forms.
    #[must_use]
    pub fn active_image_spaces(&self) -> Vec<FormId> {
        self.script.active_image_spaces().to_vec()
    }

    /// Returns the disabled player control categories.
    #[must_use]
    pub fn disabled_controls(&self) -> DisabledControls {
        self.script.player_controls()
    }

    /// Returns the script-requested player scale.
    #[must_use]
    pub const fn player_scale(&self) -> f32 {
        self.player_scale
    }

    /// Applies one dialog/message button result to the script runtime.
    pub fn press_message_button(&mut self, button: i32) {
        self.script.set_button_pressed(button);
    }

    /// Runs MenuMode blocks matching a closed menu id such as RaceSexMenu (1036).
    pub fn run_menu_mode(&mut self, menu_id: i32) {
        if self
            .with_script_world(|script, world, view| {
                script.run_menu_mode(world, view, menu_id);
            })
            .is_some()
        {
            self.apply_script_results();
        }
    }

    /// Runs one attached reference event block with the current session view.
    pub fn run_reference_event(&mut self, reference: FormId, block_id: i16) -> bool {
        let Some(found) = self.with_script_world(|script, world, view| {
            script.run_reference_event(world, view, reference, block_id)
        }) else {
            return false;
        };

        self.apply_script_results();

        found
    }

    /// Runs one dialogue result script body with the current session view.
    pub fn run_result_script(&mut self, script: &openfnv_data::Script) {
        if self
            .with_script_world(|runtime, world, view| {
                runtime.run_result_script(world, view, script);
            })
            .is_some()
        {
            self.apply_script_results();
        }
    }

    /// Applies script-requested player pose, scale, globals and actions.
    pub(crate) fn apply_script_results(&mut self) {
        self.apply_runtime_effects();
        self.drain_script_actions();
        self.apply_runtime_effects();
    }

    /// Applies pose, scale, clock and profile changes queued by scripts.
    fn apply_runtime_effects(&mut self) {
        if let Some(transform) = self.script.take_player_transform() {
            self.teleport_player_to(transform.position);
            self.rotation = super::player::access::player_rotation(transform.rotation);
        }

        if let Some(scale) = self.script.take_player_scale() {
            self.player_scale = scale;
        }

        let hour_form = self.with_world(|world| world.global_form_by_editor_id("GameHour"));
        let hour = hour_form.and_then(|id| self.script.global_override(id));

        if let Some(value) = hour.filter(|value| value.is_finite()) {
            self.game_hour = value.rem_euclid(24.0);
        }

        self.sync_profile_to_character();
    }

    /// Drains script actions into dialogue, opening UI and host queues.
    pub(crate) fn drain_script_actions(&mut self) {
        for _ in 0..256 {
            let actions = self.script.take_actions();

            if actions.is_empty() {
                break;
            }

            for action in actions {
                match &action {
                    ScriptAction::SayTo { .. } | ScriptAction::StartConversation { .. } => {
                        self.handle_dialogue_action(&action);
                        self.script_actions.push(action);
                    }
                    ScriptAction::Activate {
                        reference,
                        activator,
                    } => {
                        self.activate_script_reference(*reference, *activator);
                        self.script_actions.push(action);
                    }
                    ScriptAction::AddScriptPackage { .. }
                    | ScriptAction::RemoveScriptPackage { .. }
                    | ScriptAction::ResetAi { .. }
                    | ScriptAction::PlayIdle { .. }
                    | ScriptAction::LookAt { .. }
                    | ScriptAction::StopLook { .. } => {
                        self.handle_ai_action(&action);
                        self.script_actions.push(action);
                    }
                    _ => {
                        let world = self
                            .world
                            .read()
                            .unwrap_or_else(std::sync::PoisonError::into_inner);
                        self.opening_ui.handle_action(&world, &action);
                        drop(world);

                        self.prepare_opening_modal();
                        self.script_actions.push(action);
                    }
                }
            }
        }
    }
}
