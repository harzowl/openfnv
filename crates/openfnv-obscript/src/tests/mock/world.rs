//! Default world host behavior for unit command tests.

use openfnv_core::{FormId, Position};

use super::MockHost;
use crate::error::ScriptError;
use crate::{ScriptAngles, WorldEditHost, WorldQueryHost};

impl WorldQueryHost for MockHost {
    fn frame_delta(&self) -> f32 {
        0.1
    }

    fn same_cell(&self, _owner: FormId, _target: FormId) -> Result<bool, ScriptError> {
        Ok(false)
    }

    fn in_cell_named(
        &self,
        _reference: Option<FormId>,
        _cell: FormId,
    ) -> Result<bool, ScriptError> {
        Ok(false)
    }

    fn in_worldspace(&self, _owner: FormId, _worldspace: FormId) -> Result<bool, ScriptError> {
        Ok(false)
    }

    fn reference_base_is(&self, _owner: FormId, _base: FormId) -> Result<bool, ScriptError> {
        Ok(false)
    }

    fn reference_linked_ref(&self, _form: FormId) -> Result<Option<FormId>, ScriptError> {
        Ok(None)
    }

    fn reference_parent_ref(&self, _form: FormId) -> Result<Option<FormId>, ScriptError> {
        Ok(None)
    }

    fn heading_angle(&self, _owner: FormId, _target: FormId) -> Result<f64, ScriptError> {
        Ok(45.0)
    }

    fn starting_position(&self, _form: FormId) -> Result<Position, ScriptError> {
        Ok(self.position)
    }

    fn starting_angles(&self, _form: FormId) -> Result<ScriptAngles, ScriptError> {
        Ok(self.angles)
    }

    fn reference_form_type_id(&self, _form: FormId) -> Result<u32, ScriptError> {
        Ok(32)
    }

    fn reference_form_type_signature(&self, _form: FormId) -> Result<&'static str, ScriptError> {
        Ok("STAT")
    }

    fn in_form_list(&self, _owner: FormId, _list: FormId) -> Result<bool, ScriptError> {
        Ok(false)
    }

    fn destroyed(&self, _form: FormId) -> Result<bool, ScriptError> {
        Ok(false)
    }

    fn default_open(&self, _form: FormId) -> Result<bool, ScriptError> {
        Ok(false)
    }

    fn open_state(&self, _form: FormId) -> Result<u8, ScriptError> {
        Ok(0)
    }

    fn locked(&self, _form: FormId) -> Result<i32, ScriptError> {
        Ok(0)
    }

    fn lock_level(&self, _form: FormId) -> Result<i32, ScriptError> {
        Ok(0)
    }

    fn lock_broken(&self, _form: FormId) -> Result<bool, ScriptError> {
        Ok(false)
    }

    fn persistent_ref_count(&self) -> Result<usize, ScriptError> {
        Ok(0)
    }

    fn player_in_region(&self, _region: FormId) -> Result<bool, ScriptError> {
        Ok(false)
    }
}

impl WorldEditHost for MockHost {
    fn set_destroyed(&mut self, _form: FormId, _destroyed: bool) -> Result<(), ScriptError> {
        Ok(())
    }

    fn clear_destruction(&mut self, _form: FormId) -> Result<(), ScriptError> {
        Ok(())
    }

    fn set_default_open(&mut self, _form: FormId, _open: bool) -> Result<(), ScriptError> {
        Ok(())
    }

    fn set_open_state(&mut self, _form: FormId, _open: bool) -> Result<(), ScriptError> {
        Ok(())
    }

    fn lock_reference(
        &mut self,
        _form: FormId,
        _level: i32,
        _as_owner: bool,
    ) -> Result<(), ScriptError> {
        Ok(())
    }

    fn unlock_reference(&mut self, _form: FormId, _as_owner: bool) -> Result<(), ScriptError> {
        Ok(())
    }

    fn spawn_at_me(
        &mut self,
        _owner: FormId,
        _base: FormId,
        _count: i32,
        _distance: i32,
        _direction: i32,
        _health_percent: Option<f32>,
    ) -> Result<FormId, ScriptError> {
        Ok(FormId::from_raw(0))
    }

    fn drop_item(&mut self, _owner: FormId, _item: FormId, _count: i32) -> Result<(), ScriptError> {
        Ok(())
    }

    fn delete_reference(&mut self, _form: FormId) -> Result<(), ScriptError> {
        Ok(())
    }

    fn set_cell_public(&mut self, _cell: FormId, _public: bool) -> Result<(), ScriptError> {
        Ok(())
    }

    fn add_form_to_form_list(&mut self, _list: FormId, _form: FormId) -> Result<(), ScriptError> {
        Ok(())
    }

    fn add_item_to_leveled_list(
        &mut self,
        _list: FormId,
        _item: FormId,
        _level: i32,
        _count: i32,
        _health_percent: f32,
    ) -> Result<(), ScriptError> {
        Ok(())
    }

    fn remap_water_type(&mut self, _source: FormId, _target: FormId) -> Result<(), ScriptError> {
        Ok(())
    }

    fn set_last_exterior_door(&mut self, _door: FormId) -> Result<(), ScriptError> {
        Ok(())
    }

    fn set_reference_owner(&mut self, _form: FormId, _owner: FormId) -> Result<(), ScriptError> {
        Ok(())
    }

    fn clear_reference_owner(&mut self, _form: FormId) -> Result<(), ScriptError> {
        Ok(())
    }

    fn set_cell_owner(&mut self, _cell: FormId, _owner: FormId) -> Result<(), ScriptError> {
        Ok(())
    }
}
