//! Climate, weather and weather component records.

pub(crate) mod climate;
mod record;
pub(crate) mod weather_types;

pub use record::{
    CloudLayerCount, Weather, WeatherIdentity, WeatherSkyColors, WeatherSound, WeatherSoundCategory,
};
