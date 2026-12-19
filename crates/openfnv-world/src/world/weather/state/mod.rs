//! Persistent weather selection and transition state.

use std::collections::HashMap;

use openfnv_core::{FormId, GameTime, Seconds};
use openfnv_data::Climate;

use crate::cell::CellHandle;
use crate::form::FormHandle;
use crate::world::World;

mod enter;
mod fade;

/// Fallback weather form when a climate weather list has no positive roll.
const DEFAULT_WEATHER_ID: u32 = 0x0000_015e;

/// Fallback climate form when no worldspace or cell climate is loaded.
const DEFAULT_CLIMATE_ID: u32 = 0x0000_015f;

/// Engine default for `fWeatherTransMax` when the setting is absent.
const DEFAULT_TRANS_MAX: f32 = 0.25;

/// Engine default for `fWeatherTransMin` when the setting is absent.
const DEFAULT_TRANS_MIN: f32 = 0.01;

/// Engine default for `fWeatherTransAccel` when the setting is absent.
const DEFAULT_TRANS_ACCEL: f32 = 4.0;

/// Where the sky weather runs: outdoors or an interior behaving like one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SkyMode {
    /// Exterior worldspace; the player's weather region counts.
    Exterior,

    /// Interior cell with `DATA` flag `0x80`; region weather is ignored.
    InteriorSky,
}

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

/// Saved weather selection, transition and random roll state.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct WeatherSnapshot {
    /// Active climate form.
    pub climate: Option<FormId>,

    /// Weighted default weather form.
    pub default_weather: Option<FormId>,

    /// Active weather region form.
    pub region: Option<FormId>,

    /// Forced override weather form.
    pub override_weather: Option<FormId>,

    /// Current weather form.
    pub current: Option<FormId>,

    /// Previous weather form during a transition.
    pub previous: Option<FormId>,

    /// Game hour when the current weather or refresh started.
    pub last_update: f32,

    /// Share of the current weather.
    pub percent: f32,

    /// Accelerated fade share during a script transition.
    pub sped_up: Option<f32>,

    /// Whether the next update must reroll climate and region weather.
    pub reroll: bool,

    /// Deterministic roll seed state.
    pub random: u32,

    /// Lightning flash strength.
    pub flash: f32,
}

/// Persistent climate, region and forced weather selection state.
///
/// Mirrors the retail sky state: a climate-wide default chosen by weight, a
/// region weather chosen on entering a cell, an optional forced override and
/// the current/previous transition percentage.
#[derive(Debug, Clone)]
pub struct WeatherState {
    /// Climate the state currently follows.
    climate: Option<FormHandle>,

    /// Weighted climate weather selected at the last refresh.
    default_weather: Option<FormHandle>,

    /// Weather region selected when the player entered the current cell.
    region: Option<FormHandle>,

    /// Weighted weather for every region at the last refresh.
    region_weathers: HashMap<FormHandle, FormHandle>,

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

    /// Fade share when a script accelerated an active transition.
    sped_up: Option<f32>,

    /// Whether the next update must reroll the climate and region lists.
    reroll: bool,

    /// Cell whose region list was last entered.
    entered_cell: Option<CellHandle>,

    /// Worldspace whose geometric region was last selected without a cell.
    entered_worldspace: Option<FormHandle>,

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
            region: None,
            region_weathers: HashMap::new(),
            override_weather: None,
            current: None,
            previous: None,
            last_update: 0.0,
            percent: 1.0,
            sped_up: None,
            reroll: false,
            entered_cell: None,
            entered_worldspace: None,
            random: seed,
            flash: 0.0,
        }
    }

    /// Captures weather selection and transition state as FormIDs.
    #[must_use]
    pub fn snapshot(&self, world: &World) -> WeatherSnapshot {
        let id = |handle: Option<FormHandle>| {
            handle.and_then(|handle| world.form_data(handle).map(|form| form.id()))
        };

        WeatherSnapshot {
            climate: id(self.climate),
            default_weather: id(self.default_weather),
            region: id(self.region),
            override_weather: id(self.override_weather),
            current: id(self.current),
            previous: id(self.previous),
            last_update: self.last_update,
            percent: self.percent,
            sped_up: self.sped_up,
            reroll: self.reroll,
            random: self.random,
            flash: self.flash,
        }
    }

    /// Restores weather selection and transition state from a snapshot.
    pub fn restore(&mut self, world: &World, snapshot: &WeatherSnapshot) {
        let handle = |id: Option<FormId>| id.and_then(|id| world.form(id));

        self.climate = handle(snapshot.climate);
        self.default_weather = handle(snapshot.default_weather);
        self.region = handle(snapshot.region);
        self.override_weather = handle(snapshot.override_weather);
        self.current = handle(snapshot.current);
        self.previous = handle(snapshot.previous);
        self.last_update = snapshot.last_update;
        self.percent = snapshot.percent;
        self.sped_up = snapshot.sped_up;
        self.reroll = snapshot.reroll;
        self.random = snapshot.random;
        self.flash = snapshot.flash;
        self.entered_cell = None;
        self.entered_worldspace = None;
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

    /// Returns the active climate form, when selected.
    #[must_use]
    pub const fn climate(&self) -> Option<FormHandle> {
        self.climate
    }

    /// Returns the active weather region, when selected.
    #[must_use]
    pub const fn region(&self) -> Option<FormHandle> {
        self.region
    }

    /// Returns the forced override weather, when one is set.
    #[must_use]
    pub const fn override_weather(&self) -> Option<FormHandle> {
        self.override_weather
    }

    /// Forces one weather immediately, clearing any transition and region.
    ///
    /// `override_mode` keeps the weather pinned until released. With
    /// `override_mode` false the weather becomes the climate pick instead.
    pub fn force_weather(
        &mut self,
        world: &World,
        weather: FormHandle,
        override_mode: bool,
        hour: GameTime,
    ) {
        let hour = hour.hours();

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
        self.sped_up = None;
        self.reroll = false;
        self.last_update = hour;
        self.percent = 1.0;
        self.region = None;
    }

    /// Forces one weather immediately; alias for [`Self::force_weather`].
    pub fn force(
        &mut self,
        world: &World,
        weather: FormHandle,
        override_mode: bool,
        hour: GameTime,
    ) {
        self.force_weather(world, weather, override_mode, hour);
    }

    /// Sets the next target weather without the immediate force.
    ///
    /// With no current weather this behaves like force. Setting a target
    /// during a transition accelerates the running fade by
    /// `fWeatherTransAccel + 1` from its current share.
    pub fn set_weather(
        &mut self,
        world: &World,
        target: FormHandle,
        override_others: bool,
        hour: GameTime,
    ) {
        if world.weather_data(target).is_none() {
            return;
        }

        if self.current.is_none() {
            self.force_weather(world, target, override_others, hour);

            return;
        }

        if override_others {
            self.override_weather = Some(target);
        } else {
            self.default_weather = Some(target);
            self.region = None;
        }

        if self.previous.is_some() && self.sped_up.is_none() {
            self.sped_up = Some(self.percent);
        }
    }

    /// Sets the next target weather; alias for [`Self::set_weather`].
    pub fn set(&mut self, world: &World, weather: FormHandle, override_mode: bool, hour: GameTime) {
        self.set_weather(world, weather, override_mode, hour);
    }

    /// Clears a forced override and lets weather selection resume.
    pub fn clear_override(&mut self) {
        let _ = self.release_override();
    }

    /// Releases the forced override, returning whether one was set.
    pub fn release_override(&mut self) -> bool {
        self.override_weather.take().is_some()
    }

    /// Starts a lightning flash with the given strength.
    pub fn trigger_flash(&mut self, strength: f32) {
        self.flash = strength.clamp(0.0, 1.0);
    }

    /// Fades the lightning flash over `duration` real seconds.
    pub fn decay_flash(&mut self, seconds: Seconds, duration: Seconds) {
        let seconds = seconds.value();
        let duration = duration.value();

        if self.flash <= 0.0 {
            return;
        }

        if duration <= f32::EPSILON {
            self.flash = 0.0;
        } else {
            self.flash = (self.flash - seconds / duration).max(0.0);
        }
    }

    /// Advances weather selection for the displayed sky mode and hour.
    pub fn update_mode(&mut self, world: &World, mode: SkyMode, hour: GameTime) {
        let hour = hour.hours();
        let climate_form = self
            .climate
            .or_else(|| world.form(openfnv_core::FormId::from_raw(DEFAULT_CLIMATE_ID)));

        if self.climate.is_none() && climate_form.is_some() {
            self.climate = climate_form;
            self.reroll = true;
        }

        let Some(climate_data) = climate_form.and_then(|form| world.climate_data(form)) else {
            self.current = None;
            self.previous = None;
            self.percent = 0.0;

            return;
        };
        let fading = self.previous.is_some();
        let volatility = climate_data.timing.map_or(0, |timing| timing.volatility);
        let interval = 1.0 + f32::from(255 - volatility) * 22.0 / 255.0;
        let due = wrapped_hours(hour, self.last_update) > interval && !fading;

        if self.reroll || self.default_weather.is_none() || due {
            self.refresh(world, climate_data);
        }

        let regional = if mode == SkyMode::Exterior {
            self.region
                .and_then(|region| self.region_weathers.get(&region).copied())
        } else {
            None
        };
        let target = self.override_weather.or(regional).or(self.default_weather);

        if let Some(target) = target
            && Some(target) != self.current
            && !fading
        {
            self.previous = self.current;
            self.current = Some(target);
            self.last_update = hour;
            self.sped_up = None;
        }

        self.advance_fade(world, hour);
        self.reroll = false;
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

            if let Some(selected) = world.weighted_weather(&region.weathers, roll) {
                self.region_weathers.insert(handle, selected);
            }
        }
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
