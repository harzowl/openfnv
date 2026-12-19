//! Retail-container save and load for the session.

use openfnv_core::Position;
use openfnv_data::Transform;
use openfnv_save::{
    ChangedGlobal, Header, LoadedSave, Place, SaveDocument, SaveState, SaveWeatherState,
    parse_play_time,
};

use crate::error::{Result, SessionError};

use super::super::Session;
use super::super::player::access::player_rotation;
use super::character::{restore_character, save_character};
use super::inventory::{restore_inventory, save_inventory};
use super::script::{restore_script, save_script};

/// Editor ID of the clock hour global.
const GAME_HOUR: &str = "GameHour";

/// Editor ID of the elapsed days global.
const GAME_DAYS: &str = "GameDaysPassed";

impl Session {
    /// Replaces the plugin list recorded in saves written by this session.
    pub fn set_plugins(&mut self, plugins: Vec<String>) {
        self.plugins = plugins;
    }

    /// Returns whole seconds of play time recorded for the save header.
    #[must_use]
    pub fn play_time_seconds(&self) -> u32 {
        self.play_time_seconds
            .floor()
            .clamp(0.0, f64::from(u32::MAX)) as u32
    }

    /// Builds the save document for a numbered save slot.
    pub fn save_document(&self, save_number: u32) -> Result<SaveDocument> {
        let pose = self.pose().ok_or(SessionError::MissingPose)?;

        let state = self.snapshot(pose)?;

        let header = Header::new(
            save_number,
            self.character_sheet.name(),
            self.location_name(),
            self.play_time_seconds(),
        );

        Ok(SaveDocument {
            header,
            plugins: self.plugins.clone(),
            state,
        })
    }

    /// Writes a save with a generated slot number.
    pub fn save(&self, path: impl AsRef<std::path::Path>) -> Result<()> {
        self.save_numbered(path, 1)
    }

    /// Writes a save using a specific save number in its header.
    pub fn save_numbered(&self, path: impl AsRef<std::path::Path>, save_number: u32) -> Result<()> {
        let document = self.save_document(save_number)?;
        openfnv_save::write_document(path, &document)?;

        Ok(())
    }

    /// Loads a save, switching cells and restoring the pose and clock globals.
    pub fn load(&mut self, path: impl AsRef<std::path::Path>) -> Result<()> {
        let loaded = openfnv_save::read_save(path)?;

        let play_time = parse_play_time(&loaded.header.play_time).unwrap_or(0);
        self.restore(&loaded)?;
        self.play_time_seconds = f64::from(play_time);

        Ok(())
    }

    /// Restores domain state from a parsed save.
    pub fn restore(&mut self, loaded: &LoadedSave) -> Result<()> {
        let cell = self.resolve_cell(&loaded.state.place)?;
        let (cell_id, worldspace) = {
            let world = self
                .world
                .read()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            let cell_form = world
                .cell(cell)
                .and_then(|value| world.form_data(value.form()))
                .ok_or(SessionError::MissingCell { cell: self.cell_id })?;
            let worldspace = world.cell(cell).and_then(|value| value.worldspace());

            (cell_form.id(), worldspace)
        };

        self.ensure_window(cell)?;

        let changed_cell = cell != self.cell;

        let center = self.character.center_height();

        let transform = loaded.state.transform;

        let feet = transform.position;

        let position = Position::new(feet.x, feet.y, feet.z + center);
        self.physics
            .teleport_character(&mut self.character, position);
        self.rotation = player_rotation(transform.rotation);
        self.cell = cell;
        self.cell_id = cell_id;
        self.worldspace = worldspace;

        if changed_cell {
            self.physics_pending = true;
        }

        self.apply_globals(&loaded.state.globals);
        self.script
            .restore_inventory_snapshot(&restore_inventory(&loaded.state.inventory));

        if !loaded.state.character.is_empty() {
            self.character_sheet = restore_character(&loaded.state.character);
        }

        self.push_character_profile();

        {
            let world = self
                .world
                .read()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            self.weather.enter_cell(&world, cell, worldspace, feet);

            if loaded.state.weather.current.is_some() {
                self.weather
                    .restore(&world, &snapshot_to_weather(&loaded.state.weather));
            }
        }

        self.enter_imposter_cell(cell, feet);
        self.set_global_time_multiplier(1.0, false);
        restore_script(self, &loaded.state.script, &loaded.state.opening);
        self.update_weather();
        self.apply_script_results();

        Ok(())
    }

    /// Builds the domain state written to the location and globals blocks.
    fn snapshot(&self, pose: crate::Pose) -> Result<SaveState> {
        let world = self
            .world
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let cell = world
            .cell(self.cell)
            .ok_or(SessionError::MissingCell { cell: self.cell_id })?;

        let place = if let Some(worldspace) = cell.worldspace() {
            let worldspace = world
                .form_data(worldspace)
                .ok_or(SessionError::MissingCell { cell: self.cell_id })?
                .id();

            let grid = cell
                .grid()
                .ok_or(SessionError::MissingSpawn { cell: self.cell_id })?;

            Place::Exterior { worldspace, grid }
        } else {
            Place::Interior { cell: self.cell_id }
        };

        let feet = Position::new(
            pose.transform.position.x,
            pose.transform.position.y,
            pose.transform.position.z - pose.center_height,
        );

        let rotation = player_rotation(pose.transform.rotation);

        let mut globals = Vec::new();

        if let Some(form) = world.global_form_by_editor_id(GAME_HOUR) {
            globals.push(ChangedGlobal {
                form,
                value: self.game_hour,
            });
        }

        if let Some(form) = world.global_form_by_editor_id(GAME_DAYS) {
            globals.push(ChangedGlobal {
                form,
                value: self.days_passed as f32,
            });
        }

        let (script, opening) = save_script(self);
        let weather = weather_to_snapshot(&self.weather.snapshot(&world));

        Ok(SaveState {
            place,
            transform: Transform::new(feet, rotation),
            globals,
            inventory: save_inventory(&self.script.inventory_snapshot()),
            character: save_character(&self.character_sheet),
            script,
            opening,
            weather,
        })
    }

    /// Resolves a saved place to a cell handle in the loaded world.
    fn resolve_cell(&self, place: &Place) -> Result<openfnv_world::CellHandle> {
        let world = self
            .world
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner);

        match *place {
            Place::Interior { cell } => world
                .cell_by_id(cell)
                .ok_or(SessionError::MissingCell { cell }),
            Place::Exterior { worldspace, grid } => {
                let missing = SessionError::MissingWorldspace {
                    worldspace,
                    x: grid.x,
                    y: grid.y,
                };

                let handle = world.form(worldspace).ok_or(missing)?;

                world
                    .cell_in_grid(handle, grid.x, grid.y)
                    .ok_or(SessionError::MissingWorldspace {
                        worldspace,
                        x: grid.x,
                        y: grid.y,
                    })
            }
        }
    }

    /// Applies saved clock globals when the world has the matching forms.
    fn apply_globals(&mut self, globals: &[ChangedGlobal]) {
        let world = self
            .world
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner);

        for global in globals {
            let form = global.form;
            let value = global.value;

            if world.global_form_by_editor_id(GAME_HOUR) == Some(form) && value.is_finite() {
                self.game_hour = value.rem_euclid(24.0);
            } else if world.global_form_by_editor_id(GAME_DAYS) == Some(form)
                && value.is_finite()
                && value >= 0.0
            {
                self.days_passed = value.floor() as u32;
            }
        }
    }

    /// Returns the display name of the current place for the save header.
    fn location_name(&self) -> String {
        let world = self
            .world
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let Some(cell) = world.cell(self.cell) else {
            return String::new();
        };

        let named = &cell.data().named;

        named
            .name
            .clone()
            .or_else(|| named.editor_id.clone())
            .unwrap_or_default()
    }
}

/// Converts runtime weather snapshot state into saved fields.
fn weather_to_snapshot(snapshot: &openfnv_world::WeatherSnapshot) -> SaveWeatherState {
    SaveWeatherState {
        climate: snapshot.climate,
        default_weather: snapshot.default_weather,
        region: snapshot.region,
        override_weather: snapshot.override_weather,
        current: snapshot.current,
        previous: snapshot.previous,
        last_update: snapshot.last_update,
        percent: snapshot.percent,
        sped_up: snapshot.sped_up,
        reroll: snapshot.reroll,
        random: snapshot.random,
        flash: snapshot.flash,
    }
}

/// Converts saved weather fields back into a runtime snapshot.
fn snapshot_to_weather(saved: &SaveWeatherState) -> openfnv_world::WeatherSnapshot {
    openfnv_world::WeatherSnapshot {
        climate: saved.climate,
        default_weather: saved.default_weather,
        region: saved.region,
        override_weather: saved.override_weather,
        current: saved.current,
        previous: saved.previous,
        last_update: saved.last_update,
        percent: saved.percent,
        sped_up: saved.sped_up,
        reroll: saved.reroll,
        random: saved.random,
        flash: saved.flash,
    }
}
