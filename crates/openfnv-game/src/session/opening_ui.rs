//! Character-creation and opening message modals driven by script actions.

use std::collections::{BTreeSet, VecDeque};

use openfnv_core::FormId;
use openfnv_data::ActorValue;
use openfnv_obscript::ScriptAction;
use openfnv_world::World;

use super::opening_text::resolve_message_text;
use crate::character::{Appearance, Sex, Skill, Special};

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

    /// Whether the script polls `GetButtonPressed` for this message box.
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

/// Form and display label pairs offered by one appearance selector.
pub type AppearanceOptions = Vec<(FormId, String)>;

/// Appearance preset editor state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppearanceModal {
    /// Draft appearance changed live by the preview.
    pub draft: Appearance,

    /// Draft player sex.
    pub sex: Sex,

    /// Draft player race form.
    pub race: FormId,

    /// Loaded playable races as `(form, display name)`.
    pub races: Vec<(FormId, String)>,

    /// Hair styles allowed for the draft race.
    pub hair_styles: AppearanceOptions,

    /// Eye colours allowed for the draft race.
    pub eye_colors: AppearanceOptions,

    /// Selected field row.
    pub selected: usize,
}

impl AppearanceModal {
    /// Returns the number of editable appearance rows in the preset editor.
    #[must_use]
    pub const fn field_count() -> usize {
        9
    }
}

/// SPECIAL allocator state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SpecialModal {
    /// Draft allocation changed live by the allocator.
    pub draft: Special,

    /// Required total point budget.
    pub budget: u32,

    /// Selected attribute row.
    pub selected: usize,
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
    /// Eligible trait forms and display names.
    pub eligible: Vec<(FormId, String)>,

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

    /// Non-modal tutorial notifications waiting for the host to display.
    pub(crate) notifications: VecDeque<MessageModal>,

    /// Whether a script requested an autosave.
    pub(crate) autosave_requested: bool,

    /// Message forms already shown by the opening tutorial flow.
    pub(crate) seen_messages: BTreeSet<FormId>,
}

/// Converts an appearance preset index to a display label.
#[must_use]
pub fn face_preset_label(index: u16) -> String {
    format!("Face Preset {}", index + 1)
}

/// Returns a display label for the selected race form.
#[must_use]
pub fn race_label(races: &[(FormId, String)], race: FormId) -> String {
    races
        .iter()
        .find(|(form, _)| *form == race)
        .map(|(_, name)| name.clone())
        .unwrap_or_else(|| "Caucasian".to_string())
}

/// Returns a display label for one hair style selection.
#[must_use]
pub fn hair_style_label(options: &[(FormId, String)], selected: Option<FormId>) -> String {
    option_label(options, selected, "Short")
}

/// Returns a display label for one eye colour selection.
#[must_use]
pub fn eye_color_label(options: &[(FormId, String)], selected: Option<FormId>) -> String {
    option_label(options, selected, "Default")
}

/// Returns the display label of one selected appearance option.
fn option_label(options: &[(FormId, String)], selected: Option<FormId>, fallback: &str) -> String {
    options
        .iter()
        .find(|(form, _)| Some(*form) == selected)
        .or_else(|| options.first())
        .map(|(_, name)| name.clone())
        .unwrap_or_else(|| fallback.to_string())
}

/// Returns the skin tone label for one preset index.
#[must_use]
pub fn skin_tone_label(index: u8) -> &'static str {
    match index {
        0 => "Fair",
        1 => "Light",
        2 => "Medium",
        3 => "Tan",
        4 => "Olive",
        _ => "Deep",
    }
}

impl OpeningUi {
    /// Consumes one script action into opening modal state.
    pub(crate) fn handle_action(&mut self, world: &World, action: &ScriptAction) {
        match action {
            ScriptAction::ShowMessage { message, .. } => {
                let Some(data) = world.message_by_form(*message) else {
                    return;
                };

                self.seen_messages.insert(*message);

                let buttons = data
                    .buttons
                    .iter()
                    .map(|text| resolve_message_text(world, text))
                    .collect::<Vec<_>>();
                let is_message_box = data.flags & 1 != 0;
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
                    waits_for_script: is_message_box,
                };

                if !is_message_box {
                    self.notifications.push_back(modal);

                    return;
                }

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
                    .map(|(form, race)| {
                        (
                            form,
                            race.name
                                .clone()
                                .or_else(|| race.editor_id.clone())
                                .unwrap_or_else(|| "Human".to_string()),
                        )
                    })
                    .collect();
                let race = crate::character::CharacterSheet::default_race();
                let (hair_styles, eye_colors) = appearance_options(world, race);
                self.modal = Some(OpeningModal::Appearance {
                    modal: AppearanceModal {
                        draft: Appearance::default(),
                        sex: Sex::Male,
                        race,
                        races,
                        hair_styles,
                        eye_colors,
                        selected: 0,
                    },
                });
            }
            ScriptAction::ShowLoveTesterMenu { budget } => {
                self.modal = Some(OpeningModal::Special {
                    modal: SpecialModal {
                        draft: Special::default(),
                        budget: u32::try_from(*budget).unwrap_or(40),
                        selected: 0,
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
                    .map(|(form, perk)| {
                        (
                            form,
                            perk.name
                                .clone()
                                .or_else(|| perk.editor_id.clone())
                                .unwrap_or_else(|| "Trait".to_string()),
                        )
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

    /// Returns sorted message forms shown by tutorial message boxes.
    pub(crate) fn tutorial_flags(&self) -> Vec<FormId> {
        self.seen_messages.iter().copied().collect()
    }

    /// Drains non-modal notifications queued since the last call.
    pub(crate) fn take_notifications(&mut self) -> Vec<MessageModal> {
        self.notifications.drain(..).collect()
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

/// Resolves the selectable hair styles and eye colours for one race.
#[must_use]
pub(crate) fn appearance_options(
    world: &World,
    race: FormId,
) -> (AppearanceOptions, AppearanceOptions) {
    let Some(race) = world.race_by_form(race) else {
        return (Vec::new(), Vec::new());
    };
    let hair_styles = race
        .hair_styles
        .iter()
        .map(|form| {
            let name = world
                .hair_by_form(*form)
                .and_then(|hair| hair.name.clone().or_else(|| hair.editor_id.clone()))
                .unwrap_or_else(|| "Hair".to_string());

            (*form, name)
        })
        .collect();
    let eye_colors = race
        .eye_colors
        .iter()
        .map(|form| {
            let name = world
                .eyes_by_form(*form)
                .and_then(|eyes| eyes.name.clone().or_else(|| eyes.editor_id.clone()))
                .unwrap_or_else(|| "Eyes".to_string());

            (*form, name)
        })
        .collect();

    (hair_styles, eye_colors)
}

/// Returns the SPECIAL attribute corresponding to one allocator row.
#[must_use]
pub const fn special_attribute(row: usize) -> Option<ActorValue> {
    Some(match row {
        0 => ActorValue::Strength,
        1 => ActorValue::Perception,
        2 => ActorValue::Endurance,
        3 => ActorValue::Charisma,
        4 => ActorValue::Intelligence,
        5 => ActorValue::Agility,
        6 => ActorValue::Luck,
        _ => return None,
    })
}

/// Returns a SPECIAL attribute's label.
#[must_use]
pub const fn special_label(attribute: ActorValue) -> &'static str {
    match attribute {
        ActorValue::Strength => "Strength",
        ActorValue::Perception => "Perception",
        ActorValue::Endurance => "Endurance",
        ActorValue::Charisma => "Charisma",
        ActorValue::Intelligence => "Intelligence",
        ActorValue::Agility => "Agility",
        ActorValue::Luck => "Luck",
        _ => "",
    }
}

/// Returns the sex label for the creation screen.
#[must_use]
pub const fn sex_label(sex: Sex) -> &'static str {
    sex.label()
}
