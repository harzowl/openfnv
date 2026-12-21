//! Named weather components, packed data and cloud layers.

use openfnv_core::{ByteRgba, FormId, GameTime, Rgb};

/// One of the six weather time-of-day slots.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WeatherSlot {
    /// Sunrise transition slot.
    ///
    /// Sampled while the sky blends from night to full daytime colours.
    Sunrise,

    /// Full daytime slot.
    ///
    /// Sampled between the sunrise and sunset blends when no transition is in
    /// progress.
    Day,

    /// Sunset transition slot.
    ///
    /// Sampled while the sky blends from daytime to night colours.
    Sunset,

    /// Night slot.
    ///
    /// Sampled after sunset fade-out and before sunrise fade-in.
    Night,

    /// Midday slot.
    ///
    /// Sampled around solar noon between the sunrise and sunset transitions.
    HighNoon,

    /// Midnight slot.
    ///
    /// Sampled in the middle of the night between sunset and sunrise.
    Midnight,
}

/// Six time-of-day colours with named slots.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct WeatherColors {
    /// Sunrise colour decoded for this group.
    ///
    /// Selected by [`WeatherSlot::Sunrise`] during the sunrise transition.
    pub sunrise: ByteRgba,

    /// Day colour decoded for this group.
    ///
    /// Selected by [`WeatherSlot::Day`] during full daylight.
    pub day: ByteRgba,

    /// Sunset colour decoded for this group.
    ///
    /// Selected by [`WeatherSlot::Sunset`] during the sunset transition.
    pub sunset: ByteRgba,

    /// Night colour decoded for this group.
    ///
    /// Selected by [`WeatherSlot::Night`] during the night window.
    pub night: ByteRgba,

    /// High-noon colour decoded for this group.
    ///
    /// Selected by [`WeatherSlot::HighNoon`] around solar noon.
    pub high_noon: ByteRgba,

    /// Midnight colour decoded for this group.
    ///
    /// Selected by [`WeatherSlot::Midnight`] during the middle of the night.
    pub midnight: ByteRgba,
}

impl WeatherColors {
    /// Returns the colour assigned to `slot`.
    #[must_use]
    pub const fn get(self, slot: WeatherSlot) -> ByteRgba {
        match slot {
            WeatherSlot::Sunrise => self.sunrise,
            WeatherSlot::Day => self.day,
            WeatherSlot::Sunset => self.sunset,
            WeatherSlot::Night => self.night,
            WeatherSlot::HighNoon => self.high_noon,
            WeatherSlot::Midnight => self.midnight,
        }
    }

    /// Stores one colour in `slot`.
    pub fn set(&mut self, slot: WeatherSlot, color: ByteRgba) {
        match slot {
            WeatherSlot::Sunrise => self.sunrise = color,
            WeatherSlot::Day => self.day = color,
            WeatherSlot::Sunset => self.sunset = color,
            WeatherSlot::Night => self.night = color,
            WeatherSlot::HighNoon => self.high_noon = color,
            WeatherSlot::Midnight => self.midnight = color,
        }
    }
}

/// Four cloud-layer texture paths.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CloudTextures {
    /// First cloud layer texture.
    pub first_layer: Option<String>,

    /// Second cloud layer texture.
    pub second_layer: Option<String>,

    /// Third cloud layer texture.
    pub third_layer: Option<String>,

    /// Fourth cloud layer texture.
    pub fourth_layer: Option<String>,
}

/// Four cloud-layer scroll speeds.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CloudLayerSpeeds {
    /// First cloud layer scroll speed.
    pub first_layer: u8,

    /// Second cloud layer scroll speed.
    pub second_layer: u8,

    /// Third cloud layer scroll speed.
    pub third_layer: u8,

    /// Fourth cloud layer scroll speed.
    pub fourth_layer: u8,
}

/// Colours for each of the four cloud layers.
///
/// Each layer carries the six time-of-day colours decoded from its `NAM0`
/// cloud colour group.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CloudLayerColors {
    /// First cloud layer colours.
    pub first_layer: WeatherColors,

    /// Second cloud layer colours.
    pub second_layer: WeatherColors,

    /// Third cloud layer colours.
    pub third_layer: WeatherColors,

    /// Fourth cloud layer colours.
    pub fourth_layer: WeatherColors,
}

/// Six weather time slots mapped to optional image-space modifier forms.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ImageSpaceModifiers {
    /// Sunrise modifier.
    pub sunrise: Option<FormId>,

    /// Day modifier.
    pub day: Option<FormId>,

    /// Sunset modifier.
    pub sunset: Option<FormId>,

    /// Night modifier.
    pub night: Option<FormId>,

    /// High-noon modifier.
    pub high_noon: Option<FormId>,

    /// Midnight modifier.
    pub midnight: Option<FormId>,
}

impl ImageSpaceModifiers {
    /// Returns the form assigned to `slot`.
    #[must_use]
    pub const fn get(self, slot: WeatherSlot) -> Option<FormId> {
        match slot {
            WeatherSlot::Midnight => self.midnight,
            WeatherSlot::HighNoon => self.high_noon,
            WeatherSlot::Night => self.night,
            WeatherSlot::Sunset => self.sunset,
            WeatherSlot::Day => self.day,
            WeatherSlot::Sunrise => self.sunrise,
        }
    }

    /// Stores one form in `slot`.
    pub fn set(&mut self, slot: WeatherSlot, value: Option<FormId>) {
        match slot {
            WeatherSlot::Sunrise => self.sunrise = value,
            WeatherSlot::Day => self.day = value,
            WeatherSlot::Sunset => self.sunset = value,
            WeatherSlot::Night => self.night = value,
            WeatherSlot::HighNoon => self.high_noon = value,
            WeatherSlot::Midnight => self.midnight = value,
        }
    }

    /// Iterates over all six slots mutably.
    pub fn iter_mut(&mut self) -> impl Iterator<Item = &mut Option<FormId>> {
        [
            &mut self.sunrise,
            &mut self.day,
            &mut self.sunset,
            &mut self.night,
            &mut self.high_noon,
            &mut self.midnight,
        ]
        .into_iter()
    }
}

/// Packed `WTHR` `DATA` bytes with named accessors.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct WeatherData {
    /// Wind speed byte at payload offset 0.
    wind_speed: u8,

    /// Payload byte at offset 1 retained without semantic interpretation.
    reserved_first: u8,

    /// Payload byte at offset 2 retained without semantic interpretation.
    reserved_second: u8,

    /// Weather transition spread byte at offset 3.
    transition_spread: u8,

    /// Byte at offset 4 carrying the raw sun-glare value scaled between the
    /// configured glare limits when the sky look resolves the sun disc.
    sun_glare: u8,

    /// Payload byte at offset 5 retained without semantic interpretation.
    reserved_third: u8,

    /// Precipitation fade-in threshold byte at offset 6.
    precipitation_begin: u8,

    /// Precipitation fade-out threshold byte at offset 7.
    precipitation_end: u8,

    /// Payload byte at offset 8 retained without semantic interpretation.
    reserved_fourth: u8,

    /// Payload byte at offset 9 retained without semantic interpretation.
    reserved_fifth: u8,

    /// Payload byte at offset 10 retained without semantic interpretation.
    reserved_sixth: u8,

    /// Rain and snow flag byte at offset 11.
    precipitation_flags: u8,

    /// Lightning red channel byte at offset 12.
    lightning_red: u8,

    /// Lightning green channel byte at offset 13.
    lightning_green: u8,

    /// Lightning blue channel byte at offset 14.
    lightning_blue: u8,
}

impl WeatherData {
    /// Wind speed byte, used to scale cloud scrolling.
    #[must_use]
    pub const fn wind_speed(self) -> u8 {
        self.wind_speed
    }

    /// Weather transition spread byte.
    #[must_use]
    pub const fn transition_spread(self) -> u8 {
        self.transition_spread
    }

    /// Raw sun-glare byte from `DNAM`.
    ///
    /// The byte is scaled between the configured glare limits when the sky
    /// look resolves the sun disc.
    #[must_use]
    pub const fn sun_glare(self) -> u8 {
        self.sun_glare
    }

    /// Current weather precipitation fade-in threshold byte.
    #[must_use]
    pub const fn precipitation_begin(self) -> u8 {
        self.precipitation_begin
    }

    /// Previous weather precipitation fade-out threshold byte.
    #[must_use]
    pub const fn precipitation_end(self) -> u8 {
        self.precipitation_end
    }

    /// Rain and snow flag byte.
    #[must_use]
    pub const fn flags(self) -> u8 {
        self.precipitation_flags
    }

    /// Lightning colour limits as normalized channels.
    #[must_use]
    pub fn lightning_color(self) -> Rgb {
        Rgb::new(
            f32::from(self.lightning_red) / 255.0,
            f32::from(self.lightning_green) / 255.0,
            f32::from(self.lightning_blue) / 255.0,
        )
    }

    /// Scales the transition spread into `minimum..=maximum`.
    #[must_use]
    pub fn scaled_transition_spread(self, maximum: GameTime, minimum: GameTime) -> GameTime {
        GameTime::from_hours(scaled_byte(
            self.transition_spread,
            maximum.hours(),
            minimum.hours(),
        ))
    }

    /// Scales the sun glare byte into `minimum..=maximum`.
    #[must_use]
    pub fn scaled_sun_glare(self, maximum: f32, minimum: f32) -> f32 {
        scaled_byte(self.sun_glare, maximum, minimum)
    }

    /// Returns a copy with the transition spread byte replaced.
    #[must_use]
    pub const fn with_transition_spread(mut self, value: u8) -> Self {
        self.transition_spread = value;

        self
    }

    /// Returns a copy with the sun glare byte replaced.
    #[must_use]
    pub const fn with_sun_glare(mut self, value: u8) -> Self {
        self.sun_glare = value;

        self
    }

    /// Returns a copy with the rain/snow flag byte replaced.
    #[must_use]
    pub const fn with_flags(mut self, value: u8) -> Self {
        self.precipitation_flags = value;

        self
    }

    /// Returns a copy with the wind speed byte replaced.
    #[must_use]
    pub const fn with_wind_speed(mut self, value: u8) -> Self {
        self.wind_speed = value;

        self
    }

    /// Returns a copy with the precipitation threshold bytes replaced.
    #[must_use]
    pub const fn with_precipitation_thresholds(
        mut self,
        thresholds: PrecipitationThresholds,
    ) -> Self {
        self.precipitation_begin = thresholds.begin;
        self.precipitation_end = thresholds.end;

        self
    }

    /// Returns a copy with the lightning colour bytes replaced.
    #[must_use]
    pub const fn with_lightning(mut self, red: u8, green: u8, blue: u8) -> Self {
        self.lightning_red = red;
        self.lightning_green = green;
        self.lightning_blue = blue;

        self
    }

    /// Decodes a 15-byte or legacy 12-byte `DATA` payload.
    pub(crate) fn from_payload(data: &[u8]) -> Option<Self> {
        let mut raw = [0u8; 15];

        if data.len() == 15 {
            raw.copy_from_slice(data);
        } else if data.len() == 12 {
            raw[..12].copy_from_slice(data);
            raw[12..].fill(255);
        } else {
            return None;
        }

        Some(Self {
            wind_speed: raw[0],
            reserved_first: raw[1],
            reserved_second: raw[2],
            transition_spread: raw[3],
            sun_glare: raw[4],
            reserved_third: raw[5],
            precipitation_begin: raw[6],
            precipitation_end: raw[7],
            reserved_fourth: raw[8],
            reserved_fifth: raw[9],
            reserved_sixth: raw[10],
            precipitation_flags: raw[11],
            lightning_red: raw[12],
            lightning_green: raw[13],
            lightning_blue: raw[14],
        })
    }
}

/// Current and previous weather precipitation fade thresholds.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PrecipitationThresholds {
    /// Current weather fade-in threshold byte.
    pub begin: u8,

    /// Previous weather fade-out threshold byte.
    pub end: u8,
}

impl PrecipitationThresholds {
    /// Builds precipitation thresholds from their named boundaries.
    #[must_use]
    pub const fn new(begin: u8, end: u8) -> Self {
        Self { begin, end }
    }
}

/// Scales one byte as an unsigned fraction of 255 into `minimum..=maximum`.
fn scaled_byte(value: u8, maximum: f32, minimum: f32) -> f32 {
    f32::from(value) / 255.0 * (maximum - minimum) + minimum
}

/// Exterior fog distances and falloff powers from `FNAM`.
///
/// The first two pairs are near/far day and night distances; the last two
/// values are the day and night falloff powers. The fields mirror the record
/// encoding; the renderer resolves them into `FogValues` for one frame.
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
