//! Persistent weather selection and transition state.

use std::collections::HashMap;

use openfnv_data::Climate;

use crate::cell::CellHandle;
use crate::form::FormHandle;
use crate::world::World;

/// Fallback weather form when a climate weather list has no positive roll.
const DEFAULT_WEATHER_ID: u32 = 0x0000_015e;

/// Engine default for `fWeatherTransMax` when the setting is absent.
const DEFAULT_TRANS_MAX: f32 = 0.25;

/// Engine default for `fWeatherTransMin` when the setting is absent.
const DEFAULT_TRANS_MIN: f32 = 0.01;

/// One resolved current and previous weather pair for rendering.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct WeatherFrame {
    /// Weather being blended into, or `None` before the first selection.
    pub current: Option<FormHandle>,

    /// Weather blending out, or `None` when the transition finished.
    pub previous: Option<FormHandle>,

    /// Share of the current weather, from zero through one.
    pub percent: f32,

    /// Lightning flash strength, from zero through one.
    pub flash: f32,
}

/// Persistent climate, region and forced weather selection state.
///
/// Mirrors the retail sky state: a climate-wide default chosen by weight, a
/// per-region weather chosen from each region's list, an optional forced
/// override, and the current/previous transition percentage.
#[derive(Debug, Clone)]
pub struct WeatherState {
    /// Climate the state currently follows.
    climate: Option<FormHandle>,

    /// Weighted climate weather selected at the last refresh.
    default_weather: Option<FormHandle>,

    /// Cached weighted weather for every region at the last refresh.
    region_weathers: HashMap<FormHandle, Option<FormHandle>>,

    /// Forced override weather, when set.
    override_weather: Option<FormHandle>,

    /// Current weather form.
    current: Option<FormHandle>,

    /// Previous weather form while a transition is active.
    previous: Option<FormHandle>,

    /// Game hour when the current weather or last refresh started.
    last_update: f32,

    /// Share of the current weather.
    percent: f32,

    /// Deterministic roll state used for weighted selection.
    random: u32,

    /// Lightning flash strength, from zero through one.
    flash: f32,
}

impl Default for WeatherState {
    fn default() -> Self {
        Self::new()
    }
}

impl WeatherState {
    /// Starts with no weather selected.
    #[must_use]
    pub fn new() -> Self {
        Self::with_seed(0x1234_5678)
    }

    /// Starts with a chosen roll seed, for deterministic tests.
    #[must_use]
    pub fn with_seed(seed: u32) -> Self {
        Self {
            climate: None,
            default_weather: None,
            region_weathers: HashMap::new(),
            override_weather: None,
            current: None,
            previous: None,
            last_update: 0.0,
            percent: 1.0,
            random: seed,
            flash: 0.0,
        }
    }

    /// Returns the current, previous and transition share.
    #[must_use]
    pub const fn frame(&self) -> WeatherFrame {
        WeatherFrame {
            current: self.current,
            previous: self.previous,
            percent: self.percent,
            flash: self.flash,
        }
    }

    /// Returns the forced override weather, when one is set.
    #[must_use]
    pub const fn override_weather(&self) -> Option<FormHandle> {
        self.override_weather
    }

    /// Forces one weather immediately, clearing any transition.
    ///
    /// `override_mode` keeps the weather pinned against climate and region
    /// selection. With `override_mode` false the weather becomes the climate
    /// default until the next refresh.
    pub fn force_weather(
        &mut self,
        world: &World,
        weather: FormHandle,
        override_mode: bool,
        hour: f32,
    ) {
        if world.weather_data(weather).is_none() {
            return;
        }

        if override_mode {
            self.override_weather = Some(weather);
            self.default_weather = None;
        } else {
            self.default_weather = Some(weather);
            self.override_weather = None;
        }

        self.current = Some(weather);
        self.previous = None;
        self.last_update = hour;
        self.percent = 1.0;
    }

    /// Clears a forced override and lets the next update resolve weather.
    pub fn clear_override(&mut self) {
        self.override_weather = None;
        self.default_weather = None;
    }

    /// Starts a lightning flash with the given strength.
    pub fn trigger_flash(&mut self, strength: f32) {
        self.flash = strength.clamp(0.0, 1.0);
    }

    /// Fades the lightning flash over `duration` real seconds.
    pub fn decay_flash(&mut self, seconds: f32, duration: f32) {
        if self.flash <= 0.0 {
            return;
        }

        if duration <= f32::EPSILON {
            self.flash = 0.0;
        } else {
            self.flash = (self.flash - seconds / duration).max(0.0);
        }
    }

    /// Advances weather selection and transition percentage for one game hour.
    ///
    /// With a cell, `worldspace` and `position` select the weather region from
    /// the cell's `XCLR` list; without one they use the geometric region
    /// lookup. Interiors pass `None` and keep the weather frozen.
    pub fn update(
        &mut self,
        world: &World,
        climate: FormHandle,
        cell: Option<CellHandle>,
        worldspace: Option<FormHandle>,
        position: Option<[f32; 2]>,
        hour: f32,
    ) {
        let Some(climate_data) = world.climate_data(climate) else {
            self.current = None;
            self.previous = None;
            self.percent = 0.0;

            return;
        };
        let mut refresh = false;

        if self.climate != Some(climate) {
            self.climate = Some(climate);
            self.default_weather = None;
            self.region_weathers.clear();
            self.override_weather = None;
            self.current = None;
            self.previous = None;
            self.last_update = hour;
            self.percent = 1.0;
            refresh = true;
        }

        let elapsed = wrapped_hours(hour, self.last_update);
        let volatility = climate_data.timing.map_or(0, |timing| timing.volatility);
        let interval = 1.0 + f32::from(255 - volatility) * 22.0 / 255.0;

        if refresh
            || self.default_weather.is_none()
            || (elapsed > interval && self.previous.is_none())
        {
            self.refresh(world, climate_data);
        }

        let target = if let Some(forced) = self.override_weather {
            Some(forced)
        } else {
            self.region_target(world, cell, worldspace, position)
                .or(self.default_weather)
        };

        if let Some(target) = target
            && Some(target) != self.current
            && self.previous.is_none()
        {
            self.previous = self.current;
            self.current = Some(target);
            self.last_update = hour;
        }

        let Some(current) = self.current else {
            self.previous = None;
            self.percent = 0.0;

            return;
        };

        if self.previous.is_none() {
            self.percent = 1.0;

            return;
        }

        let duration = world
            .weather_data(current)
            .map_or(DEFAULT_TRANS_MIN, |weather| {
                weather.scaled_data(
                    3,
                    world
                        .game_setting_float("fWeatherTransMax")
                        .unwrap_or(DEFAULT_TRANS_MAX),
                    world
                        .game_setting_float("fWeatherTransMin")
                        .unwrap_or(DEFAULT_TRANS_MIN),
                )
            });
        let elapsed = wrapped_hours(hour, self.last_update);
        let percent = if duration > f32::EPSILON {
            elapsed / duration
        } else {
            f32::INFINITY
        };
        self.percent = percent;

        if self.percent > 1.0 {
            self.previous = None;
            self.percent = 1.0;
        }
    }

    /// Rolls the climate default and every region weather list.
    fn refresh(&mut self, world: &World, climate_data: &Climate) {
        let roll = self.next_random();

        self.default_weather = world
            .weighted_weather(&climate_data.weathers, roll)
            .or_else(|| world.form(openfnv_core::FormId::from_raw(DEFAULT_WEATHER_ID)))
            .filter(|form| world.weather_data(*form).is_some());

        self.region_weathers.clear();

        for (handle, region) in world.regions() {
            if region.weathers.is_empty() {
                continue;
            }

            let roll = self.next_random();
            let selected = world.weighted_weather(&region.weathers, roll);

            self.region_weathers.insert(handle, selected);
        }
    }

    /// Returns the selected region's cached weather when present.
    fn region_target(
        &self,
        world: &World,
        cell: Option<CellHandle>,
        worldspace: Option<FormHandle>,
        position: Option<[f32; 2]>,
    ) -> Option<FormHandle> {
        let [x, y] = position?;
        let (region, _) = match cell {
            Some(cell) => world.cell_region_at_handle(cell, worldspace?, x, y)?,
            None => world.region_at_handle(worldspace?, x, y)?,
        };

        self.region_weathers.get(&region).copied().flatten()
    }

    /// Advances the deterministic random roll.
    fn next_random(&mut self) -> u32 {
        self.random = self
            .random
            .wrapping_mul(1_664_525)
            .wrapping_add(1_013_904_223);

        self.random
    }
}

/// Returns elapsed game hours across a wrapped 24-hour day.
fn wrapped_hours(hour: f32, since: f32) -> f32 {
    hour + if hour < since { 24.0 } else { 0.0 } - since
}
