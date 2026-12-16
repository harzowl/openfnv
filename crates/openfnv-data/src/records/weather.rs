//! Weather, climate and game-global records.

use openfnv_core::FormId;
use openfnv_formats_esm::Signature;

use crate::bytes::{self, f32_value, text, u32_value};
use crate::error::{DataError, Result};
use crate::records::image_space::{ImageSpaceParameterData, fixed_parameter_data};
use crate::signature::{
    ANAM, BNAM, CNAM, DATA, DNAM, EDID, FNAM, HNAM, INAM, LNAM, MNAM, MODL, NAM0, ONAM, PNAM, SNAM,
};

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

/// Exterior fog distances and falloff powers from `FNAM`.
///
/// The first two pairs are near/far day and night distances; the last two
/// values are the day and night falloff powers.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WeatherFog {
    /// Near distance during the day.
    pub day_near: f32,

    /// Far distance during the day.
    pub day_far: f32,

    /// Near distance at night.
    pub night_near: f32,

    /// Far distance at night.
    pub night_far: f32,

    /// Falloff power during the day.
    pub day_power: f32,

    /// Falloff power at night.
    pub night_power: f32,
}

impl Default for WeatherFog {
    fn default() -> Self {
        Self {
            day_near: 0.0,
            day_far: 0.0,
            night_near: 0.0,
            night_far: 0.0,
            day_power: 1.0,
            night_power: 1.0,
        }
    }
}

/// Fields decoded from a `WTHR` record.
#[derive(Debug, Clone, Default, PartialEq)]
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

    /// Sun-disc colours from `NAM0` group 5.
    pub sun: WeatherColors,

    /// Star colours from `NAM0` group 6.
    pub stars: WeatherColors,

    /// Lower cloud colours from `NAM0` group 2.
    pub clouds_lower: WeatherColors,

    /// Upper cloud colours from `NAM0` group 9.
    pub clouds_upper: WeatherColors,

    /// Precipitation model path from `MODL`.
    pub precipitation_model: Option<String>,

    /// Cloud-layer texture paths from `DNAM`, `CNAM`, `ANAM` and `BNAM`.
    pub cloud_textures: [Option<String>; 4],

    /// Raw cloud-layer scroll speeds from `ONAM`.
    pub cloud_layer_speeds: [u8; 4],

    /// Cloud-layer colours from `PNAM`, four layers by six time slots.
    pub cloud_colors: [WeatherColors; 4],

    /// Number of active cloud layers from `LNAM`; 3 when the field is absent.
    pub cloud_layer_count: u32,

    /// Raw `DATA` bytes in file order, padded with zero when absent.
    ///
    /// The first byte is wind speed, byte 4 is sun glare, byte 3 is the
    /// weather transition spread, and bytes 11 to 13 are lightning colour.
    pub weather_data: [u8; 15],

    /// Exterior fog distances and falloff powers from `FNAM`.
    pub fog_data: WeatherFog,

    /// Fourteen HDR parameters from `HNAM`, in file order.
    pub hdr_data: [f32; 14],

    /// Two fixed legacy image-space parameter blocks from `INAM`.
    pub image_space_parameters: [ImageSpaceParameterData; 2],

    /// Weather sound entries from `SNAM`.
    pub sounds: Vec<WeatherSound>,

    /// Per-time-slot image-space modifier forms.
    pub image_space_modifiers: [Option<FormId>; 6],
}

/// One weather sound entry from `SNAM`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WeatherSound {
    /// Sound form.
    pub sound: FormId,

    /// Sound category.
    pub kind: u32,
}

impl Default for WeatherSound {
    fn default() -> Self {
        Self {
            sound: FormId::from_raw(0),
            kind: 0,
        }
    }
}

impl Weather {
    /// Returns one raw `DATA` byte, or zero past the end.
    #[must_use]
    pub fn data_byte(&self, index: usize) -> u8 {
        self.weather_data.get(index).copied().unwrap_or(0)
    }

    /// Scales one `DATA` byte into the inclusive range `minimum..=maximum`.
    ///
    /// The engine reads the byte as an unsigned fraction of 255.
    #[must_use]
    pub fn scaled_data(&self, index: usize, maximum: f32, minimum: f32) -> f32 {
        f32::from(self.data_byte(index)) / 255.0 * (maximum - minimum) + minimum
    }

    /// Decodes a `WTHR` subrecord stream.
    pub fn decode<'a>(fields: impl IntoIterator<Item = (Signature, &'a [u8])>) -> Result<Self> {
        let mut weather = Self {
            cloud_layer_count: 3,
            ..Self::default()
        };
        let mut colors = None;

        for (signature, data) in fields {
            match signature {
                EDID => weather.editor_id = Some(text(signature, data)?),
                NAM0 => colors = Some(data),
                MODL => weather.precipitation_model = Some(text(signature, data)?),
                DNAM => weather.cloud_textures[0] = Some(text(signature, data)?),
                CNAM => weather.cloud_textures[1] = Some(text(signature, data)?),
                ANAM => weather.cloud_textures[2] = Some(text(signature, data)?),
                BNAM => weather.cloud_textures[3] = Some(text(signature, data)?),
                ONAM => {
                    if let Ok(bytes) = <[u8; 4]>::try_from(data) {
                        weather.cloud_layer_speeds = bytes;
                    }
                }
                PNAM => weather.cloud_colors = cloud_colors(data)?,
                LNAM => weather.cloud_layer_count = u32_value(signature, data)?,
                DATA => {
                    if data.len() == 15 {
                        weather.weather_data.copy_from_slice(data);
                    } else if data.len() == 12 {
                        weather.weather_data[..12].copy_from_slice(data);
                        weather.weather_data[12..].fill(255);
                    }
                }
                FNAM => weather.fog_data = fog_data(signature, data)?,
                HNAM => weather.hdr_data = bytes::f32_array(signature, data)?,
                INAM => weather.image_space_parameters = image_space_parameters(signature, data)?,
                SNAM => weather.sounds.extend(weather_sounds(signature, data)?),
                MNAM => {
                    weather.image_space_modifiers[1] =
                        Some(FormId::from_raw(bytes::u32_value(signature, data)?));
                }
                _ => {
                    if let Some(index) = image_space_slot(signature) {
                        weather.image_space_modifiers[index] =
                            Some(FormId::from_raw(bytes::u32_value(signature, data)?));
                    }
                }
            }
        }

        if let Some(colors) = colors {
            weather.sky_upper = weather_colors(colors, 0)?;
            weather.fog = weather_colors(colors, 1)?;
            weather.clouds_lower = weather_colors(colors, 2)?;
            weather.ambient = weather_colors(colors, 3)?;
            weather.sunlight = weather_colors(colors, 4)?;
            weather.sun = weather_colors(colors, 5)?;
            weather.stars = weather_colors(colors, 6)?;
            weather.sky_lower = weather_colors(colors, 7)?;
            weather.horizon = weather_colors(colors, 8)?;
            weather.clouds_upper = weather_colors(colors, 9)?;
        }

        Ok(weather)
    }
}

/// Maps an on-disk `\0IAD` through `\5IAD` signature to its slot index.
fn image_space_slot(signature: Signature) -> Option<usize> {
    let bytes = signature.as_bytes();

    if bytes.get(1..) != Some(b"IAD") {
        return None;
    }

    let index = usize::from(bytes[0]);

    (index <= 5).then_some(index)
}

/// Reads the two fixed image-space parameter blocks from `INAM`.
fn image_space_parameters(
    signature: Signature,
    data: &[u8],
) -> Result<[ImageSpaceParameterData; 2]> {
    let first = fixed_parameter_data(data.get(..152).unwrap_or_default());
    let second = fixed_parameter_data(data.get(152..).unwrap_or_default());

    match (first, second) {
        (Some(first), Some(second)) if data.len() == 304 => Ok([first, second]),
        _ => Err(DataError::WrongSize {
            signature,
            size: data.len(),
            expected: 304,
        }),
    }
}

/// Reads `SNAM` sound entries.
fn weather_sounds(signature: Signature, data: &[u8]) -> Result<Vec<WeatherSound>> {
    data.as_chunks::<8>()
        .0
        .iter()
        .map(|entry| {
            Ok(WeatherSound {
                sound: FormId::from_raw(crate::bytes::u32_value(signature, &entry[..4])?),
                kind: crate::bytes::u32_value(signature, &entry[4..8])?,
            })
        })
        .collect()
}

/// Reads exterior fog day/night distances and powers from `FNAM`.
fn fog_data(signature: Signature, data: &[u8]) -> Result<WeatherFog> {
    if data.len() != 24 && data.len() != 16 {
        return Err(DataError::WrongSize {
            signature,
            size: data.len(),
            expected: 24,
        });
    }

    let value = |index: usize| -> Result<f32> {
        f32_value(
            signature,
            data.get(index * 4..index * 4 + 4).unwrap_or_default(),
        )
    };
    let mut fog = WeatherFog {
        day_near: value(0)?,
        day_far: value(1)?,
        night_near: value(2)?,
        night_far: value(3)?,
        ..WeatherFog::default()
    };

    if data.len() == 24 {
        fog.day_power = value(4)?;
        fog.night_power = value(5)?;
    }

    Ok(fog)
}

/// Reads the four cloud-layer colour groups from a `PNAM` payload.
fn cloud_colors(data: &[u8]) -> Result<[WeatherColors; 4]> {
    let slots = match data.len() {
        96 => 6,
        64 => 4,
        size => {
            return Err(DataError::WrongSize {
                signature: PNAM,
                size,
                expected: 96,
            });
        }
    };
    let mut layers = [WeatherColors::default(); 4];

    for (layer, colors) in layers.iter_mut().enumerate() {
        for (slot, value) in colors.values.iter_mut().enumerate().take(slots) {
            *value = color_at(data, (layer * slots + slot) * 4);
        }
    }

    Ok(layers)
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
        *value = color_at(data, base + index * 4);
    }

    Ok(WeatherColors { values })
}

/// Reads one RGBA colour at a validated byte offset.
fn color_at(data: &[u8], offset: usize) -> WeatherColor {
    let bytes = &data[offset..offset + 4];

    WeatherColor {
        red: bytes[0],
        green: bytes[1],
        blue: bytes[2],
        alpha: bytes[3],
    }
}
