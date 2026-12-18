//! Runtime settings resource wrapping the loaded engine settings.

use bevy::prelude::*;
use bevy::window::PresentMode;
use openfnv_settings::{Settings, UiValue};

/// Engine settings loaded at startup and edited live by the in-game panel.
#[derive(Resource, Debug)]
pub struct RenderSettings {
    /// The complete loaded settings tree; fields stay in one schema.
    settings: Settings,

    /// Loaded or last-saved configuration restored by `RefreshINI`.
    saved: Settings,
}

impl Default for RenderSettings {
    fn default() -> Self {
        Self::new(Settings::default())
    }
}

impl RenderSettings {
    /// Wraps loaded engine settings as the renderer's live resource.
    #[must_use]
    pub fn new(settings: Settings) -> Self {
        let saved = settings.clone();

        Self { settings, saved }
    }

    /// Restores the live settings from the loaded or last-saved configuration.
    pub fn refresh_settings(&mut self) {
        self.settings = self.saved.clone();
    }

    /// Records the current live settings as the configuration restored by refresh.
    pub fn save_settings(&mut self) {
        self.saved = self.settings.clone();
    }

    /// Returns the loaded settings tree.
    #[must_use]
    pub fn settings(&self) -> &Settings {
        &self.settings
    }

    /// Returns the loaded settings tree for live edits.
    pub fn settings_mut(&mut self) -> &mut Settings {
        &mut self.settings
    }

    /// Returns the exterior cell radius derived from `graphics.grids_to_load`.
    #[must_use]
    pub fn cell_radius(&self) -> i32 {
        self.settings.graphics.cell_radius()
    }

    /// Returns the draw-distance and level-of-detail settings.
    #[must_use]
    pub fn lod(&self) -> &openfnv_settings::Lod {
        &self.settings.lod
    }

    /// Reads a linked setting value by section and field key.
    #[must_use]
    pub fn in_ui_value(&self, section: &str, field: &str) -> Option<UiValue> {
        self.settings.in_ui_value(section, field)
    }

    /// Writes a linked setting value by section and field key.
    pub fn set_in_ui_value(&mut self, section: &str, field: &str, value: UiValue) -> bool {
        self.settings.set_in_ui_value(section, field, value)
    }

    /// Resets a linked setting to its schema default by section and field key.
    pub fn reset_in_ui_value(&mut self, section: &str, field: &str) -> bool {
        self.settings.reset_in_ui_value(section, field)
    }

    /// Whether MSAA is enabled with more than one sample.
    #[must_use]
    pub fn msaa_enabled(&self) -> bool {
        !matches!(self.msaa(), Msaa::Off)
    }

    /// Whether alpha-tested materials use the MSAA coverage path.
    ///
    /// Transparency multisampling is automatic whenever MSAA is above off.
    #[must_use]
    pub fn transparency_coverage(&self) -> bool {
        self.msaa_enabled()
    }

    /// Returns the Bevy camera MSAA setting.
    #[must_use]
    pub(crate) fn msaa(&self) -> Msaa {
        match self.settings.graphics.antialiasing.samples() {
            2 => Msaa::Sample2,
            4 => Msaa::Sample4,
            8 => Msaa::Sample8,
            _ => Msaa::Off,
        }
    }

    /// Maps vsync onto Bevy's window present mode.
    #[must_use]
    pub fn present_mode(&self) -> PresentMode {
        if self.settings.display.vsync {
            PresentMode::AutoVsync
        } else {
            PresentMode::AutoNoVsync
        }
    }
}

#[cfg(test)]
mod tests;
