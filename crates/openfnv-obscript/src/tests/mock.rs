//! Test script host recording command side effects.

use openfnv_core::FormId;

use crate::ScriptHost;
use crate::error::ScriptError;

pub(super) struct MockHost {
    pub(super) raining: bool,
    pub(super) seconds: f64,
    pub(super) global: f64,
    pub(super) remote: f64,
    pub(super) position: [f32; 3],
    pub(super) angles: [f64; 3],
    pub(super) scale: f32,
    pub(super) disabled: bool,
    pub(super) enabled: Option<(bool, bool)>,
    pub(super) moved: Option<(FormId, FormId, [f32; 3])>,
    pub(super) queued: bool,
    pub(super) quest_delay: Option<(FormId, f32)>,
    pub(super) weather: Option<FormId>,
    pub(super) set_weather: Option<(FormId, bool)>,
    pub(super) force_weather: Option<(FormId, bool)>,
    pub(super) released: bool,
}

impl Default for MockHost {
    fn default() -> Self {
        Self {
            raining: false,
            seconds: 0.5,
            global: 0.25,
            remote: 2.5,
            position: [1.0, 2.0, 3.0],
            angles: [-40.0, 0.0, 90.0],
            scale: 1.0,
            disabled: false,
            enabled: None,
            moved: None,
            queued: false,
            quest_delay: None,
            weather: None,
            set_weather: None,
            force_weather: None,
            released: false,
        }
    }
}

impl ScriptHost for MockHost {
    fn is_raining(&self) -> bool {
        self.raining
    }

    fn is_snowing(&self) -> bool {
        false
    }

    fn current_weather(&self) -> Option<FormId> {
        self.weather
    }

    fn weather_percent(&self) -> f32 {
        1.0
    }

    fn seconds_passed(&self) -> f64 {
        self.seconds
    }

    fn is_in_interior(&self, _form: FormId) -> Result<bool, ScriptError> {
        Ok(false)
    }

    fn global_value(&self, _form: FormId) -> Result<f64, ScriptError> {
        Ok(self.global)
    }

    fn set_global(&mut self, _form: FormId, value: f32) -> Result<(), ScriptError> {
        self.global = f64::from(value);

        Ok(())
    }

    fn remote_variable(&self, _form: FormId, _kind: u8, _id: u16) -> Result<f64, ScriptError> {
        Ok(self.remote)
    }

    fn reference_position(&self, _form: FormId) -> Result<[f32; 3], ScriptError> {
        Ok(self.position)
    }

    fn reference_angles(&self, _form: FormId) -> Result<[f64; 3], ScriptError> {
        Ok(self.angles)
    }

    fn reference_scale(&self, _form: FormId) -> Result<f32, ScriptError> {
        Ok(self.scale)
    }

    fn set_reference_position(
        &mut self,
        _form: FormId,
        axis: u8,
        value: f32,
    ) -> Result<(), ScriptError> {
        self.write_axis(axis, value, false);

        Ok(())
    }

    fn set_reference_angle(
        &mut self,
        _form: FormId,
        axis: u8,
        value: f32,
    ) -> Result<(), ScriptError> {
        self.write_axis(axis, value, true);

        Ok(())
    }

    fn set_reference_scale(&mut self, _form: FormId, scale: f32) -> Result<(), ScriptError> {
        self.scale = scale;

        Ok(())
    }

    fn reference_disabled(&self, _form: FormId) -> Result<bool, ScriptError> {
        Ok(self.disabled)
    }

    fn move_reference(
        &mut self,
        form: FormId,
        target: FormId,
        offset: [f32; 3],
    ) -> Result<(), ScriptError> {
        if self.queued {
            return Ok(());
        }

        self.moved = Some((form, target, offset));

        Ok(())
    }

    fn task_queue_active(&self) -> bool {
        self.queued
    }

    fn set_quest_delay(&mut self, form: FormId, delay: f32) -> Result<(), ScriptError> {
        self.quest_delay = Some((form, delay));

        Ok(())
    }

    fn set_weather(&mut self, weather: FormId, override_others: bool) -> Result<(), ScriptError> {
        self.set_weather = Some((weather, override_others));

        Ok(())
    }

    fn force_weather(&mut self, weather: FormId, override_mode: bool) -> Result<(), ScriptError> {
        self.force_weather = Some((weather, override_mode));

        Ok(())
    }

    fn release_weather_override(&mut self) -> Result<(), ScriptError> {
        self.released = true;

        Ok(())
    }

    fn set_reference_enabled(
        &mut self,
        _form: FormId,
        enabled: bool,
        fade: bool,
    ) -> Result<(), ScriptError> {
        self.enabled = Some((enabled, fade));

        Ok(())
    }
}

impl MockHost {
    /// Writes one position or angle component by script axis byte.
    fn write_axis(&mut self, axis: u8, value: f32, angle: bool) {
        let Some(index) = axis_index(axis) else {
            return;
        };

        if angle {
            self.angles[index] = f64::from(value);
        } else {
            self.position[index] = value;
        }
    }
}

/// Maps a script axis byte to an array index.
fn axis_index(axis: u8) -> Option<usize> {
    match axis {
        b'X' => Some(0),
        b'Y' => Some(1),
        b'Z' => Some(2),
        _ => None,
    }
}
