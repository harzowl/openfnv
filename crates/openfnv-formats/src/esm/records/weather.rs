//! Weather and climate record values.

use crate::FormId;

use super::super::subrecords::RawSubrecord;
use super::super::{error::Result, game_string::GameString, signature::Signature};

/// An RGBA colour from a weather record.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct WeatherColor {
    /// Red channel.
    pub red: u8,

    /// Green channel.
    pub green: u8,

    /// Blue channel.
    pub blue: u8,

    /// Alpha channel, normally zero in shipped weather data.
    pub alpha: u8,
}

/// The six time-of-day positions a weather stores colours for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum WeatherTime {
    /// Dawn.
    #[default]
    Sunrise,

    /// The main day window.
    Day,

    /// Dusk.
    Sunset,

    /// The main night window.
    Night,

    /// Noon.
    HighNoon,

    /// Midnight.
    Midnight,
}

impl WeatherTime {
    /// The five slots the sky colour blend actually consumes.
    ///
    /// `NAM0` stores a sixth `Midnight` slot, but `Sky::FillColorBlend` never
    /// selects it, so it is kept for parsing and ignored by the renderer.
    pub const ALL: [Self; 5] = [
        Self::Sunrise,
        Self::Day,
        Self::Sunset,
        Self::Night,
        Self::HighNoon,
    ];

    /// Returns the position of this slot inside a weather colour set.
    #[must_use]
    pub const fn index(self) -> usize {
        match self {
            Self::Sunrise => 0,
            Self::Day => 1,
            Self::Sunset => 2,
            Self::Night => 3,
            Self::HighNoon => 4,
            Self::Midnight => 5,
        }
    }

    /// Returns the next rendered slot, wrapping at high noon.
    #[must_use]
    pub const fn next(self) -> Self {
        match self {
            Self::Sunrise => Self::Day,
            Self::Day => Self::Sunset,
            Self::Sunset => Self::Night,
            Self::Night => Self::HighNoon,
            Self::HighNoon => Self::Sunrise,
            Self::Midnight => Self::Sunrise,
        }
    }

    /// Returns whether the fog distances should use the night values.
    #[must_use]
    pub const fn is_night(self) -> bool {
        matches!(self, Self::Night | Self::Midnight)
    }

    /// Returns a short label for overlays and logs.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Sunrise => "sunrise",
            Self::Day => "day",
            Self::Sunset => "sunset",
            Self::Night => "night",
            Self::HighNoon => "noon",
            Self::Midnight => "midnight",
        }
    }
}

/// A weather value sampled at the stored time-of-day slots.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct WeatherColors {
    /// One colour per stored slot, indexed by [`WeatherTime::index`].
    pub values: [WeatherColor; 6],
}

impl WeatherColors {
    /// Returns the colour for one slot.
    #[must_use]
    pub const fn get(&self, time: WeatherTime) -> WeatherColor {
        self.values[time.index()]
    }
}

/// Weather fog distances and falloff powers.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct WeatherFog {
    /// Near distance during the day.
    pub day_near: f32,

    /// Far distance during the day.
    pub day_far: f32,

    /// Near distance at night.
    pub night_near: f32,

    /// Far distance at night.
    pub night_far: f32,

    /// Day falloff power.
    pub day_power: f32,

    /// Night falloff power.
    pub night_power: f32,
}

impl WeatherFog {
    /// Returns the near distance for a slot.
    #[must_use]
    pub fn near(&self, time: WeatherTime) -> f32 {
        if time.is_night() {
            self.night_near
        } else {
            self.day_near
        }
    }

    /// Returns the far distance for a slot.
    #[must_use]
    pub fn far(&self, time: WeatherTime) -> f32 {
        if time.is_night() {
            self.night_far
        } else {
            self.day_far
        }
    }
}

/// A `WTHR` weather record.
#[derive(Debug, Clone, PartialEq)]
pub struct Weather {
    /// The file-local FormID.
    pub form_id: FormId,

    /// The editor identifier.
    pub editor_id: Option<GameString>,

    /// Sky-upper colours by time of day.
    pub sky_upper: WeatherColors,

    /// Fog colours by time of day.
    pub fog: WeatherColors,

    /// Ambient-light colours by time of day.
    pub ambient: WeatherColors,

    /// Sunlight colours by time of day.
    pub sunlight: WeatherColors,

    /// Sun-disc colours by time of day.
    pub sun: WeatherColors,

    /// Star colours by time of day.
    pub stars: WeatherColors,

    /// Sky-lower colours by time of day.
    pub sky_lower: WeatherColors,

    /// Horizon colours by time of day.
    pub horizon: WeatherColors,

    /// Fog distances from `FNAM`.
    pub fog_distances: Option<WeatherFog>,

    /// Wind speed from `DATA`.
    pub wind_speed: Option<u8>,

    /// Sun glare from `DATA`.
    pub sun_glare: Option<u8>,

    /// Transition delta in game hours from `DATA`.
    pub transition_delta: Option<u8>,

    /// Weather classification from `DATA`.
    pub classification: Option<u8>,
}

/// One weather entry in a climate's `WLST` list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClimateWeather {
    /// The `WTHR` FormID.
    pub weather: FormId,

    /// The base chance percentage.
    pub chance: i32,

    /// A global that gates the entry when present.
    pub global: Option<FormId>,
}

/// The climate day boundaries and moon settings from `TNAM`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ClimateTiming {
    /// Sunrise begin, in the record's raw byte clock.
    pub sunrise_begin: u8,

    /// Sunrise end.
    pub sunrise_end: u8,

    /// Sunset begin.
    pub sunset_begin: u8,

    /// Sunset end.
    pub sunset_end: u8,

    /// Weather-change volatility.
    pub volatility: u8,

    /// Moon enable bits and phase length.
    pub moons_and_phase: u8,
}

/// A `CLMT` climate record.
#[derive(Debug, Clone, PartialEq)]
pub struct Climate {
    /// The file-local FormID.
    pub form_id: FormId,

    /// The editor identifier.
    pub editor_id: Option<GameString>,

    /// The weather list from `WLST`.
    pub weathers: Vec<ClimateWeather>,

    /// The timing bytes from `TNAM`.
    pub timing: Option<ClimateTiming>,
}

/// A `GLOB` game-setting record.
#[derive(Debug, Clone, PartialEq)]
pub struct Global {
    /// The file-local FormID.
    pub form_id: FormId,

    /// The editor identifier.
    pub editor_id: Option<GameString>,

    /// The floating-point value from `FLTV`, when present.
    pub value: Option<f32>,
}

impl<'a> super::parse::RecordData<'a> {
    /// Parses a `WTHR` record.
    pub(super) fn weather(self) -> Result<Weather> {
        let colors = self.fields.first(Signature::NAM0);
        let data = self.fields.first(Signature::DATA);
        let fog_distances = match self.fields.first(Signature::FNAM) {
            Some(field) => Some(WeatherFog {
                day_near: field.f32_at(0)?,
                day_far: field.f32_at(4)?,
                night_near: field.f32_at(8)?,
                night_far: field.f32_at(12)?,
                day_power: field.f32_at(16)?,
                night_power: field.f32_at(20)?,
            }),
            None => None,
        };

        Ok(Weather {
            form_id: self.form_id,
            editor_id: self.editor_id(),
            sky_upper: weather_colors(colors, 0)?,
            fog: weather_colors(colors, 1)?,
            ambient: weather_colors(colors, 3)?,
            sunlight: weather_colors(colors, 4)?,
            sun: weather_colors(colors, 5)?,
            stars: weather_colors(colors, 6)?,
            sky_lower: weather_colors(colors, 7)?,
            horizon: weather_colors(colors, 8)?,
            fog_distances,
            wind_speed: data.map(|field| field.u8_at(0)).transpose()?,
            transition_delta: data.map(|field| field.u8_at(3)).transpose()?,
            sun_glare: data.map(|field| field.u8_at(4)).transpose()?,
            classification: data.map(|field| field.u8_at(11)).transpose()?,
        })
    }

    /// Parses a `CLMT` record.
    pub(super) fn climate(self) -> Result<Climate> {
        let mut weathers = Vec::new();

        if let Some(list) = self.fields.first(Signature::WLST) {
            for index in 0..list.data.len() / 12 {
                let base = index * 12;
                let global = list.u32_at(base + 8)?;

                weathers.push(ClimateWeather {
                    weather: FormId::from_raw(list.u32_at(base)?),
                    chance: list.i32_at(base + 4)?,
                    global: (global != 0).then(|| FormId::from_raw(global)),
                });
            }
        }

        let timing = match self.fields.first(Signature::TNAM) {
            Some(field) => Some(ClimateTiming {
                sunrise_begin: field.u8_at(0)?,
                sunrise_end: field.u8_at(1)?,
                sunset_begin: field.u8_at(2)?,
                sunset_end: field.u8_at(3)?,
                volatility: field.u8_at(4)?,
                moons_and_phase: field.u8_at(5)?,
            }),
            None => None,
        };

        Ok(Climate {
            form_id: self.form_id,
            editor_id: self.editor_id(),
            weathers,
            timing,
        })
    }

    /// Parses a `GLOB` record.
    pub(super) fn global(self) -> Result<Global> {
        Ok(Global {
            form_id: self.form_id,
            editor_id: self.editor_id(),
            value: self
                .fields
                .first(Signature::FLTV)
                .map(|field| field.f32_at(0))
                .transpose()?,
        })
    }
}

/// Reads one RGBA weather colour at a byte offset.
fn weather_color(field: &RawSubrecord<'_>, offset: usize) -> Result<WeatherColor> {
    let [red, green, blue, alpha] = field.rgba_at(offset)?;

    Ok(WeatherColor {
        red,
        green,
        blue,
        alpha,
    })
}

/// Reads one six-slot colour group from `NAM0`.
///
/// `NAM0` stores ten groups of six RGBA colours. The sky blend consumes the
/// first five slots per group; the sixth is the unused Midnight slot.
fn weather_colors(field: Option<&RawSubrecord<'_>>, group: usize) -> Result<WeatherColors> {
    let mut values = [WeatherColor::default(); 6];

    if let Some(field) = field {
        let base = group * 24;

        for (index, value) in values.iter_mut().enumerate() {
            *value = weather_color(field, base + index * 4)?;
        }
    }

    Ok(WeatherColors { values })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rendered_slots_exclude_the_unused_midnight_entry() {
        assert_eq!(WeatherTime::ALL.len(), 5);
        assert!(!WeatherTime::ALL.contains(&WeatherTime::Midnight));
        assert_eq!(WeatherTime::HighNoon.next(), WeatherTime::Sunrise);
        assert_eq!(WeatherTime::Midnight.index(), 5);
    }
}
