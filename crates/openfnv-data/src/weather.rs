//! Weather, climate and game-global records.

use openfnv_core::FormId;
use openfnv_formats_esm::Signature;

use crate::bytes::{f32_value, text};
use crate::error::{DataError, Result};
use crate::signature::{EDID, FLTV, NAM0, TNAM, WLST};

/// One RGBA weather colour.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct WeatherColor {
    /// Red byte of the packed weather colour.
    pub red: u8,

    /// Green byte of the packed weather colour.
    pub green: u8,

    /// Blue byte of the packed weather colour.
    pub blue: u8,

    /// Alpha byte of the packed weather colour.
    pub alpha: u8,
}

impl WeatherColor {
    /// Channels in file order: red, green, blue, alpha.
    #[must_use]
    pub const fn to_array(self) -> [u8; 4] {
        [self.red, self.green, self.blue, self.alpha]
    }
}

/// Six time-of-day colours.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct WeatherColors {
    /// Colours from sunrise to midnight.
    pub values: [WeatherColor; 6],
}

impl WeatherColors {
    /// Slot 1, the file's second time-of-day entry.
    #[must_use]
    pub const fn day(self) -> WeatherColor {
        self.values[1]
    }
}

/// Fields decoded from a `WTHR` record.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Weather {
    /// Editor ID from `EDID`.
    pub editor_id: Option<String>,

    /// Sky-upper colours from `NAM0` group 0.
    pub sky_upper: WeatherColors,

    /// Fog colours from `NAM0` group 1.
    pub fog: WeatherColors,

    /// Ambient-light colours from `NAM0` group 3.
    pub ambient: WeatherColors,

    /// Sunlight colours from `NAM0` group 4.
    pub sunlight: WeatherColors,

    /// Sky-lower colours from `NAM0` group 7.
    pub sky_lower: WeatherColors,

    /// Horizon colours from `NAM0` group 8.
    pub horizon: WeatherColors,
}

impl Weather {
    /// Decodes a `WTHR` subrecord stream.
    pub fn decode<'a>(fields: impl IntoIterator<Item = (Signature, &'a [u8])>) -> Result<Self> {
        let mut weather = Self::default();
        let mut colors = None;

        for (signature, data) in fields {
            match signature {
                EDID => weather.editor_id = Some(text(signature, data)?),
                NAM0 => colors = Some(data),
                _ => {}
            }
        }

        if let Some(colors) = colors {
            weather.sky_upper = weather_colors(colors, 0)?;
            weather.fog = weather_colors(colors, 1)?;
            weather.ambient = weather_colors(colors, 3)?;
            weather.sunlight = weather_colors(colors, 4)?;
            weather.sky_lower = weather_colors(colors, 7)?;
            weather.horizon = weather_colors(colors, 8)?;
        }

        Ok(weather)
    }
}

/// One `WLST` weather entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClimateWeather {
    /// Form of the weather to switch to.
    pub weather: FormId,

    /// Static chance weight.
    pub chance: u32,

    /// Global whose value replaces the static chance when present.
    pub global: Option<FormId>,
}

/// A climate's day boundaries and moon settings from `TNAM`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ClimateTiming {
    /// Sunrise begin in 10-minute units.
    pub sunrise_begin: u8,

    /// Sunrise end in 10-minute units.
    pub sunrise_end: u8,

    /// Sunset begin in 10-minute units.
    pub sunset_begin: u8,

    /// Sunset end in 10-minute units.
    pub sunset_end: u8,

    /// Weather-change volatility.
    pub volatility: u8,

    /// Moon enable bits and phase length.
    pub moons_and_phase: u8,
}

/// Fields decoded from a `CLMT` record.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Climate {
    /// Editor ID from `EDID`.
    pub editor_id: Option<String>,

    /// Weather entries from `WLST`, in file order.
    pub weathers: Vec<ClimateWeather>,

    /// Day boundaries from `TNAM`.
    pub timing: Option<ClimateTiming>,
}

impl Climate {
    /// Decodes a `CLMT` subrecord stream.
    pub fn decode<'a>(fields: impl IntoIterator<Item = (Signature, &'a [u8])>) -> Result<Self> {
        let mut climate = Self::default();

        for (signature, data) in fields {
            match signature {
                EDID => climate.editor_id = Some(text(signature, data)?),
                TNAM => {
                    let bytes: [u8; 6] = data.try_into().map_err(|_| DataError::WrongSize {
                        signature,
                        size: data.len(),
                        expected: 6,
                    })?;

                    climate.timing = Some(ClimateTiming {
                        sunrise_begin: bytes[0],
                        sunrise_end: bytes[1],
                        sunset_begin: bytes[2],
                        sunset_end: bytes[3],
                        volatility: bytes[4],
                        moons_and_phase: bytes[5],
                    });
                }
                WLST => {
                    for entry in data.as_chunks::<12>().0 {
                        let weather = crate::bytes::u32_value(signature, &entry[..4])?;
                        let chance = crate::bytes::u32_value(signature, &entry[4..8])?;
                        let global = crate::bytes::u32_value(signature, &entry[8..12])?;

                        climate.weathers.push(ClimateWeather {
                            weather: FormId::from_raw(weather),
                            chance,
                            global: (global != 0).then(|| FormId::from_raw(global)),
                        });
                    }
                }
                _ => {}
            }
        }

        Ok(climate)
    }
}

/// Reads one colour group from a `NAM0` payload.
///
/// Newer records store six time slots per group; older ones store four. The
/// old layout leaves the high-noon and midnight slots at zero, as the game
/// does when it widens the table.
fn weather_colors(data: &[u8], group: usize) -> Result<WeatherColors> {
    let slots = match data.len() {
        240 => 6,
        160 => 4,
        size => {
            return Err(DataError::WrongSize {
                signature: NAM0,
                size,
                expected: 240,
            });
        }
    };
    let base = group * slots * 4;
    let mut values = [WeatherColor::default(); 6];

    for (index, value) in values.iter_mut().take(slots).enumerate() {
        let offset = base + index * 4;
        let bytes = &data[offset..offset + 4];

        *value = WeatherColor {
            red: bytes[0],
            green: bytes[1],
            blue: bytes[2],
            alpha: bytes[3],
        };
    }

    Ok(WeatherColors { values })
}

/// Fields decoded from a `GLOB` record.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Global {
    /// Editor ID from `EDID`.
    pub editor_id: Option<String>,

    /// Value from `FLTV`.
    pub value: f32,
}

impl Global {
    /// Decodes a `GLOB` subrecord stream.
    pub fn decode<'a>(fields: impl IntoIterator<Item = (Signature, &'a [u8])>) -> Result<Self> {
        let mut global = Self::default();

        for (signature, data) in fields {
            match signature {
                EDID => global.editor_id = Some(text(signature, data)?),
                FLTV => global.value = f32_value(signature, data)?,
                _ => {}
            }
        }

        Ok(global)
    }
}
