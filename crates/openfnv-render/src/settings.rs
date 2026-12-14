//! Runtime settings resource wrapping the loaded engine settings.

use bevy::prelude::*;
use bevy::window::PresentMode;
use openfnv_settings::{InGameValue, Settings};

/// Engine settings loaded at startup and edited live by the in-game panel.
#[derive(Resource, Debug)]
pub struct RenderSettings {
    /// The complete loaded settings tree; fields stay in one schema.
    settings: Settings,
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
        Self { settings }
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

    /// Reads a linked setting value by section and field key.
    #[must_use]
    pub fn in_game_value(&self, section: &str, field: &str) -> Option<InGameValue> {
        self.settings.in_game_value(section, field)
    }

    /// Writes a linked setting value by section and field key.
    pub fn set_in_game_value(&mut self, section: &str, field: &str, value: InGameValue) -> bool {
        self.settings.set_in_game_value(section, field, value)
    }

    /// Resets a linked setting to its schema default by section and field key.
    pub fn reset_in_game_value(&mut self, section: &str, field: &str) -> bool {
        self.settings.reset_in_game_value(section, field)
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
mod tests {
    use super::*;
    use openfnv_settings::Antialiasing;

    fn settings(antialiasing: Antialiasing, vsync: bool) -> RenderSettings {
        let mut settings = Settings::default();
        settings.graphics.antialiasing = antialiasing;
        settings.display.vsync = vsync;
        RenderSettings::new(settings)
    }

    #[test]
    fn maps_antialiasing_choices_to_bevy_msaa() {
        assert_eq!(RenderSettings::default().msaa(), Msaa::Off);
        assert_eq!(settings(Antialiasing::Off, true).msaa(), Msaa::Off);
        assert_eq!(settings(Antialiasing::Msaa2, true).msaa(), Msaa::Sample2);
        assert_eq!(settings(Antialiasing::Msaa4, true).msaa(), Msaa::Sample4);
        assert_eq!(settings(Antialiasing::Msaa8, true).msaa(), Msaa::Sample8);
    }

    #[test]
    fn vsync_maps_to_present_modes() {
        assert!(RenderSettings::default().settings().display.vsync);
        assert_eq!(
            RenderSettings::default().present_mode(),
            PresentMode::AutoVsync
        );
        assert_eq!(
            settings(Antialiasing::Msaa4, false).present_mode(),
            PresentMode::AutoNoVsync
        );
    }

    #[test]
    fn transparency_coverage_follows_msaa() {
        assert!(!RenderSettings::default().transparency_coverage());
        assert!(!settings(Antialiasing::Off, true).transparency_coverage());
        assert!(settings(Antialiasing::Msaa2, true).transparency_coverage());
        assert!(settings(Antialiasing::Msaa4, true).transparency_coverage());
        assert!(settings(Antialiasing::Msaa8, true).transparency_coverage());
    }

    #[test]
    fn in_game_values_round_trip_through_the_loaded_settings() {
        let mut render = RenderSettings::default();
        assert_eq!(
            render.in_game_value("graphics", "antialiasing"),
            Some(InGameValue::Text {
                value: "off".to_string(),
            })
        );
        assert!(render.set_in_game_value(
            "graphics",
            "antialiasing",
            InGameValue::Text {
                value: "msaa8".to_string(),
            }
        ));
        assert_eq!(render.settings().graphics.antialiasing, Antialiasing::Msaa8);
    }
}
