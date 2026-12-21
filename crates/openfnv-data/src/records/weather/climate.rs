//! Climate records and weather chance lists.

use std::ops::{Deref, DerefMut};

use openfnv_core::FormId;
use openfnv_formats_esm::Signature;

use crate::bytes::text;
use crate::error::{DataError, Result};
use crate::signature::{EDID, FNAM, GNAM, MODL, TNAM, WLST};

/// Static fallback selection weight carried by one climate weather entry.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ClimateChance {
    /// Fallback selection weight.
    ///
    /// Used when `global` is absent. Zero skips the entry; a referenced global
    /// replaces this value before the weighted roll.
    pub chance: u32,
}

/// One `WLST` weather entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClimateWeather {
    /// Form of the weather to switch to.
    pub weather: FormId,

    /// Fallback selection weight.
    pub fallback: ClimateChance,

    /// Global whose value replaces the static chance when present.
    pub global: Option<FormId>,
}

impl Deref for ClimateWeather {
    type Target = ClimateChance;

    fn deref(&self) -> &Self::Target {
        &self.fallback
    }
}

impl DerefMut for ClimateWeather {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.fallback
    }
}

/// A climate's day boundaries and moon settings from `TNAM`.
///
/// The fields mirror the record encoding; the renderer converts them into its
/// `Timing` owner.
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

/// Sun-disc and sun-glare texture paths from `FNAM` and `GNAM`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SunTextures {
    /// Sun-disc texture path from `FNAM`.
    pub disc: Option<String>,

    /// Sun-glare texture path from `GNAM`.
    pub glare: Option<String>,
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

    /// Sun-disc and sun-glare texture paths from `FNAM` and `GNAM`.
    pub sun_textures: SunTextures,

    /// Night-sky model path from `MODL`.
    pub stars_model: Option<String>,
}

impl Climate {
    /// Decodes a `CLMT` subrecord stream.
    pub fn decode<'a>(fields: impl IntoIterator<Item = crate::RecordField<'a>>) -> Result<Self> {
        let mut climate = Self::default();

        for crate::RecordField { signature, data } in fields {
            match signature {
                EDID => climate.editor_id = Some(text(signature, data)?),
                FNAM => climate.sun_textures.disc = Some(text(signature, data)?),
                GNAM => climate.sun_textures.glare = Some(text(signature, data)?),
                MODL => climate.stars_model = Some(text(signature, data)?),
                TNAM => {
                    let bytes: [u8; 6] = data
                        .try_into()
                        .map_err(|_| DataError::wrong_size(signature, data.len(), 6))?;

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
                    let entries = ClimateWeather::decode_entries(signature, data)?;

                    if !entries.is_empty() {
                        climate.weathers = entries;
                    }
                }
                _ => {}
            }
        }

        Ok(climate)
    }
}

impl ClimateWeather {
    /// Reads weather chance entries shared by climate and region lists.
    pub(crate) fn decode_entries(signature: Signature, data: &[u8]) -> Result<Vec<Self>> {
        let mut entries = Vec::with_capacity(data.len() / 12);

        for entry in data.as_chunks::<12>().0 {
            let weather = crate::bytes::uni32_value(signature, &entry[..4])?;
            let chance = crate::bytes::uni32_value(signature, &entry[4..8])?;
            let global = crate::bytes::uni32_value(signature, &entry[8..12])?;

            entries.push(Self {
                weather: FormId::from_raw(weather),
                fallback: ClimateChance { chance },
                global: (global != 0).then(|| FormId::from_raw(global)),
            });
        }

        entries.reverse();
        entries.sort_by_key(|entry| std::cmp::Reverse(entry.chance));

        Ok(entries)
    }
}
