//! In-game settings metadata derived from linked config sections.

use bevy::prelude::*;
use openfnv_config::{FieldMeta, InGameOverride, SectionMeta, UiControl, UiFormat, title_case};
use openfnv_render::RenderSettings;
use openfnv_settings::InGameValue;

/// In-game pages built from config sections linked with `in_game`.
#[derive(Resource, Debug, Clone, Default)]
pub struct InGameSettings {
    /// Pages in first-seen declaration order.
    pages: Vec<InGamePage>,
}

impl InGameSettings {
    /// Builds pages and controls from the resolved settings schema.
    #[must_use]
    pub fn from_sections(sections: &'static [SectionMeta]) -> Self {
        let mut settings = Self::default();

        for section in sections {
            for field in section.fields {
                let Some(page_title) = field_page(section, field) else {
                    continue;
                };

                let Some(ui) = field.ui.or(section.ui) else {
                    tracing::warn!(
                        section = section.key,
                        field = field.key,
                        "linked in-game setting has no ui control"
                    );
                    continue;
                };

                let Some(kind) = control_kind(field, ui) else {
                    continue;
                };
                let page = settings.page(page_title);

                page.controls.push(InGameControl {
                    setting: InGameSetting {
                        section: section.key,
                        field: field.key,
                    },
                    label: title_case(field.key),
                    conflicts: field.conflicts,
                    kind,
                });
            }
        }

        settings
    }

    /// Returns the linked in-game pages.
    #[must_use]
    pub fn pages(&self) -> &[InGamePage] {
        &self.pages
    }

    /// Returns the page with this title, creating it if needed.
    fn page(&mut self, title: &str) -> &mut InGamePage {
        if let Some(index) = self.pages.iter().position(|page| page.title == title) {
            return &mut self.pages[index];
        }

        self.pages.push(InGamePage {
            title: title.to_string(),
            controls: Vec::new(),
        });

        self.pages.last_mut().expect("page was just pushed")
    }
}

/// One category page in the in-game settings panel.
#[derive(Debug, Clone, PartialEq)]
pub struct InGamePage {
    /// Display title, from a section's `in_game` page name.
    pub title: String,

    /// Controls in field declaration order.
    pub controls: Vec<InGameControl>,
}

/// One linked setting control.
#[derive(Debug, Clone, PartialEq)]
pub struct InGameControl {
    /// Runtime binding updated by this control.
    pub setting: InGameSetting,

    /// Human-readable field label.
    pub label: String,

    /// Sibling field keys that disable this control while enabled.
    pub conflicts: &'static [&'static str],

    /// UI element type and choices.
    pub kind: InGameControlKind,
}

/// The UI element used to edit a linked setting.
#[derive(Debug, Clone, PartialEq)]
pub enum InGameControlKind {
    /// A boolean on/off button.
    Toggle,

    /// A bounded numeric slider.
    Slider {
        /// Smallest value.
        min: f32,

        /// Largest value.
        max: f32,

        /// Step between values.
        step: f32,

        /// How the current value is formatted.
        format: UiFormat,
    },

    /// Mutually exclusive options taken from the field's value enum.
    Options {
        /// Buttons in declaration order.
        options: Vec<InGameOption>,
    },
}

/// One button option for an `Options` control.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InGameOption {
    /// Text shown on the button.
    pub label: String,

    /// Config value written when the button is chosen.
    pub value: String,
}

/// Schema path of a runtime setting bound to an in-game control.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InGameSetting {
    /// Section key in the generated settings schema.
    pub section: &'static str,

    /// Field key within the section.
    pub field: &'static str,
}

impl InGameSetting {
    /// Returns whether a conflicting sibling setting is currently enabled.
    pub(crate) fn is_disabled(self, settings: &RenderSettings, conflicts: &[&str]) -> bool {
        conflicts.iter().any(|field| {
            matches!(
                settings.in_game_value(self.section, field),
                Some(InGameValue::Bool { value: true })
            )
        })
    }

    /// Returns whether an option button or toggle is active in the live settings.
    pub(crate) fn is_selected(self, settings: &RenderSettings, value: Option<&str>) -> bool {
        match (value, settings.in_game_value(self.section, self.field)) {
            (None, Some(InGameValue::Bool { value: on })) => on,
            (Some(expected), Some(InGameValue::Text { value: current })) => current == expected,
            _ => false,
        }
    }

    /// Applies a choice or toggle click to the live settings resource.
    pub(crate) fn apply(self, settings: &mut RenderSettings, value: Option<&str>) {
        let next = match value {
            Some(value) => InGameValue::Text {
                value: value.to_string(),
            },
            None => match settings.in_game_value(self.section, self.field) {
                Some(InGameValue::Bool { value: current }) => InGameValue::Bool { value: !current },
                _ => return,
            },
        };

        settings.set_in_game_value(self.section, self.field, next);
    }
}

/// Returns the page for a field after applying its override.
fn field_page(section: &SectionMeta, field: &FieldMeta) -> Option<&'static str> {
    match field.in_game {
        Some(InGameOverride::Hide) => None,
        Some(InGameOverride::Page { page }) => Some(page),
        None => section.in_game,
    }
}

/// Builds the UI control descriptor for a linked field.
fn control_kind(field: &FieldMeta, ui: UiControl) -> Option<InGameControlKind> {
    match ui {
        UiControl::Toggle => Some(InGameControlKind::Toggle),
        UiControl::Options => {
            let options = field
                .values
                .iter()
                .map(|value| InGameOption {
                    label: value.display_label(),
                    value: value.name.to_string(),
                })
                .collect();

            Some(InGameControlKind::Options { options })
        }
        UiControl::Slider => {
            let Some(range) = field.range else {
                tracing::warn!(field = field.key, "slider in-game setting has no range");
                return None;
            };

            Some(InGameControlKind::Slider {
                min: range.min,
                max: range.max,
                step: range.step,
                format: field.format.unwrap_or(UiFormat::Number),
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn linked_sections_build_the_display_and_graphics_pages() {
        let settings = InGameSettings::from_sections(openfnv_settings::Settings::SECTIONS);
        let page = settings
            .pages()
            .iter()
            .find(|page| page.title == "Graphics")
            .expect("graphics page");
        assert_eq!(page.controls.len(), 4);
        assert_eq!(page.controls[0].label, "Antialiasing");
        assert_eq!(
            page.controls[0].kind,
            InGameControlKind::Options {
                options: vec![
                    InGameOption {
                        label: "Off".to_string(),
                        value: "off".to_string(),
                    },
                    InGameOption {
                        label: "2x".to_string(),
                        value: "msaa2".to_string(),
                    },
                    InGameOption {
                        label: "4x".to_string(),
                        value: "msaa4".to_string(),
                    },
                    InGameOption {
                        label: "8x".to_string(),
                        value: "msaa8".to_string(),
                    },
                ],
            }
        );
        assert_eq!(page.controls[1].label, "Bloom");
        assert_eq!(page.controls[1].conflicts, ["auto_exposure"]);
        assert_eq!(page.controls[1].kind, InGameControlKind::Toggle);
        assert_eq!(page.controls[2].label, "Auto Exposure");
        assert_eq!(page.controls[2].conflicts, ["bloom"]);
        assert_eq!(page.controls[2].kind, InGameControlKind::Toggle);
        assert_eq!(page.controls[3].label, "Precipitation");
        assert_eq!(page.controls[3].kind, InGameControlKind::Toggle);

        let display = settings
            .pages()
            .iter()
            .find(|page| page.title == "Display")
            .expect("display page");
        assert_eq!(display.controls.len(), 1);
        assert_eq!(display.controls[0].label, "Vsync");
        assert_eq!(display.controls[0].kind, InGameControlKind::Toggle);
    }

    #[test]
    fn field_overrides_change_hidden_and_moved_pages() {
        let section = SectionMeta {
            key: "graphics",
            docs: "",
            fields: &[],
            in_game: Some("Graphics"),
            ui: Some(UiControl::Toggle),
            range: None,
        };
        let field = |override_value| FieldMeta {
            key: "value",
            long: None,
            short: None,
            env: None,
            ini_field: None,
            conflicts: &[],
            docs: "",
            required: false,
            default: None,
            values: &[],
            config: true,
            implicit: false,
            ui: None,
            range: None,
            format: None,
            in_game: override_value,
        };

        assert_eq!(field_page(&section, &field(None)), Some("Graphics"));
        assert_eq!(
            field_page(&section, &field(Some(InGameOverride::Hide))),
            None
        );
        assert_eq!(
            field_page(
                &section,
                &field(Some(InGameOverride::Page { page: "Display" }))
            ),
            Some("Display")
        );
    }

    #[test]
    fn in_game_control_applies_and_reports_the_live_value() {
        let mut settings = RenderSettings::new(openfnv_settings::Settings::default());
        let antialiasing = InGameSetting {
            section: "graphics",
            field: "antialiasing",
        };
        let vsync = InGameSetting {
            section: "display",
            field: "vsync",
        };

        antialiasing.apply(&mut settings, Some("msaa8"));
        assert_eq!(
            settings.settings().graphics.antialiasing,
            openfnv_settings::Antialiasing::Msaa8
        );
        assert!(antialiasing.is_selected(&settings, Some("msaa8")));
        assert!(!antialiasing.is_selected(&settings, Some("msaa4")));

        vsync.apply(&mut settings, None);
        assert!(!settings.settings().display.vsync);
        assert!(!vsync.is_selected(&settings, None));
        vsync.apply(&mut settings, None);
        assert!(settings.settings().display.vsync);
        assert!(vsync.is_selected(&settings, None));

        let bloom = InGameSetting {
            section: "graphics",
            field: "bloom",
        };
        let auto_exposure = InGameSetting {
            section: "graphics",
            field: "auto_exposure",
        };
        bloom.apply(&mut settings, None);
        assert!(settings.settings().graphics.bloom);
        assert!(!settings.settings().graphics.auto_exposure);
        auto_exposure.apply(&mut settings, None);
        assert!(settings.settings().graphics.auto_exposure);
        assert!(!settings.settings().graphics.bloom);
    }
}
