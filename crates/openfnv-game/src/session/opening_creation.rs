//! Opening SPECIAL, tag-skill and trait modal transitions and script views.

use openfnv_core::FormId;

use super::Session;
use super::opening_ui::{OpeningModal, special_attribute};
use crate::character::Skill;

impl Session {
    /// Moves the selected SPECIAL allocator row.
    pub fn opening_special_move(&mut self, delta: i32) {
        if let Some(OpeningModal::Special { modal }) = self.opening_ui.modal.as_mut() {
            modal.selected = ((modal.selected as i32 + delta).rem_euclid(7)) as usize;
        }
    }

    /// Adjusts one SPECIAL allocator row by a signed delta.
    pub fn opening_special_adjust(&mut self, row: usize, delta: i32) -> bool {
        let Some(OpeningModal::Special { modal }) = self.opening_ui.modal.as_mut() else {
            return false;
        };
        let Some(attribute) = special_attribute(row) else {
            return false;
        };
        let mut changed = false;
        let steps = delta.abs();

        for _ in 0..steps {
            if delta > 0 {
                if modal.draft.total() >= modal.budget {
                    break;
                }

                changed |= modal.draft.increase(attribute);
            } else {
                changed |= modal.draft.decrease(attribute);
            }
        }

        changed
    }

    /// Resets the SPECIAL allocator to five in every attribute.
    pub fn opening_special_reset(&mut self) {
        if let Some(OpeningModal::Special { modal }) = self.opening_ui.modal.as_mut() {
            modal.draft.reset();
        }
    }

    /// Commits the SPECIAL allocation when the budget is complete.
    pub fn confirm_opening_special(&mut self) -> bool {
        let Some(OpeningModal::Special { modal }) = self.opening_ui.modal.as_ref() else {
            return false;
        };

        if modal.draft.total() != modal.budget {
            return false;
        }

        let draft = modal.draft;
        self.opening_ui.modal = None;
        *self.character_sheet.special_mut() = draft;
        self.push_character_profile();

        true
    }

    /// Moves the selected tag-skill row.
    pub fn opening_tags_move(&mut self, delta: i32) {
        if let Some(OpeningModal::Tags { modal }) = self.opening_ui.modal.as_mut() {
            modal.row = ((modal.row as i32 + delta).rem_euclid(13)) as usize;
        }
    }

    /// Toggles the skill at the currently selected tag row.
    pub fn opening_tags_toggle_row(&mut self) -> bool {
        let Some(OpeningModal::Tags { modal }) = self.opening_ui.modal.as_ref() else {
            return false;
        };
        let Some(skill) = Skill::ALL.get(modal.row).copied() else {
            return false;
        };

        self.opening_tags_toggle(skill)
    }

    /// Toggles one skill in the tag-skill screen.
    pub fn opening_tags_toggle(&mut self, skill: Skill) -> bool {
        let Some(OpeningModal::Tags { modal }) = self.opening_ui.modal.as_mut() else {
            return false;
        };

        if let Some(index) = modal.selected.iter().position(|entry| *entry == skill) {
            modal.selected.remove(index);

            return true;
        }

        if modal.selected.len() >= modal.count {
            return false;
        }

        modal.selected.push(skill);

        true
    }

    /// Clears every selected tag skill.
    pub fn opening_tags_reset(&mut self) {
        if let Some(OpeningModal::Tags { modal }) = self.opening_ui.modal.as_mut() {
            modal.selected.clear();
        }
    }

    /// Commits the tag skills when the required count is selected.
    pub fn confirm_opening_tags(&mut self) -> bool {
        let Some(OpeningModal::Tags { modal }) = self.opening_ui.modal.as_ref() else {
            return false;
        };

        if modal.selected.len() != modal.count {
            return false;
        }

        let selected = modal.selected.clone();
        self.opening_ui.modal = None;

        if !self.character_sheet.set_tags(&selected) {
            return false;
        }

        self.push_character_profile();

        true
    }

    /// Moves the selected trait row.
    pub fn opening_traits_move(&mut self, delta: i32) {
        if let Some(OpeningModal::Traits { modal }) = self.opening_ui.modal.as_mut()
            && !modal.eligible.is_empty()
        {
            let count = modal.eligible.len() as i32;
            modal.row = ((modal.row as i32 + delta).rem_euclid(count)) as usize;
        }
    }

    /// Toggles the trait at the currently selected trait row.
    pub fn opening_traits_toggle_row(&mut self) -> bool {
        let Some(OpeningModal::Traits { modal }) = self.opening_ui.modal.as_ref() else {
            return false;
        };
        let Some(form) = modal.eligible.get(modal.row).map(|option| option.form) else {
            return false;
        };

        self.opening_traits_toggle(form)
    }

    /// Toggles one trait on the trait menu.
    pub fn opening_traits_toggle(&mut self, form: FormId) -> bool {
        let Some(OpeningModal::Traits { modal }) = self.opening_ui.modal.as_mut() else {
            return false;
        };

        if !self.character_sheet.toggle_trait(form) {
            return false;
        }

        modal.selected = self.character_sheet.traits().to_vec();
        self.push_character_profile();

        true
    }

    /// Clears selected traits on the trait menu.
    pub fn opening_traits_reset(&mut self) {
        self.character_sheet.reset_traits();
        self.push_character_profile();

        if let Some(OpeningModal::Traits { modal }) = self.opening_ui.modal.as_mut() {
            modal.selected.clear();
        }
    }

    /// Confirms the selected traits and closes the medical-history form.
    pub fn confirm_opening_traits(&mut self) -> bool {
        if self.opening_ui.modal.take().is_none() {
            return false;
        }

        self.push_character_profile();

        true
    }
}
