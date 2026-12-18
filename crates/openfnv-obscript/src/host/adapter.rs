//! World-backed script host adapter and reference operations.

use openfnv_core::{Degrees, FormId, GameTime, GameUnits, Offset, Radians, Seconds};
use openfnv_data::{GameSettingValue, Position, Rotation, Transform};
use openfnv_world::World;

use super::super::error::ScriptError;
use super::super::state::{QueuedMove, SharedState, TimeMultiplierAction, WeatherAction};
use super::{PLAYER_REFERENCE, ScriptAngles, ScriptHost, ScriptView};

/// Degrees per radian used by `GetAngle` and `SetAngle`.
const DEGREES_PER_RADIAN: f64 = 180.0 / std::f64::consts::PI;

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

impl HostAdapter<'_> {
    /// Resolves a placed reference form to its world handle.
    pub(crate) fn reference_of(
        &self,
        form: FormId,
    ) -> Option<(&openfnv_world::Reference, openfnv_world::ReferenceHandle)> {
        let base = self.world.form(form)?;
        let handle = self.world.reference_by_form(base)?;

        self.world.reference(handle).map(|value| (value, handle))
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
            return Some(Transform::new(self.view.feet, self.view.rotation));
        }

        let (reference, _) = self.reference_of(form)?;

        if let Some(transform) = self
            .shared
            .references
            .get(&form)
            .and_then(|state| state.transform)
        {
            return Some(transform);
        }

        Some(reference.data().transform)
    }

    /// Returns the base enabled state before pending action lists apply.
    pub(crate) fn base_enabled(&self, form: FormId) -> Result<bool, ScriptError> {
        if form == PLAYER_REFERENCE {
            return Ok(true);
        }

        let (_, handle) = self
            .reference_of(form)
            .ok_or(ScriptError::MissingReference)?;

        Ok(self
            .shared
            .references
            .get(&form)
            .and_then(|state| state.enabled)
            .unwrap_or_else(|| self.world.reference_enabled(handle)))
    }
}

/// Applies a move immediately using the shared reference overrides.
pub(crate) fn perform_move(
    world: &World,
    view: &ScriptView,
    shared: &mut SharedState,
    form: FormId,
    target: FormId,
    offset: Offset,
) -> Result<(), ScriptError> {
    let target_transform =
        effective_transform(world, view, shared, target).ok_or(ScriptError::MissingReference)?;
    let current =
        effective_transform(world, view, shared, form).ok_or(ScriptError::MissingReference)?;
    let position = target_transform.position.offset_by(offset);
    let rotation = Rotation::new(
        Radians::new(0.0),
        Radians::new(current.rotation.roll),
        Radians::new(target_transform.rotation.yaw),
    );
    shared.references.entry(form).or_default().transform = Some(Transform::new(position, rotation));

    Ok(())
}

/// Returns a reference's effective transform including script overrides.
pub(crate) fn effective_transform(
    world: &World,
    view: &ScriptView,
    shared: &SharedState,
    form: FormId,
) -> Option<Transform> {
    if form == PLAYER_REFERENCE {
        return Some(Transform::new(view.feet, view.rotation));
    }

    if let Some(transform) = shared
        .references
        .get(&form)
        .and_then(|state| state.transform)
    {
        return Some(transform);
    }

    let base = world.form(form)?;
    let handle = world.reference_by_form(base)?;
    let reference = world.reference(handle)?;

    Some(reference.data().transform)
}

/// Returns a reference's effective scale including script overrides.
fn effective_scale(world: &World, shared: &SharedState, form: FormId) -> Result<f32, ScriptError> {
    if form == PLAYER_REFERENCE {
        return Ok(1.0);
    }

    if let Some(scale) = shared.references.get(&form).and_then(|state| state.scale) {
        return Ok(scale);
    }

    let base = world.form(form).ok_or(ScriptError::MissingReference)?;
    let handle = world
        .reference_by_form(base)
        .ok_or(ScriptError::MissingReference)?;
    let reference = world
        .reference(handle)
        .ok_or(ScriptError::MissingReference)?;

    Ok(reference.data().scale)
}

/// Updates a reference transform while preserving its other components.
fn update_transform(
    host: &mut HostAdapter<'_>,
    form: FormId,
    update: impl FnOnce(&mut Transform),
) -> Result<(), ScriptError> {
    if form == PLAYER_REFERENCE {
        return Ok(());
    }

    host.require_reference(form)?;

    let mut transform = host
        .effective_transform(form)
        .ok_or(ScriptError::MissingReference)?;
    update(&mut transform);
    host.shared.references.entry(form).or_default().transform = Some(transform);

    Ok(())
}

impl ScriptHost for HostAdapter<'_> {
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
            .and_then(|(reference, _)| reference.data().enable_parent);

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

        let (reference, _) = self
            .reference_of(form)
            .ok_or(ScriptError::MissingReference)?;
        let cell = self
            .world
            .cell(reference.cell())
            .ok_or(ScriptError::MissingReference)?;

        Ok(cell.worldspace().is_none())
    }
}
