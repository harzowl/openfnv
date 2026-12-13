//! Weather, climate and game-global components.

use openfnv_data::{Climate, Global, RecordKind, Weather};

use crate::error::Result;
use crate::form::FormHandle;
use crate::world::World;

impl World {
    /// Sets a weather component.
    pub fn set_weather(&mut self, form: FormHandle, value: Weather) -> Result<()> {
        self.require_kind(form, RecordKind::Weather)?;
        self.weathers.insert(form, value);

        Ok(())
    }

    /// Returns a weather component.
    #[must_use]
    pub fn weather_data(&self, form: FormHandle) -> Option<&Weather> {
        self.weathers.get(&form)
    }

    /// Sets a climate component.
    pub fn set_climate(&mut self, form: FormHandle, value: Climate) -> Result<()> {
        self.require_kind(form, RecordKind::Climate)?;
        self.climates.insert(form, value);

        Ok(())
    }

    /// Returns a climate component.
    #[must_use]
    pub fn climate_data(&self, form: FormHandle) -> Option<&Climate> {
        self.climates.get(&form)
    }

    /// Sets a game-global component.
    pub fn set_global(&mut self, form: FormHandle, value: Global) -> Result<()> {
        self.require_kind(form, RecordKind::Global)?;
        self.globals.insert(form, value);

        Ok(())
    }

    /// Returns a game-global component.
    #[must_use]
    pub fn global_data(&self, form: FormHandle) -> Option<&Global> {
        self.globals.get(&form)
    }

    /// Returns a game global by editor ID.
    #[must_use]
    pub fn global_by_editor_id(&self, editor_id: &str) -> Option<&Global> {
        self.globals
            .values()
            .find(|global| global.editor_id.as_deref() == Some(editor_id))
    }

    /// Returns the first climate weather with a positive weight.
    ///
    /// A weather entry's global replaces its static chance when present.
    #[must_use]
    pub fn active_weather(&self, climate: FormHandle) -> Option<&Weather> {
        self.climate_data(climate)?
            .weathers
            .iter()
            .find_map(|entry| {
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
