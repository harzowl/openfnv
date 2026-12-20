//! In-game settings host adapter and live settings operations.

use std::ops::{Deref, DerefMut};

use bevy::prelude::*;
use openfnv_render::RenderSettings;
use openfnv_settings::UiValue;

pub use openfnv_ui::settings::{
    InGameControl, InGameControlKind, InGameOption, InGamePage, InGameSetting, SliderRange,
};

/// Bevy resource wrapping the generated in-game settings model from `openfnv-ui`.
#[derive(Resource, Debug, Clone, Default)]
pub struct InGameSettings {
    /// Shared page, control and option metadata model.
    model: openfnv_ui::settings::InGameSettings,
}

impl InGameSettings {
    /// Builds pages and controls from the resolved settings schema.
    #[must_use]
    pub fn from_sections(sections: &'static [repo_tools::config::SectionMeta]) -> Self {
        Self {
            model: openfnv_ui::settings::InGameSettings::from_sections(sections),
        }
    }

    /// Builds the hidden debug panel's linked controls from the debug section.
    #[must_use]
    pub(crate) fn debug_pages(sections: &'static [repo_tools::config::SectionMeta]) -> Self {
        Self {
            model: openfnv_ui::settings::InGameSettings::debug_pages(sections),
        }
    }
}

impl Deref for InGameSettings {
    type Target = openfnv_ui::settings::InGameSettings;

    fn deref(&self) -> &Self::Target {
        &self.model
    }
}

impl DerefMut for InGameSettings {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.model
    }
}

/// Live settings operations for one schema-bound in-game control.
pub trait InGameSettingExt {
    /// Returns whether a conflicting sibling setting is currently enabled.
    fn is_disabled(&self, settings: &RenderSettings, conflicts: &[&str]) -> bool;

    /// Returns whether an option button or toggle is active in the live settings.
    fn is_selected(&self, settings: &RenderSettings, value: Option<&str>) -> bool;

    /// Applies a choice or toggle click to the live settings resource.
    fn apply(self, settings: &mut RenderSettings, value: Option<&str>);
}

impl InGameSettingExt for InGameSetting {
    fn is_disabled(&self, settings: &RenderSettings, conflicts: &[&str]) -> bool {
        conflicts.iter().any(|field| {
            matches!(
                settings.in_ui_value(self.section, field),
                Some(UiValue::Bool { value: true })
            )
        })
    }

    fn is_selected(&self, settings: &RenderSettings, value: Option<&str>) -> bool {
        match (value, settings.in_ui_value(self.section, self.field)) {
            (None, Some(UiValue::Bool { value: on })) => on,
            (Some(expected), Some(UiValue::Text { value: current })) => current == expected,
            _ => false,
        }
    }

    fn apply(self, settings: &mut RenderSettings, value: Option<&str>) {
        let next = match value {
            Some(value) => UiValue::Text {
                value: value.to_string(),
            },
            None => match settings.in_ui_value(self.section, self.field) {
                Some(UiValue::Bool { value: current }) => UiValue::Bool { value: !current },
                _ => return,
            },
        };

        settings.set_in_ui_value(self.section, self.field, next);
    }
}

#[cfg(test)]
mod tests;
