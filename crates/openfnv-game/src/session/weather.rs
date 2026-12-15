//! Weather state updates for the session.

use openfnv_core::FormId;
use openfnv_world::WeatherFrame;

use crate::Session;

/// Engine default for `fWeatherFlashDuration` when the setting is absent.
const DEFAULT_FLASH_DURATION: f32 = 0.25;

impl Session {
    /// Advances the persistent weather state for the current climate and position.
    pub(super) fn update_weather(&mut self) {
        let Some(worldspace) = self.worldspace else {
            return;
        };
        let Some(climate_id) = self
            .world
            .worldspace_data(worldspace)
            .and_then(|space| space.climate)
        else {
            return;
        };
        let Some(climate) = self.world.form(climate_id) else {
            return;
        };
        let position = self
            .physics
            .character_position(&self.character)
            .map(|position| [position[0], position[1]]);

        self.weather.update(
            &self.world,
            climate,
            Some(self.cell),
            Some(worldspace),
            position,
            self.game_hour,
        );
    }

    /// Returns the persistent current/previous weather transition.
    #[must_use]
    pub const fn weather_frame(&self) -> WeatherFrame {
        self.weather.frame()
    }

    /// Forces one weather immediately from its FormID.
    ///
    /// Returns `false` when the form is missing or not a weather record.
    /// `override_mode` pins the weather against climate and region selection.
    pub fn force_weather(&mut self, weather: FormId, override_mode: bool) -> bool {
        let Some(form) = self.world.form(weather) else {
            return false;
        };

        if self.world.weather_data(form).is_none() {
            return false;
        }

        self.weather
            .force_weather(&self.world, form, override_mode, self.game_hour);

        true
    }

    /// Clears a forced weather override so climate selection resumes.
    pub fn clear_weather_override(&mut self) {
        self.weather.clear_override();
    }

    /// Starts a lightning flash on the weather state.
    pub fn trigger_lightning(&mut self, strength: f32) {
        self.weather.trigger_flash(strength);
    }

    /// Fades a lightning flash by the elapsed real seconds.
    pub(crate) fn decay_weather_flash(&mut self, seconds: f32) {
        let duration = self
            .world
            .game_setting_float("fWeatherFlashDuration")
            .unwrap_or(DEFAULT_FLASH_DURATION);

        self.weather.decay_flash(seconds, duration);
    }
}
