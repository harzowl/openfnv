//! Weather transition, eye-free precipitation checks and line helpers.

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
        let byte =
            |data: &openfnv_data::Weather, index: usize| f32::from(data.data_byte(index)) / 255.0;
        let current = self
            .current
            .and_then(|form| world.weather_data(form))
            .is_some_and(|weather| {
                weather.data_byte(11) & flag != 0 && self.percent > 0.999 * byte(weather, 6)
            });
        let previous = self
            .previous
            .and_then(|form| world.weather_data(form))
            .is_some_and(|weather| {
                weather.data_byte(11) & flag != 0 && self.percent < 0.001 + 0.999 * byte(weather, 7)
            });

        current || previous
    }

    /// Advances the current/previous transition share.
    pub(super) fn advance_fade(&mut self, world: &World, hour: f32) {
        let (Some(current), Some(_)) = (self.current, self.previous) else {
            self.percent = if self.current.is_some() { 1.0 } else { 0.0 };

            return;
        };
        let length = transition_hours(world, Some(current)).max(1e-4);
        let mut fade = wrapped_hours(hour, self.last_update) / length;

        if let Some(start) = self.sped_up {
            let accel = world
                .game_setting_float("fWeatherTransAccel")
                .unwrap_or(DEFAULT_TRANS_ACCEL);
            fade = (accel + 1.0) * (fade - start) + start;
        }

        if fade > 1.0 {
            self.previous = None;
            self.sped_up = None;
            self.percent = 1.0;
        } else {
            self.percent = fade.max(0.0);
        }
    }
}

/// Returns the transition duration in hours for one weather.
fn transition_hours(world: &World, weather: Option<FormHandle>) -> f32 {
    let maximum = world
        .game_setting_float("fWeatherTransMax")
        .unwrap_or(DEFAULT_TRANS_MAX);
    let minimum = world
        .game_setting_float("fWeatherTransMin")
        .unwrap_or(DEFAULT_TRANS_MIN);

    weather
        .and_then(|form| world.weather_data(form))
        .map_or(maximum, |weather| weather.scaled_data(3, maximum, minimum))
}
