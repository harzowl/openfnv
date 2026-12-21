//! Compatibility access for commands that name original INI settings.

use repo_tools::config::{FieldMeta, SectionMeta};

use crate::{Antialiasing, Settings, UiValue};

/// Typed value exposed for one original INI setting name.
#[derive(Debug, Clone, PartialEq)]
pub enum LegacySettingValue {
    /// Boolean setting shown as `1` or `0`.
    Bool {
        /// Current toggle state.
        value: bool,
    },

    /// Integer setting shown as a signed decimal.
    Int {
        /// Current signed value.
        value: i64,
    },

    /// Floating-point setting shown to two decimal places.
    Float {
        /// Current float value.
        value: f32,
    },

    /// Enum or text setting shown as text.
    Text {
        /// Current text spelling.
        value: String,
    },
}

impl LegacySettingValue {
    /// Formats the value using the retail console echo rules.
    #[must_use]
    pub fn display_text(&self) -> String {
        match self {
            Self::Bool { value } => format!("{}", i32::from(*value)),
            Self::Int { value } => format!("{value}"),
            Self::Float { value } => format!("{value:.2}"),
            Self::Text { value } => value.to_owned(),
        }
    }
}

/// Settings section and field matched by an original INI setting name.
#[derive(Debug, Clone, Copy)]
pub struct LegacyField {
    /// Section metadata that owns the matching field.
    pub section: &'static SectionMeta,

    /// Field metadata whose `legacy_field` name matched.
    pub field: &'static FieldMeta,
}

/// Outcome of assigning one original INI setting name.
#[derive(Debug, Clone, PartialEq)]
pub enum LegacySettingChange {
    /// The matched setting was updated.
    Updated {
        /// Value stored after assignment.
        value: LegacySettingValue,
    },

    /// No schema field records that original setting name.
    NotFound,

    /// The recorded field cannot be read or written through the legacy view.
    Unsupported,
}

impl LegacyField {
    /// Finds the settings section and field recording one original INI name.
    #[must_use]
    pub fn find(name: &str) -> Option<Self> {
        let key = legacy_key(name);

        if key.is_empty() {
            return None;
        }

        Settings::SECTIONS.iter().find_map(|section| {
            section
                .fields
                .iter()
                .find(|field| {
                    field
                        .binding
                        .legacy_field
                        .is_some_and(|legacy| legacy.eq_ignore_ascii_case(key))
                })
                .map(|field| Self { section, field })
        })
    }
}

impl Settings {
    /// Reads the current value for one original INI setting name.
    #[must_use]
    pub fn legacy_value(&self, name: &str) -> Option<LegacySettingValue> {
        let matched = LegacyField::find(name)?;
        let value = self.in_ui_value(matched.section.key, matched.field.binding.key)?;

        legacy_value_from_ui(matched.field, value)
    }

    /// Assigns text to the schema field recording one original INI setting name.
    pub fn set_legacy_value(&mut self, name: &str, text: &str) -> LegacySettingChange {
        let Some(matched) = LegacyField::find(name) else {
            return LegacySettingChange::NotFound;
        };
        let Some(current) = self.in_ui_value(matched.section.key, matched.field.binding.key) else {
            return LegacySettingChange::Unsupported;
        };
        let Some(next) = legacy_ui_value(matched.field, &current, text) else {
            return LegacySettingChange::Unsupported;
        };
        let Some(value) = legacy_value_from_ui(matched.field, next.clone()) else {
            return LegacySettingChange::Unsupported;
        };

        if self.set_in_ui_value(matched.section.key, matched.field.binding.key, next) {
            LegacySettingChange::Updated { value }
        } else {
            LegacySettingChange::Unsupported
        }
    }
}

/// Returns the setting key before an optional `:section` suffix.
fn legacy_key(name: &str) -> &str {
    name.split_once(':').map_or(name, |(key, _)| key)
}

/// Converts one generated UI value to the legacy command representation.
fn legacy_value_from_ui(field: &FieldMeta, value: UiValue) -> Option<LegacySettingValue> {
    Some(match value {
        UiValue::Bool { value } => LegacySettingValue::Bool { value },
        UiValue::Number { value } => legacy_number(field, value),
        UiValue::Text { value } => legacy_text(field, value)?,
    })
}

/// Classifies one numeric schema value by its recorded legacy prefix.
fn legacy_number(field: &FieldMeta, value: f32) -> LegacySettingValue {
    if legacy_prefix(field) == b'f' {
        LegacySettingValue::Float { value }
    } else {
        LegacySettingValue::Int {
            value: value.trunc() as i64,
        }
    }
}

/// Converts an enum spelling into its original numeric setting value when known.
fn legacy_text(field: &FieldMeta, value: String) -> Option<LegacySettingValue> {
    if field.binding.legacy_field == Some("iMultiSample") {
        let parsed = value.parse::<Antialiasing>().ok()?;

        return Some(LegacySettingValue::Int {
            value: i64::from(parsed.samples()),
        });
    }

    Some(LegacySettingValue::Text { value })
}

/// Builds the next schema value from console assignment text.
fn legacy_ui_value(field: &FieldMeta, current: &UiValue, text: &str) -> Option<UiValue> {
    match current {
        UiValue::Bool { .. } => {
            let trimmed = text.trim();
            let value = trimmed == "1"
                || trimmed.eq_ignore_ascii_case("true")
                || trimmed.parse::<i32>().is_ok_and(|parsed| parsed != 0);

            Some(UiValue::Bool { value })
        }
        UiValue::Number { .. } => Some(UiValue::Number {
            value: text.trim().parse().unwrap_or(0.0),
        }),
        UiValue::Text { .. } => legacy_enum_text(field, text),
    }
}

/// Converts enum assignment text, accepting the schema spelling or retail numeric code.
fn legacy_enum_text(field: &FieldMeta, text: &str) -> Option<UiValue> {
    let text = text.trim();

    if let Ok(value) = text.parse::<Antialiasing>()
        && field.binding.legacy_field == Some("iMultiSample")
    {
        return Some(UiValue::Text {
            value: value.to_string(),
        });
    }

    if field.binding.legacy_field == Some("iMultiSample") {
        let value = match text.parse::<u32>().ok()? {
            0 => Antialiasing::Off,
            2 => Antialiasing::MsaaTwo,
            4 => Antialiasing::MsaaFour,
            8 => Antialiasing::MsaaEight,
            _ => return None,
        };

        return Some(UiValue::Text {
            value: value.to_string(),
        });
    }

    Some(UiValue::Text {
        value: text.to_string(),
    })
}

/// Returns the first character of the recorded legacy name, defaulting to untyped.
fn legacy_prefix(field: &FieldMeta) -> u8 {
    field
        .binding
        .legacy_field
        .and_then(|legacy| legacy.as_bytes().first().copied())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn looks_up_schema_fields_by_original_name_and_optional_section() {
        let matched = LegacyField::find("fquestscriptdelaytime:MAIN").expect("delay field");

        assert_eq!(matched.section.key, "gameplay");
        assert_eq!(matched.field.binding.key, "quest_script_delay");
        assert!(LegacyField::find("missingSetting").is_none());
        assert!(LegacyField::find(":MAIN").is_none());
    }

    #[test]
    fn reads_and_updates_scalar_legacy_values() {
        let mut settings = Settings::default();

        assert_eq!(
            settings.legacy_value("bPrecipitation:Weather"),
            Some(LegacySettingValue::Bool { value: true })
        );
        assert_eq!(
            settings.set_legacy_value("bPrecipitation:Weather", "0"),
            LegacySettingChange::Updated {
                value: LegacySettingValue::Bool { value: false }
            }
        );
        assert!(!settings.graphics.effects.precipitation);
        assert_eq!(
            settings.set_legacy_value("fQuestScriptDelayTime:MAIN", "7.5"),
            LegacySettingChange::Updated {
                value: LegacySettingValue::Float { value: 7.5 }
            }
        );
        assert!((settings.gameplay.quest_script_delay - 7.5).abs() < f32::EPSILON);
        assert_eq!(
            settings.set_legacy_value("iPresentInterval:Display", "0"),
            LegacySettingChange::Updated {
                value: LegacySettingValue::Bool { value: false }
            }
        );
        assert!(!settings.display.vsync);
        assert_eq!(
            settings.set_legacy_value("missingSetting", "1"),
            LegacySettingChange::NotFound
        );
    }

    #[test]
    fn reads_and_updates_enum_and_unsigned_legacy_values() {
        let mut settings = Settings::default();

        assert_eq!(
            settings.set_legacy_value("iMultiSample:Display", "4"),
            LegacySettingChange::Updated {
                value: LegacySettingValue::Int { value: 4 }
            }
        );
        assert_eq!(settings.graphics.antialiasing, Antialiasing::MsaaFour);
        assert_eq!(
            settings.legacy_value("iMultiSample:Display"),
            Some(LegacySettingValue::Int { value: 4 })
        );
        assert_eq!(
            settings.set_legacy_value("uGridsToLoad:General", "7"),
            LegacySettingChange::Updated {
                value: LegacySettingValue::Int { value: 7 }
            }
        );
        assert_eq!(settings.graphics.effects.grids_to_load, 7);
        assert_eq!(
            LegacySettingValue::Float { value: 1.5 }.display_text(),
            "1.50"
        );
        assert_eq!(
            LegacySettingValue::Text {
                value: "x".to_string()
            }
            .display_text(),
            "x"
        );
    }
}
