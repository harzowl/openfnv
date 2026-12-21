//! Weather-derived sky colours and the gradient pass.

pub(crate) mod atmosphere;
pub(crate) mod celestial;
pub(crate) mod clouds;
pub(crate) mod dome;

use crate::sky::atmosphere::color::CloudLayer;
use crate::sky::atmosphere::color::CloudLayerSet;
use openfnv_core::{GameTime, Position, Rgb};
use openfnv_world::{CellHandle, WeatherFrame, World};

pub use crate::sky::atmosphere::color::Sky;
pub(crate) use crate::sky::atmosphere::color::color;
use crate::sky::atmosphere::color::{
    DAYTIME_EXTENSION, DEFAULT_FLASH_AMBIENT, DEFAULT_FLASH_DIRECTIONAL, blend_pair, finish_color,
};
pub(crate) use atmosphere::frame::{SkyLookFrame, resolve_sky_look};

use crate::sky::atmosphere::exterior_fog::ExteriorFog;
use crate::sky::atmosphere::fog::FogValues;
use crate::sky::atmosphere::interior::InteriorFog;
use crate::sky::celestial::sun::{BlendShare, SunLook, Timing, WeatherMix};

/// Cell presentation mode selected by the active sky look.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct SkyCellMode {
    /// Whether the cell is interior and should hide the sky dome.
    pub interior: bool,

    /// Whether weather precipitation runs in this cell's sky mode.
    ///
    /// Ordinary interiors hide precipitation; exteriors and fake-exterior
    /// interiors flagged `0x80` keep it running.
    pub precipitation_visible: bool,
}

impl SkyCellMode {
    /// Builds a cell mode from its interior and precipitation flags.
    #[must_use]
    pub(crate) const fn new(interior: bool, precipitation_visible: bool) -> Self {
        Self {
            interior,
            precipitation_visible,
        }
    }
}

/// Full sky look for the dome and clouds.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct SkyLook {
    /// Blended lighting and atmosphere colours.
    pub sky: Sky,

    /// Cloud layers in NIF order.
    pub clouds: CloudLayerSet,

    /// Interior and precipitation presentation mode.
    pub mode: SkyCellMode,

    /// Blended distance fog, from `XCLL` indoors or weather `FNAM` outdoors.
    pub fog: Option<FogValues>,

    /// Directional light, sun billboard and climate texture inputs.
    pub sun_look: SunLook,

    /// Weighted per-slot weather tint and fade.
    pub image_space: crate::image_space::ImageSpaceLook,

    /// Climate star layer fade, tint, rotation and model.
    pub stars_look: crate::sky::celestial::stars::StarsLook,

    /// Climate moon positions, phases, visibility and textures.
    pub moons_look: crate::sky::celestial::moons::MoonsLook,
}

impl SkyLook {
    /// Returns the outdoor directional sunlight after the image-space dimmer.
    #[must_use]
    pub(crate) fn sunlight(&self) -> Rgb {
        let dimmer = if self.mode.interior {
            1.0
        } else {
            self.image_space.lighting.sunlight_dimmer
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
            mode: SkyCellMode::new(false, false),
            fog: None,
            sun_look: SunLook::neutral(),
            image_space: crate::image_space::ImageSpaceLook::default(),
            stars_look: crate::sky::celestial::stars::StarsLook::default(),
            moons_look: crate::sky::celestial::moons::MoonsLook::default(),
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
                mode: SkyCellMode::new(true, cell_data.data().named.flags & 0x80 != 0),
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
        let blend = timing.blend_with_extension(hour, extension);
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
        let limits = weather.packed.lightning_color();
        let cloud_layer_at =
            |index: usize| CloudLayer::from_weather(weather, previous, percent, index, blend);
        let mut clouds = CloudLayerSet {
            first_layer: cloud_layer_at(0),
            second_layer: cloud_layer_at(1),
            third_layer: cloud_layer_at(2),
            fourth_layer: cloud_layer_at(3),
        };
        let sun_color = finish_color(
            blend_pair(
                weather.sky.sun,
                previous.map(|weather| weather.sky.sun),
                blend,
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
                percent: BlendShare::new(percent),
            },
            timing,
            hour,
            sun_color,
        );
        let fog_color = finish_color(
            blend_pair(
                weather.sky.fog,
                previous.map(|weather| weather.sky.fog),
                blend,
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
                timing,
                window: crate::image_space::SlotWindow::new(hour, extension),
            },
        );
        let stars_color = finish_color(
            blend_pair(
                weather.sky.stars,
                previous.map(|weather| weather.sky.stars),
                blend,
                percent,
            ),
            0.0,
            limits,
        );
        let stars_look = crate::sky::celestial::stars::StarsLook::resolve(
            world,
            climate_data,
            stars_color,
            hour,
            days_passed,
            timing,
            extension,
        );
        let moons_look = crate::sky::celestial::moons::MoonsLook::resolve(
            world,
            climate_data,
            hour,
            days_passed,
            stars_look.alpha.value(),
        );

        Some(Self {
            sky: Sky {
                upper: finish_color(
                    blend_pair(
                        weather.sky.sky_upper,
                        previous.map(|weather| weather.sky.sky_upper),
                        blend,
                        percent,
                    ),
                    0.0,
                    limits,
                ),
                horizon: finish_color(
                    blend_pair(
                        weather.sky.horizon,
                        previous.map(|weather| weather.sky.horizon),
                        blend,
                        percent,
                    ),
                    0.0,
                    limits,
                ),
                lower: finish_color(
                    blend_pair(
                        weather.sky.sky_lower,
                        previous.map(|weather| weather.sky.sky_lower),
                        blend,
                        percent,
                    ),
                    0.0,
                    limits,
                ),
                fog: fog_color,
                ambient: finish_color(
                    blend_pair(
                        weather.sky.ambient,
                        previous.map(|weather| weather.sky.ambient),
                        blend,
                        percent,
                    ),
                    flash * flash_ambient,
                    limits,
                ),
                sunlight: finish_color(
                    blend_pair(
                        weather.sky.sunlight,
                        previous.map(|weather| weather.sky.sunlight),
                        blend,
                        percent,
                    ),
                    flash * flash_directional,
                    limits,
                ),
                stars: stars_color,
            },
            clouds,
            mode: SkyCellMode::new(false, true),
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
