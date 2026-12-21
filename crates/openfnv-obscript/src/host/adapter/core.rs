//! Core host trait implementation for the world-backed script adapter.

use openfnv_core::{Degrees, FormId, GameTime, GameUnits, Offset, Position, Seconds};
use openfnv_data::GameSettingValue;

use super::super::super::error::ScriptError;
use super::super::super::state::{
    QueuedMove, RemoteVariableKey, TimeMultiplierAction, WeatherAction,
};
use super::super::adapter_helpers::{effective_scale, moved_transform, perform_move};
use super::super::{PLAYER_REFERENCE, ScriptAngles, ScriptCoreHost};
use super::{DEGREES_PER_RADIAN, HostAdapter};

impl ScriptCoreHost for HostAdapter<'_> {
    fn is_raining(&self) -> bool {
        self.view.raining
    }

    fn is_snowing(&self) -> bool {
        self.view.snowing
    }

    fn current_weather(&self) -> Option<FormId> {
        self.view.current_weather
    }

    fn weather_percent(&self) -> f32 {
        self.view.weather_percent
    }

    fn seconds_passed(&self) -> f64 {
        self.seconds_passed
    }

    fn game_time(&self) -> GameTime {
        self.view.game_time
    }

    fn day_of_week(&self) -> u32 {
        self.view.day_of_week
    }

    fn random_percent(&mut self) -> u32 {
        self.shared.clock.random.unsigned_below(100)
    }

    fn global_value(&self, form: FormId) -> Result<f64, ScriptError> {
        if let Some(value) = self.shared.global_vars.globals.get(&form) {
            return Ok(f64::from(*value));
        }

        let global = self
            .world
            .form(form)
            .and_then(|handle| self.world.global_data(handle))
            .ok_or(ScriptError::MissingReference)?;

        Ok(f64::from(global.value))
    }

    fn game_setting_value(&self, editor_id: &str) -> Option<GameSettingValue> {
        self.world.game_setting_value(editor_id)
    }

    fn remote_variable(&self, form: FormId, kind: u8, id: u16) -> Result<f64, ScriptError> {
        if !matches!(kind, b'f' | b'l' | b's') {
            return Err(ScriptError::BadExpression);
        }

        let locals = self
            .shared
            .global_vars
            .quest_locals
            .get(&form)
            .ok_or(ScriptError::MissingReference)?;

        Ok(locals.get(u32::from(id)))
    }

    fn set_remote_variable(
        &mut self,
        form: FormId,
        kind: u8,
        id: u16,
        value: f64,
    ) -> Result<(), ScriptError> {
        if !matches!(kind, b'f' | b'l' | b's') {
            return Err(ScriptError::BadExpression);
        }

        self.shared
            .global_vars
            .remote_writes
            .entry(form)
            .or_default()
            .insert(RemoteVariableKey { kind, id }, value);

        Ok(())
    }

    fn set_global(&mut self, form: FormId, value: f32) -> Result<(), ScriptError> {
        let exists = self
            .world
            .form(form)
            .and_then(|handle| self.world.global_data(handle))
            .is_some();

        if !exists {
            return Err(ScriptError::MissingReference);
        }

        self.shared.global_vars.globals.insert(form, value);

        Ok(())
    }

    fn set_time_multiplier(
        &mut self,
        multiplier: f32,
        ignore_audio: bool,
    ) -> Result<(), ScriptError> {
        self.shared.clock.time_multiplier = Some(TimeMultiplierAction {
            multiplier,
            ignore_audio,
        });

        Ok(())
    }

    fn reference_position(&self, form: FormId) -> Result<Position, ScriptError> {
        self.effective_transform(form)
            .map(|transform| transform.position)
            .ok_or(ScriptError::MissingReference)
    }

    fn reference_angles(&self, form: FormId) -> Result<ScriptAngles, ScriptError> {
        let transform = self
            .effective_transform(form)
            .ok_or(ScriptError::MissingReference)?;
        let rotation = transform.rotation;

        Ok(ScriptAngles {
            x: f64::from(rotation.pitch) * DEGREES_PER_RADIAN,
            y: f64::from(rotation.roll) * DEGREES_PER_RADIAN,
            z: f64::from(rotation.yaw) * DEGREES_PER_RADIAN,
        })
    }

    fn reference_scale(&self, form: FormId) -> Result<f32, ScriptError> {
        effective_scale(self.world, self.shared, form)
    }

    fn set_reference_position(
        &mut self,
        form: FormId,
        axis: u8,
        value: GameUnits,
    ) -> Result<(), ScriptError> {
        let value = value.value();

        self.update_transform(form, |transform| match axis {
            b'X' => transform.position.x = value,
            b'Y' => transform.position.y = value,
            b'Z' => transform.position.z = value,
            _ => {}
        })
    }

    fn set_reference_angle(
        &mut self,
        form: FormId,
        axis: u8,
        value: Degrees,
    ) -> Result<(), ScriptError> {
        let radians = (f64::from(value.value()) / DEGREES_PER_RADIAN) as f32;

        self.update_transform(form, |transform| match axis {
            b'X' => transform.rotation.pitch = radians,
            b'Y' => transform.rotation.roll = radians,
            b'Z' => transform.rotation.yaw = radians,
            _ => {}
        })
    }

    fn set_reference_scale(&mut self, form: FormId, scale: f32) -> Result<(), ScriptError> {
        if form == PLAYER_REFERENCE {
            self.shared.presentation.player_scale = Some(scale);

            return Ok(());
        }

        self.require_reference(form)?;
        self.shared
            .reference_state
            .references
            .entry(form)
            .or_default()
            .scale = Some(scale);

        Ok(())
    }

    fn reference_disabled(&self, form: FormId) -> Result<bool, ScriptError> {
        if form == PLAYER_REFERENCE {
            return Ok(false);
        }

        let disabled = !self.base_enabled(form)?;
        let pending_enabled = self.shared.is_pending_enabled(form);
        let pending_disabled = self.shared.is_pending_disabled(form);

        Ok((disabled && !pending_enabled) || pending_disabled)
    }

    fn set_reference_enabled(
        &mut self,
        form: FormId,
        enabled: bool,
        fade: bool,
    ) -> Result<(), ScriptError> {
        if form == PLAYER_REFERENCE {
            return Ok(());
        }

        self.require_reference(form)?;

        if enabled {
            self.shared.remove_delayed(form);

            if !self.base_enabled(form)? {
                self.shared.add_pending_enabled(form);
            }

            return Ok(());
        }

        if self.reference_disabled(form)? {
            return Ok(());
        }

        let parent = self
            .reference_of(form)
            .and_then(|placed| placed.reference.data().enable_parent);

        if parent.is_some() {
            return Ok(());
        }

        self.shared.add_pending_disabled(form, fade);

        Ok(())
    }

    fn move_reference(
        &mut self,
        form: FormId,
        target: FormId,
        offset: Offset,
    ) -> Result<(), ScriptError> {
        if form == PLAYER_REFERENCE {
            let target_transform = self
                .effective_transform(target)
                .ok_or(ScriptError::MissingReference)?;
            let current = self
                .effective_transform(form)
                .ok_or(ScriptError::MissingReference)?;
            let transform = moved_transform(target_transform, current, offset);
            self.shared.presentation.player_transform = Some(transform);

            return Ok(());
        }

        self.require_reference(form)?;

        if self.task_queue_active() {
            self.shared.reference_state.queued_moves.push(QueuedMove {
                form,
                target,
                offset,
            });

            return Ok(());
        }

        perform_move(self.world, self.view, self.shared, form, target, offset)
    }

    fn task_queue_active(&self) -> bool {
        self.processor_count > 1
    }

    fn set_quest_delay(&mut self, form: FormId, delay: Seconds) -> Result<(), ScriptError> {
        let delay = delay.value();
        let exists = self
            .world
            .form(form)
            .and_then(|handle| self.world.quest_data(handle))
            .is_some();

        if !exists {
            return Err(ScriptError::MissingReference);
        }

        self.shared.quest_state.quest_delays.insert(form, delay);

        Ok(())
    }

    fn set_weather(&mut self, weather: FormId, override_others: bool) -> Result<(), ScriptError> {
        self.shared
            .reference_state
            .weather_actions
            .push(WeatherAction::SetWeather {
                weather,
                override_others: override_others.into(),
            });

        Ok(())
    }

    fn force_weather(&mut self, weather: FormId, override_mode: bool) -> Result<(), ScriptError> {
        self.shared
            .reference_state
            .weather_actions
            .push(WeatherAction::ForceWeather {
                weather,
                override_mode: override_mode.into(),
            });

        Ok(())
    }

    fn release_weather_override(&mut self) -> Result<(), ScriptError> {
        self.shared
            .reference_state
            .weather_actions
            .push(WeatherAction::ReleaseWeatherOverride);

        Ok(())
    }

    fn is_in_interior(&self, form: FormId) -> Result<bool, ScriptError> {
        if form == PLAYER_REFERENCE {
            return Ok(self.view.interior);
        }

        let placed = self
            .reference_of(form)
            .ok_or(ScriptError::MissingReference)?;
        let cell = self
            .world
            .cell(placed.reference.cell())
            .ok_or(ScriptError::MissingReference)?;

        Ok(cell.worldspace().is_none())
    }
}
