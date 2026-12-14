//! Weather, climate and game-global components.

use openfnv_data::{Climate, ClimateWeather, GameSetting, Global, RecordKind, Weather};

use crate::error::Result;
use crate::form::FormHandle;
use crate::world::World;

impl World {
    /// Requires a `WTHR` form.
    pub fn set_weather(&mut self, form: FormHandle, value: Weather) -> Result<()> {
        self.require_kind(form, RecordKind::Weather)?;
        self.weathers.insert(form, value);

        Ok(())
    }

    /// `None` when absent.
    #[must_use]
    pub fn weather_data(&self, form: FormHandle) -> Option<&Weather> {
        self.weathers.get(&form)
    }

    /// Requires a `CLMT` form.
    pub fn set_climate(&mut self, form: FormHandle, value: Climate) -> Result<()> {
        self.require_kind(form, RecordKind::Climate)?;
        self.climates.insert(form, value);

        Ok(())
    }

    /// `None` when absent.
    #[must_use]
    pub fn climate_data(&self, form: FormHandle) -> Option<&Climate> {
        self.climates.get(&form)
    }

    /// Requires a `GLOB` form.
    pub fn set_global(&mut self, form: FormHandle, value: Global) -> Result<()> {
        self.require_kind(form, RecordKind::Global)?;
        self.globals.insert(form, value);

        Ok(())
    }

    /// `None` when absent.
    #[must_use]
    pub fn global_data(&self, form: FormHandle) -> Option<&Global> {
        self.globals.get(&form)
    }

    /// Linear scan by editor ID; `None` when no global has that name.
    #[must_use]
    pub fn global_by_editor_id(&self, editor_id: &str) -> Option<&Global> {
        self.globals
            .values()
            .find(|global| global.editor_id.as_deref() == Some(editor_id))
    }

    /// Requires a `GMST` form.
    pub fn set_game_setting(&mut self, form: FormHandle, value: GameSetting) -> Result<()> {
        self.require_kind(form, RecordKind::GameSetting)?;

        if let Some(editor_id) = &value.editor_id {
            self.game_settings.insert(editor_id.clone(), value);
        }

        Ok(())
    }

    /// Returns a setting by its editor ID, including later plugin overrides.
    #[must_use]
    pub fn game_setting(&self, editor_id: &str) -> Option<&GameSetting> {
        self.game_settings.get(editor_id)
    }

    /// Returns a four-byte float setting by editor ID.
    #[must_use]
    pub fn game_setting_float(&self, editor_id: &str) -> Option<f32> {
        self.game_setting(editor_id)?.float()
    }

    /// Returns a four-byte integer setting by editor ID.
    #[must_use]
    pub fn game_setting_int(&self, editor_id: &str) -> Option<i32> {
        self.game_setting(editor_id)?.int()
    }

    /// Returns the first climate weather with a positive weight.
    ///
    /// A weather entry's global replaces its static chance when present.
    #[must_use]
    pub fn active_weather(&self, climate: FormHandle) -> Option<&Weather> {
        let climate = self.climate_data(climate)?;

        self.weather_from_entries(&climate.weathers)
    }

    /// Returns the region's first weather with a positive weight.
    #[must_use]
    pub fn region_weather(&self, region: &openfnv_data::Region) -> Option<&Weather> {
        self.weather_from_entries(&region.weathers)
    }

    /// Returns the weather for a position, preferring the containing region.
    ///
    /// An empty or zero-weight region weather list falls back to the
    /// climate's weather list.
    #[must_use]
    pub fn weather_at(
        &self,
        climate: FormHandle,
        worldspace: FormHandle,
        x: f32,
        y: f32,
    ) -> Option<&Weather> {
        if let Some(region) = self.region_at(worldspace, x, y)
            && let Some(weather) = self.region_weather(region)
        {
            return Some(weather);
        }

        self.active_weather(climate)
    }

    /// Resolves the first weighted weather entry with positive weight.
    fn weather_from_entries(&self, entries: &[ClimateWeather]) -> Option<&Weather> {
        entries.iter().find_map(|entry| {
            let weight = match entry.global {
                Some(global) => self
                    .form(global)
                    .and_then(|form| self.global_data(form))
                    .map_or(0.0, |global| global.value),
                None => entry.chance as f32,
            };

            if weight <= 0.0 {
                return None;
            }

            self.form(entry.weather)
                .and_then(|form| self.weather_data(form))
        })
    }
}
