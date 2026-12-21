//! Weather transition, eye-free precipitation checks and line helpers.

use openfnv_core::GameTime;

use crate::world::World;

use super::{
    DEFAULT_TRANS_ACCEL, DEFAULT_TRANS_MAX, DEFAULT_TRANS_MIN, FormHandle, WeatherState,
    wrapped_hours,
};

/// Weather `DATA` byte 11 flag for rain.
const RAIN_FLAG: u8 = 0x04;

/// Weather `DATA` byte 11 flag for snow.
const SNOW_FLAG: u8 = 0x08;

impl WeatherState {
    /// Returns whether the sky's rain condition holds for the active weather pair.
    ///
    /// This is the `IsRaining` script condition: a rainy current weather past
    /// its `DATA[6]` threshold, or a rainy previous weather below its
    /// `DATA[7]` threshold during a transition.
    #[must_use]
    pub fn is_raining(&self, world: &World) -> bool {
        self.precipitation(world, RAIN_FLAG)
    }

    /// Returns whether the sky's snow condition holds for the active weather pair.
    #[must_use]
    pub fn is_snowing(&self, world: &World) -> bool {
        self.precipitation(world, SNOW_FLAG)
    }

    /// Returns whether the active weather has rain or snow flag `flag`.
    #[must_use]
    pub fn precipitation(&self, world: &World, flag: u8) -> bool {
        let current = self
            .transition
            .current
            .and_then(|form| world.weather_data(form))
            .is_some_and(|weather| self.current_precipitates(weather, flag));
        let previous = self
            .transition
            .previous
            .and_then(|form| world.weather_data(form))
            .is_some_and(|weather| self.previous_precipitates(weather, flag));

        current || previous
    }

    /// Returns whether the current weather is flagged and past its fade-in threshold.
    fn current_precipitates(&self, weather: &openfnv_data::Weather, flag: u8) -> bool {
        let data = weather.packed;

        data.flags() & flag != 0
            && self.transition.percent > 0.999 * f32::from(data.precipitation_begin()) / 255.0
    }

    /// Returns whether the previous weather is flagged and below its fade-out threshold.
    fn previous_precipitates(&self, weather: &openfnv_data::Weather, flag: u8) -> bool {
        let data = weather.packed;
        let fade_out = 0.001 + 0.999 * f32::from(data.precipitation_end()) / 255.0;

        data.flags() & flag != 0 && self.transition.percent < fade_out
    }

    /// Advances the current/previous transition share.
    pub(crate) fn advance_fade(&mut self, world: &World, hour: f32) {
        let (Some(current), Some(_)) = (self.transition.current, self.transition.previous) else {
            self.transition.percent = if self.transition.current.is_some() {
                1.0
            } else {
                0.0
            };

            return;
        };
        let length = transition_hours(world, Some(current)).hours().max(1e-4);
        let mut fade = wrapped_hours(hour, self.transition.last_update) / length;

        if let Some(start) = self.transition.sped_up {
            let accel = world
                .game_setting_float("fWeatherTransAccel")
                .unwrap_or(DEFAULT_TRANS_ACCEL);
            fade = (accel + 1.0) * (fade - start) + start;
        }

        if fade > 1.0 {
            self.transition.previous = None;
            self.transition.sped_up = None;
            self.transition.percent = 1.0;
        } else {
            self.transition.percent = fade.max(0.0);
        }
    }
}

/// Returns the transition duration in hours for one weather.
fn transition_hours(world: &World, weather: Option<FormHandle>) -> GameTime {
    let maximum = GameTime::from_hours(
        world
            .game_setting_float("fWeatherTransMax")
            .unwrap_or(DEFAULT_TRANS_MAX),
    );
    let minimum = GameTime::from_hours(
        world
            .game_setting_float("fWeatherTransMin")
            .unwrap_or(DEFAULT_TRANS_MIN),
    );

    weather
        .and_then(|form| world.weather_data(form))
        .map_or(maximum, |weather| {
            weather.packed.scaled_transition_spread(maximum, minimum)
        })
}
