//! Weather selection, region overrides and transition state.

pub(crate) mod state;

use openfnv_core::Position;
use openfnv_data::{
    Climate, ClimateWeather, GameSetting, Global, ImageSpace, ImageSpaceModifier, RecordKind,
    Region, Weather,
};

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

    /// Requires an `IMAD` form.
    pub fn set_image_space_modifier(
        &mut self,
        form: FormHandle,
        value: ImageSpaceModifier,
    ) -> Result<()> {
        self.require_kind(form, RecordKind::ImageSpaceModifier)?;
        self.image_space_modifiers.insert(form, value);

        Ok(())
    }

    /// `None` when absent.
    #[must_use]
    pub fn image_space_modifier_data(&self, form: FormHandle) -> Option<&ImageSpaceModifier> {
        self.image_space_modifiers.get(&form)
    }

    /// Requires an `IMGS` form.
    pub fn set_image_space(&mut self, form: FormHandle, value: ImageSpace) -> Result<()> {
        self.require_kind(form, RecordKind::ImageSpace)?;
        self.image_spaces.insert(form, value);

        Ok(())
    }

    /// `None` when absent.
    #[must_use]
    pub fn image_space_data(&self, form: FormHandle) -> Option<&ImageSpace> {
        self.image_spaces.get(&form)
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

    /// Iterates regions with their handles in arena order.
    pub(crate) fn regions(&self) -> impl Iterator<Item = (FormHandle, &Region)> {
        self.forms.iter().filter_map(|(handle, form)| {
            (form.kind() == RecordKind::Region)
                .then(|| self.region_data(handle).map(|region| (handle, region)))
                .flatten()
        })
    }

    /// Returns the first climate weather with a positive weight.
    ///
    /// A weather entry's global replaces its static chance when present.
    /// This is the roll-zero result used when no weighted roll is supplied.
    #[must_use]
    pub fn active_weather(&self, climate: FormHandle) -> Option<&Weather> {
        let climate = self.climate_data(climate)?;
        let handle = self.weighted_weather(&climate.weathers, 0)?;

        self.weather_data(handle)
    }

    /// Returns the region's first weather with a positive weight.
    #[must_use]
    pub fn region_weather(&self, region: &Region) -> Option<&Weather> {
        let handle = self.weighted_weather(&region.weathers, 0)?;

        self.weather_data(handle)
    }

    /// Returns the weather handle for a position, preferring the containing region.
    ///
    /// Uses the zero roll, a static deterministic selection. Runtime weather
    /// selection uses [`crate::WeatherState`].
    #[must_use]
    pub fn weather_form_at(
        &self,
        climate: FormHandle,
        worldspace: FormHandle,
        point: Position,
    ) -> Option<FormHandle> {
        let region = self
            .region_at_handle(worldspace, point)
            .map(|(handle, _)| handle);

        self.weather_form_for_region(region, climate)
    }

    /// Returns the weather form for a position, using the cell's `XCLR`
    /// region list to select the weather region.
    #[must_use]
    pub fn weather_form_at_cell(
        &self,
        cell: crate::CellHandle,
        climate: FormHandle,
        worldspace: FormHandle,
        point: Position,
    ) -> Option<FormHandle> {
        let region = self
            .cell_region_at_handle(cell, worldspace, point)
            .map(|(handle, _)| handle);

        self.weather_form_for_region(region, climate)
    }

    /// Returns the weather for a selected region, falling back to the climate.
    fn weather_form_for_region(
        &self,
        region: Option<FormHandle>,
        climate: FormHandle,
    ) -> Option<FormHandle> {
        if let Some(region) = region
            && let Some(region_data) = self.region_data(region)
            && let Some(weather) = self.weighted_weather(&region_data.weathers, 0)
        {
            return Some(weather);
        }

        let climate = self.climate_data(climate)?;

        self.weighted_weather(&climate.weathers, 0)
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
        point: Position,
    ) -> Option<&Weather> {
        let handle = self.weather_form_at(climate, worldspace, point)?;

        self.weather_data(handle)
    }

    /// Returns the weather for a cell position, selecting among the cell's
    /// `XCLR` regions.
    #[must_use]
    pub fn weather_at_cell(
        &self,
        cell: crate::CellHandle,
        climate: FormHandle,
        worldspace: FormHandle,
        point: Position,
    ) -> Option<&Weather> {
        let handle = self.weather_form_at_cell(cell, climate, worldspace, point)?;

        self.weather_data(handle)
    }

    /// Selects one weather from weighted entries using `roll`.
    ///
    /// A positive chance uses the static weight; a referenced global replaces
    /// it, and zero weight skips the entry. Returns `None` when the total
    /// weight is zero.
    #[must_use]
    pub fn weighted_weather(&self, entries: &[ClimateWeather], roll: u32) -> Option<FormHandle> {
        let weights: Vec<u32> = entries
            .iter()
            .map(|entry| self.entry_weight(entry))
            .collect();
        let total: u32 = weights
            .iter()
            .fold(0u32, |sum, weight| sum.wrapping_add(*weight));

        if total == 0 {
            return None;
        }

        let roll = roll % total;
        let mut upper = u32::MAX;

        for (entry, weight) in entries.iter().zip(weights) {
            if weight == 0 {
                continue;
            }

            upper = upper.wrapping_add(weight);

            if roll <= upper {
                return self.form(entry.weather);
            }
        }

        None
    }

    /// Returns one entry's static or global-backed weight.
    fn entry_weight(&self, entry: &ClimateWeather) -> u32 {
        match entry.global {
            Some(global) => self
                .form(global)
                .and_then(|form| self.global_data(form))
                .map_or(0, |global| float_weight(global.value)),
            None => entry.chance,
        }
    }
}

/// Truncates a positive global value to the engine's unsigned weight.
fn float_weight(value: f32) -> u32 {
    if value.is_finite() && value > 0.0 {
        value as u32
    } else {
        0
    }
}
