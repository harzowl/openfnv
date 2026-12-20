//! Opening quest launch and modal state transitions for messages and identity.

use openfnv_core::FormId;

use super::Session;
use super::opening_ui::{MessageModal, OpeningModal, appearance_options};
use crate::character::{Appearance, CharacterSheet, Sex};

impl Session {
    /// Initializes modal drafts from the current character sheet.
    pub(crate) fn prepare_opening_modal(&mut self) {
        self.prepare_appearance_modal();

        match self.opening_ui.modal.as_mut() {
            Some(OpeningModal::Name { modal }) if modal.buffer.is_empty() => {
                modal.buffer = self.character_sheet.name().to_string();
            }
            Some(OpeningModal::Tags { modal }) if modal.selected.is_empty() => {
                modal.selected = self
                    .character_sheet
                    .tags()
                    .iter()
                    .copied()
                    .take(modal.count)
                    .collect();
            }
            Some(OpeningModal::Traits { modal }) if modal.selected.is_empty() => {
                modal.selected = self.character_sheet.traits().to_vec();
            }
            _ => {}
        }
    }

    /// Fills the appearance draft and race option lists when the editor opens.
    fn prepare_appearance_modal(&mut self) {
        let Some(OpeningModal::Appearance { modal }) = self.opening_ui.modal.as_mut() else {
            return;
        };

        if modal.draft == Appearance::default() {
            modal.draft = *self.character_sheet.appearance();
            modal.sex = self.character_sheet.sex();
            modal.race = self.character_sheet.race();
        }

        let race = modal.race;

        self.refresh_appearance_options(race);
    }

    /// Loads hair and eye options for one race and repairs invalid selections.
    fn refresh_appearance_options(&mut self, race: FormId) {
        let (hair_styles, eye_colors) = self.with_world(|world| appearance_options(world, race));

        if let Some(OpeningModal::Appearance { modal }) = self.opening_ui.modal.as_mut() {
            modal.hair_styles = hair_styles;
            modal.eye_colors = eye_colors;
            ensure_appearance_selection(modal);
        }
    }

    /// Starts the shipped opening quest in the Doc Mitchell house.
    ///
    /// Enables `VCG00` and runs stage 0. Movie playback is skipped by the
    /// command implementation under #530 and the stage script advances to the
    /// wake-up sequence.
    pub fn start_opening(&mut self) -> bool {
        let quest = self.with_world(|world| {
            world.quests().find_map(|(handle, data)| {
                (data.editor_id.as_deref() == Some("VCG00"))
                    .then(|| world.form_data(handle).map(|form| form.id()))
                    .flatten()
            })
        });
        let Some(quest) = quest else {
            return false;
        };

        let world = std::sync::Arc::clone(&self.world);
        let guard = world
            .write()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let started = if self.script.start_quest(&guard, quest) {
            self.script.set_stage(&guard, quest, 0)
        } else {
            false
        };
        drop(guard);

        if started {
            self.opening_started = true;
            self.apply_script_results();
        }

        started
    }

    /// Returns the currently displayed opening modal.
    #[must_use]
    pub fn opening_modal(&self) -> Option<&OpeningModal> {
        self.opening_ui.modal.as_ref()
    }

    /// Returns whether an opening modal is pausing simulation.
    #[must_use]
    pub fn opening_modal_open(&self) -> bool {
        self.opening_ui.modal.is_some()
    }

    /// Returns message forms already shown by the opening tutorial flow.
    #[must_use]
    pub fn tutorial_flags(&self) -> Vec<FormId> {
        self.opening_ui.tutorial_flags()
    }

    /// Drains non-modal opening notifications queued for the HUD.
    pub fn take_opening_notifications(&mut self) -> Vec<MessageModal> {
        self.opening_ui.take_notifications()
    }

    /// Returns and clears a script-requested autosave flag.
    pub fn take_autosave_request(&mut self) -> bool {
        std::mem::take(&mut self.opening_ui.autosave_requested)
    }

    /// Confirms the front message modal with an optional button index.
    pub fn confirm_opening_message(&mut self, button: Option<usize>) -> bool {
        let Some(OpeningModal::Message { modal }) = self.opening_ui.modal.take() else {
            return false;
        };

        if modal.waits_for_script {
            let pressed = button
                .or_else(|| (modal.buttons.len() <= 1).then_some(0))
                .map_or(0, |button| i32::try_from(button).unwrap_or(0));
            self.script.set_button_pressed(pressed);
        }

        self.opening_ui.show_next_message();
        self.prepare_opening_modal();

        true
    }

    /// Pushes one character into the name-entry buffer.
    pub fn opening_name_push(&mut self, character: char) {
        if let Some(OpeningModal::Name { modal }) = self.opening_ui.modal.as_mut()
            && modal.buffer.len() + character.len_utf8() <= 32
            && !matches!(character, '\\' | '~')
        {
            modal.buffer.push(character);
            modal.error = None;
        }
    }

    /// Removes the last character from the name-entry buffer.
    pub fn opening_name_backspace(&mut self) {
        if let Some(OpeningModal::Name { modal }) = self.opening_ui.modal.as_mut() {
            modal.buffer.pop();
            modal.error = None;
        }
    }

    /// Confirms the name-entry dialog when the current name is valid.
    pub fn confirm_opening_name(&mut self) -> bool {
        let Some(OpeningModal::Name { modal }) = self.opening_ui.modal.as_ref() else {
            return false;
        };
        let name = modal.buffer.clone();

        if !CharacterSheet::valid_name(&name) {
            if let Some(OpeningModal::Name { modal }) = self.opening_ui.modal.as_mut() {
                modal.error = Some("Enter a valid name.".to_string());
            }

            return false;
        }

        self.opening_ui.modal = None;
        self.character_sheet.set_name(name);
        self.push_character_profile();

        true
    }

    /// Moves the selected appearance editor row.
    pub fn opening_appearance_move(&mut self, delta: i32, rows: usize) {
        if let Some(OpeningModal::Appearance { modal }) = self.opening_ui.modal.as_mut()
            && rows > 0
        {
            let rows = i32::try_from(rows).unwrap_or(i32::MAX);
            modal.selected = ((modal.selected as i32 + delta).rem_euclid(rows)) as usize;
        }
    }

    /// Adjusts the selected appearance preset field by one step.
    pub fn opening_appearance_adjust(&mut self, delta: i32) -> bool {
        let Some(OpeningModal::Appearance { modal }) = self.opening_ui.modal.as_mut() else {
            return false;
        };
        let mut changed_race = None;

        match modal.selected {
            0 => {
                modal.sex = if modal.sex.is_female() {
                    Sex::Male
                } else {
                    Sex::Female
                };
            }
            1 => {
                if !modal.races.is_empty() {
                    let current = modal
                        .races
                        .iter()
                        .position(|(form, _)| *form == modal.race)
                        .unwrap_or(0) as i32;
                    let next = (current + delta).rem_euclid(modal.races.len() as i32) as usize;
                    modal.race = modal.races[next].0;
                    changed_race = Some(modal.race);
                }
            }
            2 => {
                modal.draft.face_preset =
                    (i32::from(modal.draft.face_preset) + delta).rem_euclid(8) as u16;
            }
            3 => cycle_option(&modal.hair_styles, &mut modal.draft.hair_style, delta),
            4 => adjust_color(&mut modal.draft.hair_color.red, delta),
            5 => adjust_color(&mut modal.draft.hair_color.green, delta),
            6 => adjust_color(&mut modal.draft.hair_color.blue, delta),
            7 => cycle_option(&modal.eye_colors, &mut modal.draft.eye_color, delta),
            8 => {
                modal.draft.skin_tone =
                    (i32::from(modal.draft.skin_tone) + delta).rem_euclid(6) as u8;
            }
            _ => {}
        }

        if let Some(race) = changed_race {
            self.refresh_appearance_options(race);
        }

        true
    }

    /// Resets the appearance draft to the default preset.
    pub fn opening_appearance_reset(&mut self) {
        if let Some(OpeningModal::Appearance { modal }) = self.opening_ui.modal.as_mut() {
            modal.draft = Appearance::default();
            ensure_appearance_selection(modal);
        }
    }

    /// Commits the appearance preset draft and closes the Reflectron.
    pub fn confirm_opening_appearance(&mut self) -> bool {
        let Some(OpeningModal::Appearance { modal }) = self.opening_ui.modal.take() else {
            return false;
        };
        self.character_sheet.set_sex(modal.sex);
        self.character_sheet.set_race(modal.race);
        self.character_sheet.set_appearance(modal.draft);
        self.push_character_profile();
        self.run_menu_mode(1036);

        true
    }
}

/// Adjusts one 8-bit hair colour channel by one 16-point step.
fn adjust_color(channel: &mut u8, delta: i32) {
    *channel = (i32::from(*channel) + delta * 16).clamp(0, 255) as u8;
}

/// Cycles one optional appearance form within its race option list.
fn cycle_option(options: &[(FormId, String)], selected: &mut Option<FormId>, delta: i32) {
    if options.is_empty() {
        return;
    }

    let current = options
        .iter()
        .position(|(form, _)| Some(*form) == *selected)
        .unwrap_or(0) as i32;
    let next = (current + delta).rem_euclid(options.len() as i32) as usize;
    *selected = Some(options[next].0);
}

/// Selects the first available hair style and eye colour when none is valid.
fn ensure_appearance_selection(modal: &mut super::opening_ui::AppearanceModal) {
    let valid_hair = modal
        .draft
        .hair_style
        .is_some_and(|form| modal.hair_styles.iter().any(|(option, _)| *option == form));

    if !valid_hair {
        modal.draft.hair_style = modal.hair_styles.first().map(|(form, _)| *form);
    }

    let valid_eyes = modal
        .draft
        .eye_color
        .is_some_and(|form| modal.eye_colors.iter().any(|(option, _)| *option == form));

    if !valid_eyes {
        modal.draft.eye_color = modal.eye_colors.first().map(|(form, _)| *form);
    }
}
