//! World-backed script host adapter and reference operations.

use openfnv_core::{Degrees, FormId, GameTime, GameUnits, Offset, Seconds};
use openfnv_data::{GameSettingValue, Position, Transform};
use openfnv_world::World;

use super::super::error::ScriptError;
use super::super::state::{
    QueuedMove, RemoteVariableKey, SharedState, TimeMultiplierAction, WeatherAction,
};
use super::adapter_helpers::{effective_scale, moved_transform, perform_move, update_transform};
use super::{PLAYER_REFERENCE, ScriptAngles, ScriptCoreHost, ScriptView};

pub(super) use super::adapter_helpers::effective_transform;

/// Degrees per radian used by `GetAngle` and `SetAngle`.
pub(super) const DEGREES_PER_RADIAN: f64 = 180.0 / std::f64::consts::PI;

/// Resolved placed reference paired with the world handle that locates it.
pub(crate) struct PlacedReference<'a> {
    /// Reference record data for the requested form.
    pub(crate) reference: &'a openfnv_world::Reference,

    /// World handle locating the reference within its cell.
    pub(crate) handle: openfnv_world::ReferenceHandle,
}

/// Host implementation over one session view, mutable world and shared script state.
pub(crate) struct HostAdapter<'a> {
    /// World queried and edited by script commands.
    pub(crate) world: &'a mut World,

    /// Player pose, interior mode and weather condition.
    pub(crate) view: &'a ScriptView,

    /// Mutable global and reference overrides.
    pub(crate) shared: &'a mut SharedState,

    /// Time returned by `GetSecondsPassed` during the current run.
    pub(crate) seconds_passed: f64,

    /// Logical processor count selecting the queued script task path.
    pub(crate) processor_count: u32,
}

impl<'a> HostAdapter<'a> {
    /// Builds a host adapter with zero elapsed script time.
    pub(crate) fn with_default_timing(
        world: &'a mut World,
        view: &'a ScriptView,
        shared: &'a mut SharedState,
        processor_count: u32,
    ) -> Self {
        Self {
            world,
            view,
            shared,
            seconds_passed: 0.0,
            processor_count,
        }
    }

    /// Builds an adapter reporting explicit elapsed seconds for a scheduled run.
    pub(crate) fn timed(
        world: &'a mut World,
        view: &'a ScriptView,
        shared: &'a mut SharedState,
        seconds_passed: f64,
        processor_count: u32,
    ) -> Self {
        Self {
            world,
            view,
            shared,
            seconds_passed,
            processor_count,
        }
    }
}

impl HostAdapter<'_> {
    /// Resolves a placed reference form to its record and world handle.
    pub(crate) fn reference_of(&self, form: FormId) -> Option<PlacedReference<'_>> {
        let base = self.world.form(form)?;
        let handle = self.world.reference_by_form(base)?;

        self.world
            .reference(handle)
            .map(|reference| PlacedReference { reference, handle })
    }

    /// Returns an error when a non-player form is not a placed reference.
    pub(crate) fn require_reference(&self, form: FormId) -> Result<(), ScriptError> {
        self.reference_of(form)
            .map(|_| ())
            .ok_or(ScriptError::MissingReference)
    }

    /// Returns the effective transform of a reference, including overrides.
    pub(crate) fn effective_transform(&self, form: FormId) -> Option<Transform> {
        if form == PLAYER_REFERENCE {
            return Some(
                self.shared
                    .player_transform
                    .unwrap_or_else(|| Transform::new(self.view.feet, self.view.rotation)),
            );
        }

        let placed = self.reference_of(form)?;

        if let Some(transform) = self
            .shared
            .references
            .get(&form)
            .and_then(|state| state.transform)
        {
            return Some(transform);
        }

        Some(placed.reference.data().transform)
    }

    /// Returns the base enabled state before pending action lists apply.
    pub(crate) fn base_enabled(&self, form: FormId) -> Result<bool, ScriptError> {
        if form == PLAYER_REFERENCE {
            return Ok(true);
        }

        let placed = self
            .reference_of(form)
            .ok_or(ScriptError::MissingReference)?;

        Ok(self
            .shared
            .references
            .get(&form)
            .and_then(|state| state.enabled)
            .unwrap_or_else(|| self.world.reference_enabled(placed.handle)))
    }
}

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
        self.shared.random.unsigned_below(100)
    }

    fn global_value(&self, form: FormId) -> Result<f64, ScriptError> {
        if let Some(value) = self.shared.globals.get(&form) {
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

        self.shared.globals.insert(form, value);

        Ok(())
    }

    fn set_time_multiplier(
        &mut self,
        multiplier: f32,
        ignore_audio: bool,
    ) -> Result<(), ScriptError> {
        self.shared.time_multiplier = Some(TimeMultiplierAction {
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

        update_transform(self, form, |transform| match axis {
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

        update_transform(self, form, |transform| match axis {
            b'X' => transform.rotation.pitch = radians,
            b'Y' => transform.rotation.roll = radians,
            b'Z' => transform.rotation.yaw = radians,
            _ => {}
        })
    }

    fn set_reference_scale(&mut self, form: FormId, scale: f32) -> Result<(), ScriptError> {
        if form == PLAYER_REFERENCE {
            self.shared.player_scale = Some(scale);

            return Ok(());
        }

        self.require_reference(form)?;
        self.shared.references.entry(form).or_default().scale = Some(scale);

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
            self.shared.player_transform = Some(transform);

            return Ok(());
        }

        self.require_reference(form)?;

        if self.task_queue_active() {
            self.shared.queued_moves.push(QueuedMove {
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

        self.shared.quest_delays.insert(form, delay);

        Ok(())
    }

    fn set_weather(&mut self, weather: FormId, override_others: bool) -> Result<(), ScriptError> {
        self.shared.weather_actions.push(WeatherAction::SetWeather {
            weather,
            override_others,
        });

        Ok(())
    }

    fn force_weather(&mut self, weather: FormId, override_mode: bool) -> Result<(), ScriptError> {
        self.shared
            .weather_actions
            .push(WeatherAction::ForceWeather {
                weather,
                override_mode,
            });

        Ok(())
    }

    fn release_weather_override(&mut self) -> Result<(), ScriptError> {
        self.shared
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
