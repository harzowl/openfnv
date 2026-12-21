//! Session bridge that drives compiled quest scripts and lists active activators.

use openfnv_core::{GameTime, Position, Seconds};
use openfnv_obscript::{ScriptView, ShowVarsSnapshot, WeatherAction};

use crate::ActiveActivator;

use super::super::Session;
use super::super::player::access::player_rotation;

impl Session {
    /// Builds the read-only script view for the current session frame.
    pub(crate) fn script_view(&self) -> Option<ScriptView> {
        let position = self.physics.character_position(&self.player.character)?;
        let feet = Position::new(
            position.x,
            position.y,
            position.z - self.player.character.center_height(),
        );
        let rotation = player_rotation(self.player.rotation);
        let interior = self.player.worldspace.is_none();
        let world = self
            .world_state
            .world
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let raining = self.weather.is_raining(&world);
        let snowing = self.weather.is_snowing(&world);
        let frame = self.weather.frame();
        let current_weather = frame
            .current
            .and_then(|handle| world.form_data(handle))
            .map(|form| form.id());

        Some(ScriptView {
            feet,
            rotation,
            context: openfnv_obscript::ScriptViewContext {
                interior,
                raining,
                snowing,
                weather_percent: frame.percent,
                day_of_week: self.time.calendar.days_passed % 7,
                player_level: 1,
                frame_delta: 0.0,
            },
            current_weather,
            game_time: GameTime::from_hours(self.time.calendar.game_hour),
            container: None,
            player_cell: Some(self.player.cell_id),
        })
    }

    /// Runs the due quest scripts for one host frame.
    pub(crate) fn update_scripts(&mut self, delta: Seconds) {
        self.update_opening_triggers();

        let Some(mut view) = self.script_view() else {
            return;
        };
        view.context.frame_delta = delta.value();

        let mut world = self
            .world_state
            .world
            .write()
            .unwrap_or_else(std::sync::PoisonError::into_inner);

        self.script.update(&mut world, delta, &view);

        let speed_override = self.script.actor_explicit_value(
            &world,
            openfnv_core::FormId::from_raw(0x14),
            openfnv_data::ActorValue::SpeedMult,
        );
        drop(world);

        if let Some(value) = speed_override.filter(|value| value.is_finite() && *value > 0.0) {
            self.set_speed_multiplier(value);
        }

        self.apply_script_time_multiplier();
        self.apply_script_weather_actions();
        self.apply_script_results();
    }

    /// Applies the latest time multiplier requested by a script command.
    fn apply_script_time_multiplier(&mut self) {
        if let Some(action) = self.script.take_time_multiplier_action() {
            self.set_global_time_multiplier(action.multiplier, action.ignore_audio);
        }
    }

    /// Applies weather changes requested by script commands after the run.
    fn apply_script_weather_actions(&mut self) {
        for action in self.script.take_weather_actions() {
            match action {
                WeatherAction::SetWeather {
                    weather,
                    override_others,
                } => {
                    self.set_weather(weather, override_others.enabled);
                }
                WeatherAction::ForceWeather {
                    weather,
                    override_mode,
                } => {
                    self.force_weather(weather, override_mode.enabled);
                }
                WeatherAction::ReleaseWeatherOverride => {
                    self.release_weather_override();
                }
            }
        }
    }

    /// Executes one canonical script command from console arguments.
    pub fn execute_console_command(
        &mut self,
        name: &str,
        args: &[openfnv_obscript::ConsoleArgument],
        owner: Option<openfnv_core::FormId>,
    ) -> Option<Result<openfnv_obscript::ConsoleCommandOutput, openfnv_obscript::ScriptError>> {
        let result = self.with_script_world(|script, world, view| {
            script.execute_console_command(world, view, name, args, owner)
        })?;

        if result.is_some() {
            self.apply_script_time_multiplier();
            self.apply_script_weather_actions();
            self.apply_script_results();
        }

        result
    }

    /// Updates the default quest script delay from settings.
    pub fn set_quest_script_delay(&mut self, seconds: Seconds) {
        self.script.set_default_delay(seconds);
    }

    /// Returns the reference and item script locals shown by `ShowVars`.
    pub fn show_vars(&mut self, owner: openfnv_core::FormId) -> ShowVarsSnapshot {
        let world = self
            .world_state
            .world
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner);

        self.script.show_vars(&world, owner)
    }

    /// Returns activator references enabled by scripts for precipitation rendering.
    #[must_use]
    pub fn active_weather_activators(&self) -> Vec<ActiveActivator> {
        self.script.active_activators(
            &self
                .world_state
                .world
                .read()
                .unwrap_or_else(std::sync::PoisonError::into_inner),
        )
    }
}
