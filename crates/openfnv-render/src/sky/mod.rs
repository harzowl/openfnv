//! Weather-derived sky colours and the gradient pass.

pub(crate) mod atmosphere;
pub(crate) mod billboard;
pub(crate) mod celestial;
pub(crate) mod cloud;
pub(crate) mod cloud_dome;
pub(crate) mod color;
pub(crate) mod dome;
pub(crate) mod exterior_fog;
pub(crate) mod frame;
pub(crate) mod interior;
pub(crate) mod material;
pub(crate) mod moons;
pub(crate) mod moons_render;
pub(crate) mod occlusion;
pub(crate) mod stars;
pub(crate) mod sun;

use crate::sky::color::CloudLayerSet;
use openfnv_core::{GameTime, Position, Rgb};
use openfnv_world::{CellHandle, WeatherFrame, World};

pub use crate::sky::color::Sky;
pub(crate) use crate::sky::color::color;
use crate::sky::color::{
    DAYTIME_EXTENSION, DEFAULT_FLASH_AMBIENT, DEFAULT_FLASH_DIRECTIONAL, blend_pair, cloud_layer,
    finish_color,
};
pub(crate) use frame::{SkyLookFrame, resolve_sky_look};

use crate::sky::exterior_fog::{ExteriorFog, FogValues};
use crate::sky::interior::InteriorFog;
use crate::sky::sun::{SunLook, Timing, WeatherMix};

/// Full sky look for the dome and clouds.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct SkyLook {
    /// Blended lighting and atmosphere colours.
    pub sky: Sky,

    /// Cloud layers in NIF order.
    pub clouds: CloudLayerSet,

    /// Whether the cell is interior and should hide the sky dome.
    pub interior: bool,

    /// Whether weather precipitation runs in this cell's sky mode.
    ///
    /// Ordinary interiors hide precipitation; exteriors and fake-exterior
    /// interiors flagged `0x80` keep it running.
    pub precipitation_visible: bool,

    /// Blended distance fog, from `XCLL` indoors or weather `FNAM` outdoors.
    pub fog: Option<FogValues>,

    /// Directional light, sun billboard and climate texture inputs.
    pub sun_look: SunLook,

    /// Weighted per-slot weather tint and fade.
    pub image_space: crate::image_space::ImageSpaceLook,

    /// Climate star layer fade, tint, rotation and model.
    pub stars_look: crate::sky::stars::StarsLook,

    /// Climate moon positions, phases, visibility and textures.
    pub moons_look: crate::sky::moons::MoonsLook,
}

impl SkyLook {
    /// Returns the outdoor directional sunlight after the image-space dimmer.
    #[must_use]
    pub(crate) fn sunlight(&self) -> Rgb {
        let dimmer = if self.interior {
            1.0
        } else {
            self.image_space.sunlight_dimmer
        };

        Rgb::new(
            self.sky.sunlight.red * dimmer,
            self.sky.sunlight.green * dimmer,
            self.sky.sunlight.blue * dimmer,
        )
    }

    /// Returns the neutral look when no weather resolves.
    #[must_use]
    pub(crate) fn neutral() -> Self {
        Self {
            sky: Sky::neutral(),
            clouds: CloudLayerSet::default(),
            interior: false,
            precipitation_visible: false,
            fog: None,
            sun_look: SunLook::neutral(),
            image_space: crate::image_space::ImageSpaceLook::default(),
            stars_look: crate::sky::stars::StarsLook::default(),
            moons_look: crate::sky::moons::MoonsLook::default(),
        }
    }

    /// Resolves the full sky look for a game hour from the cell weather.
    ///
    /// Uses the cell's entry-spawn position to pick a region weather override.
    #[must_use]
    pub(crate) fn for_cell(world: &World, cell: CellHandle, hour: f32) -> Option<Self> {
        let position = world
            .entry_spawn(cell)
            .map(|spawn| spawn.transform.position);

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
        position: Option<Position>,
        hour: f32,
    ) -> Option<Self> {
        let cell_data = world.cell(cell)?;
        let frame = if let Some(worldspace) = cell_data.worldspace() {
            let climate_id = world.worldspace_data(worldspace)?.climate?;
            let climate_form = world.form(climate_id)?;
            let current = match position {
                Some(point) => world.weather_form_at_cell(cell, climate_form, worldspace, point),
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

    /// Resolves the sky look from an explicit weather pair on the first day.
    #[must_use]
    pub(crate) fn for_cell_frame(
        world: &World,
        cell: CellHandle,
        hour: f32,
        frame: WeatherFrame,
    ) -> Option<Self> {
        Self::for_cell_frame_at(world, cell, hour, 0, frame)
    }

    /// Resolves the sky look from an explicit weather pair and days passed.
    #[must_use]
    pub(crate) fn for_cell_frame_at(
        world: &World,
        cell: CellHandle,
        hour: f32,
        days_passed: u32,
        frame: WeatherFrame,
    ) -> Option<Self> {
        let cell_data = world.cell(cell)?;
        let Some(worldspace) = cell_data.worldspace() else {
            let lighting = cell_data.lighting();

            return Some(Self {
                sky: Sky::interior(lighting),
                clouds: CloudLayerSet::default(),
                interior: true,
                precipitation_visible: cell_data.data().named.flags & 0x80 != 0,
                fog: Some(InteriorFog::from_lighting(lighting).into()),
                sun_look: SunLook::interior(lighting),
                image_space: crate::image_space::ImageSpaceLook::for_cell_base(world, cell),
                ..Self::neutral()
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
        let limits = weather.weather_data.lightning_color();
        let cloud_layer_at =
            |index: usize| cloud_layer(weather, previous, percent, index, first, second, weight);
        let mut clouds = CloudLayerSet {
            first_layer: cloud_layer_at(0),
            second_layer: cloud_layer_at(1),
            third_layer: cloud_layer_at(2),
            fourth_layer: cloud_layer_at(3),
        };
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
        clouds.first_layer.color = finish_color(clouds.first_layer.color, flash, limits);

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
        let image_space = crate::image_space::ImageSpaceLook::resolve(
            world,
            cell,
            weather,
            previous,
            percent,
            crate::image_space::ImageSpaceTime {
                hour,
                timing,
                extension,
            },
        );
        let stars_color = finish_color(
            blend_pair(
                weather.stars,
                previous.map(|weather| weather.stars),
                first,
                second,
                weight,
                percent,
            ),
            0.0,
            limits,
        );
        let stars_look = crate::sky::stars::StarsLook::resolve(
            world,
            climate_data,
            stars_color,
            hour,
            days_passed,
            timing,
            extension,
        );
        let moons_look = crate::sky::moons::MoonsLook::resolve(
            world,
            climate_data,
            hour,
            days_passed,
            stars_look.alpha,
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
                stars: stars_color,
            },
            clouds,
            interior: false,
            precipitation_visible: true,
            fog: Some(fog.into()),
            sun_look,
            image_space,
            stars_look,
            moons_look,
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
    pub fn for_cell(world: &World, cell: CellHandle, hour: GameTime) -> Option<Self> {
        SkyLook::for_cell(world, cell, hour.hours()).map(|look| look.sky)
    }
}
