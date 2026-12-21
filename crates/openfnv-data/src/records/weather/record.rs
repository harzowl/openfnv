//! Weather, climate and game-global records.

use std::ops::{Deref, DerefMut};

use openfnv_core::{ByteRgba, FormId};
use openfnv_formats_esm::Signature;

use crate::bytes::{self, f32_value, text, uni32_value};
use crate::error::{DataError, Result};
use crate::records::image_space::fixed_parameter_data;
use crate::records::parameter_data::ImageSpaceParameters;
use crate::records::weather_types::{
    CloudLayerColors, CloudLayerSpeeds, CloudTextures, ImageSpaceModifiers, WeatherColors,
    WeatherData, WeatherFog, WeatherSlot,
};
use crate::signature::{
    ANAM, BNAM, CNAM, DATA, DNAM, EDID, FNAM, HNAM, INAM, LNAM, MNAM, MODL, NAM0, ONAM, PNAM, SNAM,
};

/// Editor ID and precipitation-model path decoded for a weather record.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct WeatherIdentity {
    /// Editor ID from `EDID`.
    pub editor_id: Option<String>,

    /// Precipitation model path from `MODL`.
    pub precipitation_model: Option<String>,
}

/// All named time-of-day colour groups stored by a weather record.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct WeatherSkyColors {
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
}

/// Number of active cloud layers recorded by a weather record.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CloudLayerCount {
    /// Active cloud layers from `LNAM`.
    pub value: u32,
}

impl CloudLayerCount {
    /// Default active layer count when `LNAM` is absent.
    const DEFAULT: Self = Self { value: 3 };

    /// Builds a cloud-layer count from its decoded word.
    #[must_use]
    pub const fn new(value: u32) -> Self {
        Self { value }
    }

    /// Returns the stored cloud-layer count.
    #[must_use]
    pub const fn value(self) -> u32 {
        self.value
    }
}

impl Default for CloudLayerCount {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// Sound category mixed into a weather ambience entry.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct WeatherSoundCategory {
    /// Sound category.
    pub kind: u32,
}

/// One weather sound entry from `SNAM`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WeatherSound {
    /// Sound form referenced by this `SNAM` entry.
    ///
    /// The category tells the engine how to mix the sound in the weather
    /// ambience.
    pub sound: FormId,

    /// Sound category.
    pub category: WeatherSoundCategory,
}

impl Deref for WeatherSound {
    type Target = WeatherSoundCategory;

    fn deref(&self) -> &Self::Target {
        &self.category
    }
}

impl DerefMut for WeatherSound {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.category
    }
}

impl Default for WeatherSound {
    fn default() -> Self {
        Self {
            sound: FormId::from_raw(0),
            category: WeatherSoundCategory { kind: 0 },
        }
    }
}

/// Fields decoded from a `WTHR` record.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Weather {
    /// Editor ID and precipitation model path.
    pub identity: WeatherIdentity,

    /// Time-of-day colour groups from `NAM0`.
    pub sky: WeatherSkyColors,

    /// Cloud-layer texture paths from `DNAM`, `CNAM`, `ANAM` and `BNAM`.
    pub cloud_textures: CloudTextures,

    /// Cloud-layer scroll speeds from `ONAM`.
    pub cloud_layer_speeds: CloudLayerSpeeds,

    /// Cloud-layer colours from `PNAM`, four layers by six time slots.
    pub cloud_colors: CloudLayerColors,

    /// Number of active cloud layers from `LNAM`; 3 when the field is absent.
    pub cloud_layer_count: CloudLayerCount,

    /// Packed `DATA` bytes in file order, padded with zero when absent.
    pub packed: WeatherData,

    /// Exterior fog distances and falloff powers from `FNAM`.
    pub fog_data: WeatherFog,

    /// Fourteen HDR parameters from `HNAM`, in file order.
    pub hdr_data: Vec<f32>,

    /// Two fixed legacy image-space parameter blocks from `INAM`.
    pub image_space_parameters: ImageSpaceParameters,

    /// Weather sound entries from `SNAM`.
    pub sounds: Vec<WeatherSound>,

    /// Per-time-slot image-space modifier forms.
    pub image_space_modifiers: ImageSpaceModifiers,
}

impl Weather {
    /// Decodes a `WTHR` subrecord stream.
    pub fn decode<'a>(fields: impl IntoIterator<Item = crate::RecordField<'a>>) -> Result<Self> {
        let mut weather = Self::default();
        let mut colors = None;

        for crate::RecordField { signature, data } in fields {
            match signature {
                EDID => weather.identity.editor_id = Some(text(signature, data)?),
                NAM0 => colors = Some(data),
                MODL => weather.identity.precipitation_model = Some(text(signature, data)?),
                DNAM => weather.cloud_textures.first_layer = Some(text(signature, data)?),
                CNAM => weather.cloud_textures.second_layer = Some(text(signature, data)?),
                ANAM => weather.cloud_textures.third_layer = Some(text(signature, data)?),
                BNAM => weather.cloud_textures.fourth_layer = Some(text(signature, data)?),
                ONAM => {
                    if data.len() == 4 {
                        weather.cloud_layer_speeds = CloudLayerSpeeds {
                            first_layer: data[0],
                            second_layer: data[1],
                            third_layer: data[2],
                            fourth_layer: data[3],
                        };
                    }
                }
                PNAM => weather.cloud_colors = cloud_colors(data)?,
                LNAM => {
                    weather.cloud_layer_count = CloudLayerCount::new(uni32_value(signature, data)?)
                }
                DATA => {
                    if let Some(data) = WeatherData::from_payload(data) {
                        weather.packed = data;
                    }
                }
                FNAM => weather.fog_data = fog_data(signature, data)?,
                HNAM => weather.hdr_data = bytes::f32_values(signature, data, 14)?,
                INAM => weather.image_space_parameters = image_space_parameters(signature, data)?,
                SNAM => weather.sounds.extend(weather_sounds(signature, data)?),
                MNAM => {
                    weather.image_space_modifiers.day =
                        Some(FormId::from_raw(bytes::uni32_value(signature, data)?));
                }
                _ => {
                    if let Some(slot) = image_space_slot(signature) {
                        weather.image_space_modifiers.set(
                            slot,
                            Some(FormId::from_raw(bytes::uni32_value(signature, data)?)),
                        );
                    }
                }
            }
        }

        if let Some(colors) = colors {
            weather.sky.sky_upper = weather_colors(colors, 0)?;
            weather.sky.fog = weather_colors(colors, 1)?;
            weather.sky.clouds_lower = weather_colors(colors, 2)?;
            weather.sky.ambient = weather_colors(colors, 3)?;
            weather.sky.sunlight = weather_colors(colors, 4)?;
            weather.sky.sun = weather_colors(colors, 5)?;
            weather.sky.stars = weather_colors(colors, 6)?;
            weather.sky.sky_lower = weather_colors(colors, 7)?;
            weather.sky.horizon = weather_colors(colors, 8)?;
            weather.sky.clouds_upper = weather_colors(colors, 9)?;
        }

        Ok(weather)
    }
}

/// Maps an on-disk `\0IAD` through `\5IAD` signature to its time slot.
fn image_space_slot(signature: Signature) -> Option<WeatherSlot> {
    let bytes = signature.to_raw_u32().to_le_bytes();

    if bytes.get(1..) != Some(b"IAD") {
        return None;
    }

    match bytes[0] {
        0 => Some(WeatherSlot::Sunrise),
        1 => Some(WeatherSlot::Day),
        2 => Some(WeatherSlot::Sunset),
        3 => Some(WeatherSlot::Night),
        4 => Some(WeatherSlot::HighNoon),
        5 => Some(WeatherSlot::Midnight),
        _ => None,
    }
}

/// Reads the two fixed image-space parameter blocks from `INAM`.
fn image_space_parameters(signature: Signature, data: &[u8]) -> Result<ImageSpaceParameters> {
    if data.len() != 304 {
        return Err(DataError::wrong_size(signature, data.len(), 304));
    }

    let first = fixed_parameter_data(&data[..152]);
    let second = fixed_parameter_data(&data[152..]);

    match (first, second) {
        (Some(first), Some(second)) => Ok(ImageSpaceParameters { first, second }),
        _ => Err(DataError::wrong_size(signature, data.len(), 304)),
    }
}

/// Reads `SNAM` sound entries.
fn weather_sounds(signature: Signature, data: &[u8]) -> Result<Vec<WeatherSound>> {
    data.as_chunks::<8>()
        .0
        .iter()
        .map(|entry| {
            Ok(WeatherSound {
                sound: FormId::from_raw(crate::bytes::uni32_value(signature, &entry[..4])?),
                category: WeatherSoundCategory {
                    kind: crate::bytes::uni32_value(signature, &entry[4..8])?,
                },
            })
        })
        .collect()
}

/// Reads exterior fog day/night distances and powers from `FNAM`.
fn fog_data(signature: Signature, data: &[u8]) -> Result<WeatherFog> {
    if data.len() != 24 && data.len() != 16 {
        return Err(DataError::wrong_size(signature, data.len(), 24));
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

/// Reads the four cloud-layer colour groups from a `PNAM` data.
fn cloud_colors(data: &[u8]) -> Result<CloudLayerColors> {
    let slots = match data.len() {
        96 => 6,
        64 => 4,
        size => {
            return Err(DataError::wrong_size(PNAM, size, 96));
        }
    };
    let layer = |index: usize| slots_into_colors(data, index * slots * 4, slots);

    Ok(CloudLayerColors {
        first_layer: layer(0),
        second_layer: layer(1),
        third_layer: layer(2),
        fourth_layer: layer(3),
    })
}

/// Reads one colour group from a `NAM0` data.
///
/// Newer records store six time slots per group; older ones store four. The
/// old layout leaves the high-noon and midnight slots at zero, as the game
/// does when it widens the table.
fn weather_colors(data: &[u8], group: usize) -> Result<WeatherColors> {
    let slots = match data.len() {
        240 => 6,
        160 => 4,
        size => {
            return Err(DataError::wrong_size(NAM0, size, 240));
        }
    };

    Ok(slots_into_colors(data, group * slots * 4, slots))
}

/// Reads up to six weather colour slots starting at a byte offset.
fn slots_into_colors(data: &[u8], base: usize, slots: usize) -> WeatherColors {
    let names = [
        WeatherSlot::Sunrise,
        WeatherSlot::Day,
        WeatherSlot::Sunset,
        WeatherSlot::Night,
        WeatherSlot::HighNoon,
        WeatherSlot::Midnight,
    ];
    let mut colors = WeatherColors::default();

    for (slot, name) in names.iter().enumerate().take(slots) {
        colors.set(*name, color_at(data, base + slot * 4));
    }

    colors
}

/// Reads one RGBA colour at a validated byte offset.
fn color_at(data: &[u8], offset: usize) -> ByteRgba {
    let bytes = &data[offset..offset + 4];

    ByteRgba {
        red: bytes[0],
        green: bytes[1],
        blue: bytes[2],
        alpha: bytes[3],
    }
}
