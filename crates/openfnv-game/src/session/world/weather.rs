//! Weather state updates for the session.

use openfnv_core::{FormId, GameTime, Seconds};
use openfnv_world::{CellHandle, FormHandle, SkyMode, WeatherFrame, World};

use super::super::Session;

/// Engine default for `fWeatherFlashDuration` when the setting is absent.
const DEFAULT_FLASH_DURATION: f32 = 0.25;

/// Returns the sky weather mode for a cell, or `None` for ordinary interiors.
pub(crate) fn sky_mode(
    world: &World,
    cell: CellHandle,
    worldspace: Option<FormHandle>,
) -> Option<SkyMode> {
    if worldspace.is_some() {
        return Some(SkyMode::Exterior);
    }

    world
        .cell(cell)
        .is_some_and(|cell| cell.data().named.flags & 0x80 != 0)
        .then_some(SkyMode::InteriorSky)
}

impl Session {
    /// Advances the persistent weather state for the current sky mode.
    pub(crate) fn update_weather(&mut self) {
        let world = self
            .world_state
            .world
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let Some(mode) = sky_mode(&world, self.player.cell, self.player.worldspace) else {
            return;
        };

        self.weather.update_mode(
            &world,
            mode,
            GameTime::from_hours(self.time.calendar.game_hour),
        );
    }

    /// Returns the persistent current/previous weather transition.
    #[must_use]
    pub const fn weather_frame(&self) -> WeatherFrame {
        self.weather.frame()
    }

    /// Returns a loaded weather form for a FormID.
    fn weather_form(&self, weather: FormId) -> Option<FormHandle> {
        let world = self
            .world_state
            .world
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let form = world.form(weather)?;

        world.weather_data(form).map(|_| form)
    }

    /// Forces one weather immediately from its FormID.
    ///
    /// Returns `false` when the form is missing or not a weather record.
    /// `override_mode` pins the weather against climate and region selection.
    pub fn force_weather(&mut self, weather: FormId, override_mode: bool) -> bool {
        let Some(form) = self.weather_form(weather) else {
            return false;
        };

        let world = self
            .world_state
            .world
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        self.weather.force_weather(
            &world,
            form,
            override_mode,
            GameTime::from_hours(self.time.calendar.game_hour),
        );

        true
    }

    /// Sets the next weather target without forcing it immediately.
    ///
    /// Returns `false` when the form is missing or not a weather record.
    pub fn set_weather(&mut self, weather_id: FormId, override_others: bool) -> bool {
        let Some(form) = self.weather_form(weather_id) else {
            return false;
        };

        let world = self
            .world_state
            .world
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        self.weather.set_weather(
            &world,
            form,
            override_others,
            GameTime::from_hours(self.time.calendar.game_hour),
        );

        true
    }

    /// Clears a forced weather override so climate selection resumes.
    pub fn clear_weather_override(&mut self) {
        self.weather.clear_override();
    }

    /// Releases the forced weather override, returning whether one was set.
    pub fn release_weather_override(&mut self) -> bool {
        self.weather.release_override()
    }

    /// Starts a lightning flash on the weather state.
    pub fn trigger_lightning(&mut self, strength: f32) {
        self.weather.trigger_flash(strength);
    }

    /// Fades a lightning flash by the elapsed real seconds.
    pub(crate) fn decay_weather_flash(&mut self, seconds: Seconds) {
        let duration = self
            .read_world()
            .game_setting_float("fWeatherFlashDuration")
            .unwrap_or(DEFAULT_FLASH_DURATION);

        self.weather.decay_flash(seconds, Seconds::new(duration));
    }
}
