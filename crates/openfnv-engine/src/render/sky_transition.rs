//! Weather-to-weather blending.

use bevy::prelude::*;

use super::sky::{SkyPalette, SkyValues, SkyWeather};

/// One weather's sky and fog values at a fixed time of day.
#[derive(Debug, Clone, PartialEq)]
pub struct WeatherSnapshot {
    /// The weather's sky values.
    pub values: SkyValues,

    /// The weather Editor ID.
    pub label: Option<String>,
}

/// A running weather crossfade.
#[derive(Debug, Clone)]
pub(super) struct WeatherTransition {
    /// The weather fading out.
    from: WeatherSnapshot,

    /// The weather fading in.
    to: WeatherSnapshot,

    /// Elapsed game hours.
    elapsed: f32,

    /// Total game hours.
    duration: f32,
}

impl WeatherTransition {
    /// Starts a transition between two snapshots.
    const fn new(from: WeatherSnapshot, to: WeatherSnapshot, duration: f32) -> Self {
        Self {
            from,
            to,
            elapsed: 0.0,
            duration,
        }
    }

    /// Advances the transition in game hours and returns whether it completed.
    fn advance(&mut self, delta_hours: f32) -> bool {
        self.elapsed = (self.elapsed + delta_hours).min(self.duration);
        self.elapsed >= self.duration
    }

    /// Returns the blend fraction in `0..=1`.
    fn progress(&self) -> f32 {
        if self.duration <= f32::EPSILON {
            1.0
        } else {
            (self.elapsed / self.duration).clamp(0.0, 1.0)
        }
    }

    /// Returns the blended values at the current progress.
    fn blend(&self) -> WeatherSnapshot {
        blend_snapshots(&self.from, &self.to, self.progress())
    }
}

impl SkyWeather {
    /// Replaces the weather without a transition.
    pub fn set_initial(&mut self, snapshot: WeatherSnapshot) {
        self.values = snapshot.values;
        self.label = snapshot.label;
        self.transition = None;
    }

    /// Starts a transition to a new weather, or rejects it while one runs.
    ///
    /// `duration_hours` is the new weather's game-hour transition length.
    pub fn try_start(&mut self, snapshot: WeatherSnapshot, duration_hours: f32) -> bool {
        if self.transition.is_some() {
            return false;
        }

        let from = self.snapshot();

        if from == snapshot {
            return true;
        }

        let duration_hours = duration_hours.max(0.0);

        if duration_hours <= f32::EPSILON {
            self.set_initial(snapshot);
            return true;
        }

        self.label.clone_from(&snapshot.label);
        self.transition = Some(WeatherTransition::new(from, snapshot, duration_hours));

        true
    }

    /// Advances the active transition by a game-hour delta.
    pub fn advance(&mut self, delta_hours: f32) {
        let Some(mut transition) = self.transition.take() else {
            return;
        };

        if transition.advance(delta_hours) {
            self.values = transition.to.values;
            self.label = transition.to.label;

            return;
        }

        let blended = transition.blend();
        self.values = blended.values;
        self.transition = Some(transition);
    }

    /// Returns the transition fraction while one runs.
    #[must_use]
    pub fn transition_progress(&self) -> Option<f32> {
        self.transition.as_ref().map(WeatherTransition::progress)
    }

    /// Returns whether a weather transition is running.
    #[must_use]
    pub fn is_transitioning(&self) -> bool {
        self.transition.is_some()
    }

    /// Captures the current values as a transition source.
    fn snapshot(&self) -> WeatherSnapshot {
        WeatherSnapshot {
            values: self.values,
            label: self.label.clone(),
        }
    }
}

/// Advances the active weather transition from wall-clock deltas scaled by
/// `TimeScale`.
///
/// The original reads the game clock directly. Pausing, sleep/wait and
/// timescale overrides are tracked by #337.
pub(super) fn advance(time: Res<Time>, mut weather: ResMut<SkyWeather>) {
    if !weather.is_transitioning() {
        return;
    }

    let delta_hours = time.delta_secs() * weather.timescale / 3600.0;
    weather.advance(delta_hours);
}

/// Blends two weather snapshots.
fn blend_snapshots(from: &WeatherSnapshot, to: &WeatherSnapshot, t: f32) -> WeatherSnapshot {
    WeatherSnapshot {
        values: SkyValues {
            palettes: std::array::from_fn(|index| {
                blend_palette(from.values.palettes[index], to.values.palettes[index], t)
            }),
            fog_day: blend_pair(from.values.fog_day, to.values.fog_day, t),
            fog_night: blend_pair(from.values.fog_night, to.values.fog_night, t),
        },
        label: to.label.clone(),
    }
}

/// Blends one palette.
fn blend_palette(from: SkyPalette, to: SkyPalette, t: f32) -> SkyPalette {
    SkyPalette {
        sky_upper: blend_color(from.sky_upper, to.sky_upper, t),
        sky_lower: blend_color(from.sky_lower, to.sky_lower, t),
        horizon: blend_color(from.horizon, to.horizon, t),
        fog: blend_color(from.fog, to.fog, t),
        ambient: blend_color(from.ambient, to.ambient, t),
        sunlight: blend_color(from.sunlight, to.sunlight, t),
    }
}

/// Blends one colour in stored sRGB components.
fn blend_color(from: Color, to: Color, t: f32) -> Color {
    let from = from.to_srgba();
    let to = to.to_srgba();

    Color::srgba(
        lerp(from.red, to.red, t),
        lerp(from.green, to.green, t),
        lerp(from.blue, to.blue, t),
        lerp(from.alpha, to.alpha, t),
    )
}

/// Blends one near/far pair.
fn blend_pair(from: (f32, f32), to: (f32, f32), t: f32) -> (f32, f32) {
    (lerp(from.0, to.0, t), lerp(from.1, to.1, t))
}

/// Linear interpolation.
fn lerp(from: f32, to: f32, t: f32) -> f32 {
    from + (to - from) * t
}

#[cfg(test)]
mod tests {
    use super::*;

    fn palette(value: u8) -> SkyPalette {
        SkyPalette {
            sky_upper: Color::srgb_u8(value, 0, 0),
            sky_lower: Color::srgb_u8(0, value, 0),
            horizon: Color::srgb_u8(0, 0, value),
            fog: Color::srgb_u8(value, value, 0),
            ambient: Color::srgb_u8(0, value, value),
            sunlight: Color::srgb_u8(value, 0, value),
        }
    }

    fn snapshot(value: u8, fog: f32) -> WeatherSnapshot {
        WeatherSnapshot {
            values: SkyValues {
                palettes: [palette(value); 6],
                fog_day: (fog, fog * 2.0),
                fog_night: (fog / 2.0, fog),
            },
            label: Some(format!("weather-{value}")),
        }
    }

    fn started() -> SkyWeather {
        let mut weather = SkyWeather::default();
        weather.set_initial(snapshot(0, 10.0));
        assert!(weather.try_start(snapshot(255, 110.0), 0.25));

        weather
    }

    #[test]
    fn transition_blends_and_completes() {
        let mut weather = started();
        weather.advance(0.125);

        let halfway = weather.palette().sky_upper.to_srgba();
        assert!((halfway.red - 0.5).abs() < 0.01);
        assert!((weather.values.fog_day.0 - 60.0).abs() < 0.01);
        assert!(weather.transition_progress().is_some());

        weather.advance(0.125);

        let finished = weather.palette().sky_upper.to_srgba();
        assert!((finished.red - 1.0).abs() < 0.01);
        assert!((weather.values.fog_day.0 - 110.0).abs() < 0.01);
        assert!(!weather.is_transitioning());
    }

    #[test]
    fn another_weather_waits_for_the_transition() {
        let mut weather = started();

        assert!(!weather.try_start(snapshot(255, 210.0), 0.25));
    }
}
