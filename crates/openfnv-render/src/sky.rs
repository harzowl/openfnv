//! Weather-derived sky colours and the gradient pass.

use openfnv_world::{CellHandle, WeatherFrame, World};

pub use crate::sky_color::Sky;
pub(crate) use crate::sky_color::color;
use crate::sky_color::{
    CloudLayer, DAYTIME_EXTENSION, DEFAULT_FLASH_AMBIENT, DEFAULT_FLASH_DIRECTIONAL, blend_pair,
    cloud_layer, finish_color,
};

use crate::exterior_fog::{ExteriorFog, FogValues};
use crate::interior::InteriorFog;
use crate::sun::{SunLook, Timing, WeatherMix};

/// Full sky look for the dome and clouds.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct SkyLook {
    /// Blended lighting and atmosphere colours.
    pub sky: Sky,

    /// Cloud layers in NIF order.
    pub clouds: [CloudLayer; 4],

    /// Whether the cell is interior and should hide the sky dome.
    pub interior: bool,

    /// Blended distance fog, from `XCLL` indoors or weather `FNAM` outdoors.
    pub fog: Option<FogValues>,

    /// Directional light, sun billboard and climate texture inputs.
    pub sun_look: SunLook,

    /// Weighted per-slot weather tint and fade.
    pub image_space: crate::image_space::ImageSpaceLook,
}

impl SkyLook {
    /// Returns the neutral look when no weather resolves.
    #[must_use]
    pub(crate) fn neutral() -> Self {
        Self {
            sky: Sky::neutral(),
            clouds: std::array::from_fn(|_| CloudLayer::default()),
            interior: false,
            fog: None,
            sun_look: SunLook::neutral(),
            image_space: crate::image_space::ImageSpaceLook::default(),
        }
    }

    /// Resolves the full sky look for a game hour from the cell weather.
    ///
    /// Uses the cell's entry-spawn position to pick a region weather override.
    #[must_use]
    pub(crate) fn for_cell(world: &World, cell: CellHandle, hour: f32) -> Option<Self> {
        let position = world
            .entry_spawn(cell)
            .map(|spawn| [spawn.transform.position.x, spawn.transform.position.y]);

        Self::for_cell_at(world, cell, position, hour)
    }

    /// Resolves the sky look for a world position and game hour.
    ///
    /// Uses the zero weighted roll for the containing region and climate. The
    /// runtime uses [`Self::for_cell_frame`] with the session's persistent
    /// weather state instead.
    #[must_use]
    pub(crate) fn for_cell_at(
        world: &World,
        cell: CellHandle,
        position: Option<[f32; 2]>,
        hour: f32,
    ) -> Option<Self> {
        let cell_data = world.cell(cell)?;
        let frame = if let Some(worldspace) = cell_data.worldspace() {
            let climate_id = world.worldspace_data(worldspace)?.climate?;
            let climate_form = world.form(climate_id)?;
            let current = match position {
                Some([x, y]) => world.weather_form_at(climate_form, worldspace, x, y),
                None => {
                    let climate = world.climate_data(climate_form)?;
                    world.weighted_weather(&climate.weathers, 0)
                }
            }?;

            WeatherFrame {
                current: Some(current),
                previous: None,
                percent: 1.0,
                flash: 0.0,
            }
        } else {
            WeatherFrame::default()
        };

        Self::for_cell_frame(world, cell, hour, frame)
    }

    /// Resolves the sky look from an explicit current and previous weather pair.
    #[must_use]
    pub(crate) fn for_cell_frame(
        world: &World,
        cell: CellHandle,
        hour: f32,
        frame: WeatherFrame,
    ) -> Option<Self> {
        let cell_data = world.cell(cell)?;
        let Some(worldspace) = cell_data.worldspace() else {
            let lighting = cell_data.lighting();

            return Some(Self {
                sky: Sky::interior(lighting),
                clouds: std::array::from_fn(|_| CloudLayer::default()),
                interior: true,
                fog: Some(InteriorFog::from_lighting(lighting).into()),
                sun_look: SunLook::interior(lighting),
                image_space: crate::image_space::ImageSpaceLook::default(),
            });
        };
        let climate_id = world.worldspace_data(worldspace)?.climate?;
        let climate_form = world.form(climate_id)?;
        let climate_data = world.climate_data(climate_form)?;
        let weather = world.weather_data(frame.current?)?;
        let previous = frame.previous.and_then(|form| world.weather_data(form));
        let percent = if previous.is_some() {
            frame.percent.clamp(0.0, 1.0)
        } else {
            1.0
        };
        let timing = Timing::from_climate(climate_data);
        let extension = world
            .game_setting_float("fDaytimeColorExtension")
            .unwrap_or(DAYTIME_EXTENSION);
        let (first, second, weight) = timing.blend_with_extension(hour, extension);
        let flash = if previous.is_none() {
            frame.flash.clamp(0.0, 1.0)
        } else {
            0.0
        };
        let (flash_ambient, flash_directional) = if flash > 0.0 {
            (
                world
                    .game_setting_float("fWeatherFlashAmbient")
                    .unwrap_or(DEFAULT_FLASH_AMBIENT),
                world
                    .game_setting_float("fWeatherFlashDirectional")
                    .unwrap_or(DEFAULT_FLASH_DIRECTIONAL),
            )
        } else {
            (0.0, 0.0)
        };
        let limits = [
            weather.scaled_data(12, 1.0, 0.0),
            weather.scaled_data(13, 1.0, 0.0),
            weather.scaled_data(14, 1.0, 0.0),
        ];
        let mut clouds = std::array::from_fn(|index| {
            cloud_layer(weather, previous, percent, index, first, second, weight)
        });
        let sun_color = finish_color(
            blend_pair(
                weather.sun,
                previous.map(|weather| weather.sun),
                first,
                second,
                weight,
                percent,
            ),
            0.0,
            limits,
        );
        clouds[0].color = finish_color(clouds[0].color, flash, limits);

        let sun_look = SunLook::resolve(
            world,
            climate_data,
            WeatherMix {
                current: weather,
                previous,
                percent,
            },
            timing,
            hour,
            sun_color,
        );
        let fog_color = finish_color(
            blend_pair(
                weather.fog,
                previous.map(|weather| weather.fog),
                first,
                second,
                weight,
                percent,
            ),
            0.0,
            limits,
        );
        let fog = ExteriorFog::resolve(
            weather, previous, percent, hour, timing, extension, fog_color,
        );
        let image_space = crate::image_space::resolve_for(
            world, weather, previous, percent, hour, timing, extension,
        );

        Some(Self {
            sky: Sky {
                upper: finish_color(
                    blend_pair(
                        weather.sky_upper,
                        previous.map(|weather| weather.sky_upper),
                        first,
                        second,
                        weight,
                        percent,
                    ),
                    0.0,
                    limits,
                ),
                horizon: finish_color(
                    blend_pair(
                        weather.horizon,
                        previous.map(|weather| weather.horizon),
                        first,
                        second,
                        weight,
                        percent,
                    ),
                    0.0,
                    limits,
                ),
                lower: finish_color(
                    blend_pair(
                        weather.sky_lower,
                        previous.map(|weather| weather.sky_lower),
                        first,
                        second,
                        weight,
                        percent,
                    ),
                    0.0,
                    limits,
                ),
                fog: fog_color,
                ambient: finish_color(
                    blend_pair(
                        weather.ambient,
                        previous.map(|weather| weather.ambient),
                        first,
                        second,
                        weight,
                        percent,
                    ),
                    flash * flash_ambient,
                    limits,
                ),
                sunlight: finish_color(
                    blend_pair(
                        weather.sunlight,
                        previous.map(|weather| weather.sunlight),
                        first,
                        second,
                        weight,
                        percent,
                    ),
                    flash * flash_directional,
                    limits,
                ),
            },
            clouds,
            interior: false,
            fog: Some(fog.into()),
            sun_look,
            image_space,
        })
    }
}

impl Sky {
    /// Resolves the sky for a game hour from the cell worldspace weather.
    ///
    /// Interior cells always resolve from their lighting. Exteriors return
    /// `None` when the worldspace data, climate form, active weather or climate
    /// record is missing.
    #[must_use]
    pub fn for_cell(world: &World, cell: CellHandle, hour: f32) -> Option<Self> {
        SkyLook::for_cell(world, cell, hour).map(|look| look.sky)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sky_color::{DAY, HIGH_NOON, NIGHT, SUNRISE, SUNSET};
    use openfnv_data::{Weather, WeatherColor};

    #[test]
    fn neutral_colours_are_linear() {
        let sky = Sky::neutral();

        assert!(sky.upper[2] > sky.upper[0]);
        assert!(sky.horizon[0] > sky.upper[0]);
        assert!(sky.lower[0] < sky.horizon[0]);
    }

    #[test]
    fn dawn_blends_night_into_day() {
        let timing = Timing {
            sunrise_begin: 6.0,
            sunrise_end: 8.0,
            sunset_begin: 18.0,
            sunset_end: 20.0,
        };

        let (first, second, weight) = timing.blend(5.6);

        assert_eq!((first, second), (SUNRISE, NIGHT));
        assert!(weight > 0.0 && weight < 0.2, "{weight}");

        let (first, second, weight) = timing.blend(7.0);

        assert_eq!((first, second), (SUNRISE, DAY));
        assert!((weight - 0.8).abs() < 0.01, "{weight}");
    }

    #[test]
    fn day_and_night_slots_follow_noon_and_sunset() {
        let timing = Timing {
            sunrise_begin: 6.0,
            sunrise_end: 8.0,
            sunset_begin: 18.0,
            sunset_end: 20.0,
        };

        assert_eq!(timing.blend(12.0), (HIGH_NOON, DAY, 1.0));
        assert_eq!(timing.blend(15.0), (DAY, HIGH_NOON, 0.5));

        let (first, second, weight) = timing.blend(18.5);

        assert_eq!((first, second), (SUNSET, DAY));
        assert!((weight - 0.4).abs() < 0.01, "{weight}");

        assert_eq!(timing.blend(22.0), (NIGHT, NIGHT, 1.0));
    }

    #[test]
    fn atmosphere_masks_select_weather_colours() {
        let sky = Sky {
            upper: [0.1, 0.2, 0.3],
            horizon: [0.4, 0.5, 0.6],
            lower: [0.7, 0.8, 0.9],
            fog: [0.0; 3],
            ambient: [0.0; 3],
            sunlight: [0.0; 3],
        };

        assert_eq!(sky.dome_color([1.0, 0.0, 0.0, 0.5]), [0.7, 0.8, 0.9, 0.5]);
        assert_eq!(sky.dome_color([0.0, 1.0, 0.0, 0.75]), [0.4, 0.5, 0.6, 0.75]);
        assert_eq!(sky.dome_color([0.0, 0.0, 1.0, 1.0]), [0.1, 0.2, 0.3, 1.0]);

        let mixed = sky.dome_color([0.25, 0.25, 0.5, 1.0]);

        for (value, expected) in mixed[..3].iter().zip([0.325, 0.425, 0.525]) {
            assert!((value - expected).abs() < 1e-6, "{value}");
        }
    }

    #[test]
    fn cloud_layers_wrap_and_scale_with_wind() {
        let mut weather = Weather {
            cloud_layer_count: 3,
            cloud_layer_speeds: [255, 128, 0, 255],
            weather_data: [255, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
            ..Weather::default()
        };
        weather.cloud_colors[0].values[DAY] = WeatherColor {
            red: 255,
            green: 0,
            blue: 0,
            alpha: 0,
        };
        weather.cloud_colors[3].values[DAY] = WeatherColor {
            red: 0,
            green: 255,
            blue: 0,
            alpha: 0,
        };
        weather.cloud_textures[3] = Some("sky\\lower.dds".to_string());

        let first = cloud_layer(&weather, None, 1.0, 0, DAY, DAY, 1.0);
        let third = cloud_layer(&weather, None, 1.0, 3, DAY, DAY, 1.0);

        assert_eq!(first.color, [1.0, 0.0, 0.0]);
        assert!((first.speed - 0.1).abs() < 1e-6, "{}", first.speed);
        assert_eq!(third.color, [1.0, 0.0, 0.0]);
        assert!((third.speed - 0.1).abs() < 1e-6, "{}", third.speed);
        assert_eq!(third.texture.as_deref(), Some("sky\\lower.dds"));

        let half_wind = Weather {
            weather_data: [128, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
            ..weather
        };
        let slow = cloud_layer(&half_wind, None, 1.0, 1, DAY, DAY, 1.0);

        assert!((slow.speed - 0.1 * 128.0 / 255.0 * 128.0 / 255.0).abs() < 1e-6);
    }

    #[test]
    fn weather_colours_stay_normalized_bytes() {
        let value = WeatherColor {
            red: 255,
            green: 128,
            blue: 0,
            alpha: 0,
        };

        assert!((color(value)[0] - 1.0).abs() < 1e-6);
        assert!((color(value)[1] - 128.0 / 255.0).abs() < 1e-6);
        assert!(color(value)[2].abs() < 1e-6);
    }
}
