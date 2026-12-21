//! Generated in-game settings page and control models.

use repo_tools::config::{FieldMeta, SectionMeta, UiControl, UiFormat, UiOverride, title_case};

/// In-game pages built from config sections linked with `in_ui`.
#[derive(Debug, Clone, Default)]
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

                settings.push_field(section, field, page_title);
            }
        }

        settings
    }

    /// Builds the hidden debug panel's linked controls from the debug section.
    #[must_use]
    pub fn debug_pages(sections: &'static [SectionMeta]) -> Self {
        let mut settings = Self::default();

        for section in sections {
            if section.key != "debug" {
                continue;
            }

            let page_title = title_case(section.key);

            for field in section.fields {
                settings.push_field(section, field, &page_title);
            }
        }

        settings
    }

    /// Adds one schema field to its in-game page.
    fn push_field(&mut self, section: &SectionMeta, field: &FieldMeta, page_title: &str) {
        let Some(ui) = field.in_app.control.or(section.ui) else {
            tracing::warn!(
                section = section.key,
                field = field.binding.key,
                "linked in-game setting has no ui control"
            );

            return;
        };

        let Some(kind) = control_kind(field, ui) else {
            return;
        };
        let page = self.page(page_title);

        page.controls.push(InGameControl {
            setting: InGameSetting {
                section: section.key,
                field: field.binding.key,
            },
            presentation: InGameControlPresentation {
                label: title_case(field.binding.key),
                conflicts: field.behavior.conflicts,
            },
            kind,
        });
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

        let index = self.pages.len();
        self.pages.push(InGamePage {
            title: title.to_string(),
            controls: Vec::new(),
        });

        &mut self.pages[index]
    }
}

/// One category page in the in-game settings panel.
#[derive(Debug, Clone, PartialEq)]
pub struct InGamePage {
    /// Display title, from a section's `in_ui` page name.
    pub title: String,

    /// Controls in field declaration order.
    pub controls: Vec<InGameControl>,
}

/// Label and sibling conflict keys shown for one in-game control.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InGameControlPresentation {
    /// Human-readable field label.
    label: String,

    /// Sibling field keys that disable this control while enabled.
    conflicts: &'static [&'static str],
}

impl InGameControlPresentation {
    /// Returns the human-readable field label.
    #[must_use]
    pub fn label(&self) -> &str {
        &self.label
    }

    /// Returns the sibling field keys that disable this control while enabled.
    #[must_use]
    pub const fn conflicts(&self) -> &'static [&'static str] {
        self.conflicts
    }

    /// Returns whether one enabled sibling field key disables this control.
    #[must_use]
    pub fn is_disabled_by(&self, field: &str) -> bool {
        self.conflicts.contains(&field)
    }
}

/// One linked setting control.
#[derive(Debug, Clone, PartialEq)]
pub struct InGameControl {
    /// Runtime binding updated by this control.
    pub setting: InGameSetting,

    /// Human-readable label and sibling conflict keys.
    pub presentation: InGameControlPresentation,

    /// UI element type and choices.
    pub kind: InGameControlKind,
}

/// How a numeric slider value is formatted.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SliderFormat {
    /// Slider value display format.
    format: UiFormat,
}

impl SliderFormat {
    /// Wraps a slider value display format.
    #[must_use]
    pub const fn new(format: UiFormat) -> Self {
        Self { format }
    }

    /// Returns the slider value display format.
    #[must_use]
    pub const fn format(self) -> UiFormat {
        self.format
    }
}

/// The UI element used to edit a linked setting.
#[derive(Debug, Clone, PartialEq)]
pub enum InGameControlKind {
    /// A boolean on/off button.
    Toggle,

    /// A bounded numeric slider.
    Slider {
        /// Bounds and increment for the slider.
        range: SliderRange,

        /// How the current value is formatted.
        format: SliderFormat,
    },

    /// Mutually exclusive options taken from the field's value enum.
    Options {
        /// Buttons in declaration order.
        options: Vec<InGameOption>,
    },
}

/// Bounds and increment for one numeric slider.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SliderRange {
    /// Smallest value.
    pub min: f32,

    /// Largest value.
    pub max: f32,

    /// Increment between allowed slider values.
    pub step: f32,
}

impl SliderRange {
    /// Builds a slider range from its bounds and increment.
    #[must_use]
    pub const fn new(min: f32, max: f32, step: f32) -> Self {
        Self { min, max, step }
    }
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

/// Returns the page for a field after applying its override.
#[must_use]
pub fn field_page(section: &SectionMeta, field: &FieldMeta) -> Option<&'static str> {
    match field.in_app.placement {
        Some(UiOverride::Hide) => None,
        Some(UiOverride::Page { page }) => Some(page),
        None => section.in_ui,
    }
}

/// Builds the UI control descriptor for a linked field.
fn control_kind(field: &FieldMeta, ui: UiControl) -> Option<InGameControlKind> {
    match ui {
        UiControl::Toggle => Some(InGameControlKind::Toggle),
        UiControl::Options => {
            let options = field
                .documentation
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
            let Some(range) = field.in_app.range else {
                tracing::warn!(
                    field = field.binding.key,
                    "slider in-game setting has no range"
                );

                return None;
            };

            Some(InGameControlKind::Slider {
                range: SliderRange::new(range.min, range.max, range.step),
                format: SliderFormat::new(field.in_app.format.unwrap_or(UiFormat::Number)),
            })
        }
    }
}
