//! Test script host recording command side effects.

use openfnv_core::{Degrees, FormId, GameTime, GameUnits, Offset, Position, Seconds};
use openfnv_data::GameSettingValue;

use crate::error::ScriptError;
use crate::{
    ActorFactionEditHost, ActorFactionQueryHost, ActorQueryHost, ActorStateEditHost,
    ActorValueEditHost, DisabledControls, InventoryHost, ScriptAngles, ScriptCoreHost, ScriptHost,
};

mod world;

pub(super) struct MockHost {
    pub(super) game_setting: Option<GameSettingValue>,
    pub(super) raining: bool,
    pub(super) seconds: f64,
    pub(super) game_time: GameTime,
    pub(super) day_of_week: u32,
    pub(super) random_percent: u32,
    pub(super) global: Option<f64>,
    pub(super) remote: f64,
    pub(super) position: Position,
    pub(super) angles: ScriptAngles,
    pub(super) scale: f32,
    pub(super) disabled: bool,
    pub(super) enabled: Option<(bool, bool)>,
    pub(super) moved: Option<(FormId, FormId, Offset)>,
    pub(super) queued: bool,
    pub(super) quest_delay: Option<(FormId, f32)>,
    pub(super) time_multiplier: Option<(f32, bool)>,
    pub(super) weather: Option<FormId>,
    pub(super) set_weather: Option<(FormId, bool)>,
    pub(super) force_weather: Option<(FormId, bool)>,
    pub(super) released: bool,
    pub(super) controls: DisabledControls,
}

impl Default for MockHost {
    fn default() -> Self {
        Self {
            game_setting: None,
            raining: false,
            seconds: 0.5,
            game_time: GameTime::from_hours(12.0),
            day_of_week: 0,
            random_percent: 42,
            global: Some(0.25),
            remote: 2.5,
            position: Position::new(1.0, 2.0, 3.0),
            angles: ScriptAngles {
                x: -40.0,
                y: 0.0,
                z: 90.0,
            },
            scale: 1.0,
            disabled: false,
            enabled: None,
            moved: None,
            queued: false,
            quest_delay: None,
            time_multiplier: None,
            weather: None,
            set_weather: None,
            force_weather: None,
            released: false,
            controls: DisabledControls::default(),
        }
    }
}

impl ScriptCoreHost for MockHost {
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

    fn game_time(&self) -> GameTime {
        self.game_time
    }

    fn day_of_week(&self) -> u32 {
        self.day_of_week
    }

    fn random_percent(&mut self) -> u32 {
        self.random_percent
    }

    fn is_in_interior(&self, _form: FormId) -> Result<bool, ScriptError> {
        Ok(false)
    }

    fn global_value(&self, _form: FormId) -> Result<f64, ScriptError> {
        self.global.ok_or(ScriptError::MissingReference)
    }

    fn game_setting_value(&self, _editor_id: &str) -> Option<GameSettingValue> {
        self.game_setting.clone()
    }

    fn set_global(&mut self, _form: FormId, value: f32) -> Result<(), ScriptError> {
        self.global = Some(f64::from(value));

        Ok(())
    }

    fn set_time_multiplier(
        &mut self,
        multiplier: f32,
        ignore_audio: bool,
    ) -> Result<(), ScriptError> {
        self.time_multiplier = Some((multiplier, ignore_audio));

        Ok(())
    }

    fn remote_variable(&self, _form: FormId, _kind: u8, _id: u16) -> Result<f64, ScriptError> {
        Ok(self.remote)
    }

    fn reference_position(&self, _form: FormId) -> Result<Position, ScriptError> {
        Ok(self.position)
    }

    fn reference_angles(&self, _form: FormId) -> Result<ScriptAngles, ScriptError> {
        Ok(self.angles)
    }

    fn reference_scale(&self, _form: FormId) -> Result<f32, ScriptError> {
        Ok(self.scale)
    }

    fn set_reference_position(
        &mut self,
        _form: FormId,
        axis: u8,
        value: GameUnits,
    ) -> Result<(), ScriptError> {
        self.write_axis(axis, value.value(), false);

        Ok(())
    }

    fn set_reference_angle(
        &mut self,
        _form: FormId,
        axis: u8,
        value: Degrees,
    ) -> Result<(), ScriptError> {
        self.write_axis(axis, value.value(), true);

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
        offset: Offset,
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

    fn set_quest_delay(&mut self, form: FormId, delay: Seconds) -> Result<(), ScriptError> {
        self.quest_delay = Some((form, delay.value()));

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

impl InventoryHost for MockHost {
    fn item_count(&mut self, _owner: FormId, _item: FormId) -> Result<i32, ScriptError> {
        Ok(0)
    }

    fn add_item(
        &mut self,
        _owner: FormId,
        _item: FormId,
        _count: i32,
        _health: Option<f32>,
    ) -> Result<(), ScriptError> {
        Ok(())
    }

    fn remove_item(
        &mut self,
        _owner: FormId,
        _item: FormId,
        _count: i32,
    ) -> Result<i32, ScriptError> {
        Ok(0)
    }

    fn remove_all_items(
        &mut self,
        _owner: FormId,
        _target: Option<FormId>,
        _retain_ownership: bool,
    ) -> Result<(), ScriptError> {
        Ok(())
    }

    fn duplicate_all_items(
        &mut self,
        _owner: FormId,
        _target: FormId,
        _retain_ownership: bool,
    ) -> Result<(), ScriptError> {
        Ok(())
    }

    fn remove_all_typed_items(
        &mut self,
        _filter: crate::TypedItemFilter,
    ) -> Result<(), ScriptError> {
        Ok(())
    }

    fn reset_inventory(&mut self, _owner: FormId) -> Result<(), ScriptError> {
        Ok(())
    }

    fn inventory_count(&mut self, _owner: FormId) -> Result<i32, ScriptError> {
        Ok(0)
    }

    fn equip_item(
        &mut self,
        _owner: FormId,
        _item: FormId,
        _equipped: bool,
    ) -> Result<(), ScriptError> {
        Ok(())
    }

    fn is_equipped(&mut self, _owner: FormId, _item: FormId) -> Result<bool, ScriptError> {
        Ok(false)
    }

    fn set_item_value(&mut self, _item_ref: FormId, _value: i32) -> Result<(), ScriptError> {
        Ok(())
    }

    fn barter_gold(&self, _form: FormId) -> Result<i32, ScriptError> {
        Ok(0)
    }

    fn set_barter_gold(&mut self, _form: FormId, _value: i32) -> Result<(), ScriptError> {
        Ok(())
    }

    fn mod_barter_gold(&mut self, _form: FormId, _delta: i32) -> Result<(), ScriptError> {
        Ok(())
    }

    fn amount_sold_stolen(&self) -> i32 {
        0
    }

    fn mod_amount_sold_stolen(&mut self, _delta: i32) {}

    fn set_pc_can_use_power_armor(&mut self, _enabled: bool) {}

    fn set_merchant_container(
        &mut self,
        _form: FormId,
        _container: Option<FormId>,
    ) -> Result<(), ScriptError> {
        Ok(())
    }

    fn set_minimal_use(&mut self, _form: FormId, _minimal: bool) -> Result<(), ScriptError> {
        Ok(())
    }

    fn script_container(&self) -> Option<FormId> {
        None
    }

    fn armor_rating(&mut self, _owner: FormId) -> Result<f64, ScriptError> {
        Ok(0.0)
    }

    fn armor_rating_upper_body(&mut self, _owner: FormId) -> Result<f64, ScriptError> {
        Ok(0.0)
    }

    fn clothing_value(&mut self, _owner: FormId) -> Result<f64, ScriptError> {
        Ok(0.0)
    }
}

impl ScriptHost for MockHost {
    fn player_controls(&self) -> DisabledControls {
        self.controls
    }

    fn set_player_controls(&mut self, controls: DisabledControls) {
        self.controls = controls;
    }
}

impl MockHost {
    /// Writes one position or angle component by script axis byte.
    fn write_axis(&mut self, axis: u8, value: f32, angle: bool) {
        if angle {
            match axis {
                b'X' => self.angles.x = f64::from(value),
                b'Y' => self.angles.y = f64::from(value),
                b'Z' => self.angles.z = f64::from(value),
                _ => {}
            }
        } else {
            match axis {
                b'X' => self.position.x = value,
                b'Y' => self.position.y = value,
                b'Z' => self.position.z = value,
                _ => {}
            }
        }
    }
}

impl ActorQueryHost for MockHost {}

impl ActorFactionQueryHost for MockHost {}

impl ActorValueEditHost for MockHost {}

impl ActorStateEditHost for MockHost {}

impl ActorFactionEditHost for MockHost {}
