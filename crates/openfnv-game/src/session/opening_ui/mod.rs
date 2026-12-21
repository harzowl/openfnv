//! Character-creation and opening message modals driven by script actions.

use std::collections::VecDeque;
use std::ops::{Deref, DerefMut};

use openfnv_core::FormId;
use openfnv_obscript::ScriptAction;
use openfnv_world::World;

use super::opening_text::resolve_message_text;
use crate::character::{Appearance, Sex, Skill, Special};

mod labels;

pub use labels::{
    eye_color_label, face_preset_label, hair_style_label, race_label, sex_label, skin_tone_label,
    special_attribute, special_label,
};

/// One message box waiting to be displayed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MessageModal {
    /// Message form shown, when loaded.
    pub form: Option<FormId>,

    /// Box title.
    pub title: String,

    /// Box body text.
    pub body: String,

    /// Button captions.
    pub buttons: Vec<String>,

    /// Whether the script polls `GetButtonPressed` for this message.
    pub waits_for_script: bool,
}

/// Editable text buffer and validation state for player naming.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NameModal {
    /// Current editable text buffer.
    pub buffer: String,

    /// Validation error shown below the field.
    pub error: Option<String>,
}

/// Player-facing label of one selectable form option.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FormLabel {
    /// Player-facing label resolved from the form's display name or editor ID.
    pub label: String,
}

/// One selectable creation-menu option pairing a form with its display label.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FormOption {
    /// Form selected when the player chooses this row.
    pub form: FormId,

    /// Player-facing label.
    pub caption: FormLabel,
}

impl Deref for FormOption {
    type Target = FormLabel;

    fn deref(&self) -> &Self::Target {
        &self.caption
    }
}

impl DerefMut for FormOption {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.caption
    }
}

/// Selectable creation-menu options offered by one appearance selector.
pub type AppearanceOptions = Vec<FormOption>;

/// Selectable hair, eye and field-row state for the appearance editor.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AppearancePicker {
    /// Hair styles allowed for the draft race.
    pub hair_styles: AppearanceOptions,

    /// Eye colours allowed for the draft race.
    pub eye_colors: AppearanceOptions,

    /// Selected field row.
    pub selected: usize,
}

/// Appearance preset editor state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppearanceModal {
    /// Draft appearance changed live by the preview.
    pub draft: Appearance,

    /// Draft player sex.
    pub sex: Sex,

    /// Draft player race form.
    pub race: FormId,

    /// Loaded playable races paired with their display labels.
    pub races: Vec<FormOption>,

    /// Selectable hair, eye and field-row state.
    pub picker: AppearancePicker,
}

impl Deref for AppearanceModal {
    type Target = AppearancePicker;

    fn deref(&self) -> &Self::Target {
        &self.picker
    }
}

impl DerefMut for AppearanceModal {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.picker
    }
}

impl AppearanceModal {
    /// Returns the number of editable appearance rows in the preset editor.
    #[must_use]
    pub const fn field_count() -> usize {
        9
    }
}

/// Budget and selected row state for the SPECIAL allocator.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SpecialAllocatorState {
    /// Required total point budget.
    pub budget: u32,

    /// Selected attribute row.
    pub selected: usize,
}

/// SPECIAL allocator state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SpecialModal {
    /// Draft allocation changed live by the allocator.
    pub draft: Special,

    /// Budget and selected row state.
    pub allocator: SpecialAllocatorState,
}

impl Deref for SpecialModal {
    type Target = SpecialAllocatorState;

    fn deref(&self) -> &Self::Target {
        &self.allocator
    }
}

impl DerefMut for SpecialModal {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.allocator
    }
}

/// Tag-skill selection state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TagsModal {
    /// Selected skills in choice order.
    pub selected: Vec<Skill>,

    /// Required number of tag skills.
    pub count: usize,

    /// Selected list row.
    pub row: usize,
}

/// Trait selection state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TraitsModal {
    /// Eligible trait forms paired with their display labels.
    pub eligible: Vec<FormOption>,

    /// Selected trait forms.
    pub selected: Vec<FormId>,

    /// Selected list row.
    pub row: usize,
}

/// One opening modal screen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OpeningModal {
    /// Message-box dialog.
    Message {
        /// Active message-box payload.
        modal: MessageModal,
    },

    /// Player name text entry.
    Name {
        /// Active name-entry payload.
        modal: NameModal,
    },

    /// Reflectron appearance preset screen.
    Appearance {
        /// Active appearance preset payload.
        modal: AppearanceModal,
    },

    /// Vit-o-matic SPECIAL allocator.
    Special {
        /// Active SPECIAL allocator payload.
        modal: SpecialModal,
    },

    /// Tag-skill screen.
    Tags {
        /// Active tag-skill payload.
        modal: TagsModal,
    },

    /// Medical-history trait menu.
    Traits {
        /// Active trait menu payload.
        modal: TraitsModal,
    },
}

/// Opening UI state owned by the session and rendered by the host.
#[derive(Debug, Default)]
pub(crate) struct OpeningUi {
    /// Currently displayed modal, if any.
    pub(crate) modal: Option<OpeningModal>,

    /// Message boxes queued behind the current modal.
    pub(crate) queued_messages: VecDeque<MessageModal>,

    /// Whether a script requested an autosave.
    pub(crate) autosave_requested: bool,
}

impl OpeningUi {
    /// Consumes one script action into opening modal state.
    pub(crate) fn handle_action(&mut self, world: &World, action: &ScriptAction) {
        match action {
            ScriptAction::ShowMessage { message, .. } => {
                let Some(data) = world.message_by_form(*message) else {
                    return;
                };
                let buttons = data
                    .buttons
                    .iter()
                    .map(|text| resolve_message_text(world, text))
                    .collect::<Vec<_>>();
                let waits_for_script = buttons.len() > 1;
                let modal = MessageModal {
                    form: Some(*message),
                    title: data
                        .title
                        .as_deref()
                        .map(|text| resolve_message_text(world, text))
                        .unwrap_or_default(),
                    body: data
                        .body
                        .as_deref()
                        .map(|text| resolve_message_text(world, text))
                        .unwrap_or_default(),
                    buttons,
                    waits_for_script,
                };

                if self.modal.is_none() {
                    self.modal = Some(OpeningModal::Message { modal });
                } else {
                    self.queued_messages.push_back(modal);
                }
            }
            ScriptAction::RequestPlayerName => {
                self.modal = Some(OpeningModal::Name {
                    modal: NameModal {
                        buffer: String::new(),
                        error: None,
                    },
                });
            }
            ScriptAction::ShowRaceMenu => {
                let races = world
                    .playable_races()
                    .into_iter()
                    .map(|entry| FormOption {
                        form: entry.form,
                        caption: FormLabel {
                            label: entry
                                .race
                                .name
                                .clone()
                                .or_else(|| entry.race.editor_id.clone())
                                .unwrap_or_else(|| "Human".to_string()),
                        },
                    })
                    .collect();
                let race = crate::character::CharacterSheet::default_race();
                let choices = AppearanceChoices::from_world(world, race);
                self.modal = Some(OpeningModal::Appearance {
                    modal: AppearanceModal {
                        draft: Appearance::default(),
                        sex: Sex::Male,
                        race,
                        races,
                        picker: AppearancePicker {
                            hair_styles: choices.hair_styles,
                            eye_colors: choices.eye_colors,
                            selected: 0,
                        },
                    },
                });
            }
            ScriptAction::ShowLoveTesterMenu { budget } => {
                self.modal = Some(OpeningModal::Special {
                    modal: SpecialModal {
                        draft: Special::default(),
                        allocator: SpecialAllocatorState {
                            budget: u32::try_from(*budget).unwrap_or(40),
                            selected: 0,
                        },
                    },
                });
            }
            ScriptAction::SetTagSkills { count, show_menu } => {
                if *show_menu {
                    self.modal = Some(OpeningModal::Tags {
                        modal: TagsModal {
                            selected: Vec::new(),
                            count: usize::try_from(*count).unwrap_or(3).max(1),
                            row: 0,
                        },
                    });
                }
            }
            ScriptAction::ShowTraitMenu => {
                let eligible = world
                    .trait_perks()
                    .into_iter()
                    .map(|entry| FormOption {
                        form: entry.form,
                        caption: FormLabel {
                            label: entry
                                .perk
                                .name
                                .clone()
                                .or_else(|| entry.perk.editor_id.clone())
                                .unwrap_or_else(|| "Trait".to_string()),
                        },
                    })
                    .collect();
                self.modal = Some(OpeningModal::Traits {
                    modal: TraitsModal {
                        eligible,
                        selected: Vec::new(),
                        row: 0,
                    },
                });
            }
            ScriptAction::Autosave => {
                self.autosave_requested = true;
            }
            _ => {}
        }
    }

    /// Shows the next queued message when no modal is open.
    pub(crate) fn show_next_message(&mut self) {
        if self.modal.is_none()
            && let Some(message) = self.queued_messages.pop_front()
        {
            self.modal = Some(OpeningModal::Message { modal: message });
        }
    }
}

/// Hair and eye option lists resolved for one race.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct AppearanceChoices {
    /// Hair styles allowed for the race, in race record order.
    pub(crate) hair_styles: AppearanceOptions,

    /// Eye colours allowed for the race, in race record order.
    pub(crate) eye_colors: AppearanceOptions,
}

impl AppearanceChoices {
    /// Resolves the selectable hair styles and eye colours for one race.
    #[must_use]
    pub(crate) fn from_world(world: &World, race: FormId) -> Self {
        let Some(race) = world.race_by_form(race) else {
            return Self {
                hair_styles: Vec::new(),
                eye_colors: Vec::new(),
            };
        };
        let hair_styles = race
            .hair_styles
            .iter()
            .map(|form| {
                let label = world
                    .hair_by_form(*form)
                    .and_then(|hair| hair.name.clone().or_else(|| hair.editor_id.clone()))
                    .unwrap_or_else(|| "Hair".to_string());

                FormOption {
                    form: *form,
                    caption: FormLabel { label },
                }
            })
            .collect();
        let eye_colors = race
            .eye_colors
            .iter()
            .map(|form| {
                let label = world
                    .eyes_by_form(*form)
                    .and_then(|eyes| eyes.name.clone().or_else(|| eyes.editor_id.clone()))
                    .unwrap_or_else(|| "Eyes".to_string());

                FormOption {
                    form: *form,
                    caption: FormLabel { label },
                }
            })
            .collect();

        Self {
            hair_styles,
            eye_colors,
        }
    }
}
