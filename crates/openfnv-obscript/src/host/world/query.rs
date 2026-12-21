//! World query implementation for the script host adapter.

use openfnv_core::{FormId, Position};
use openfnv_data::{RecordKind, RegionPoint};

use super::super::super::error::ScriptError;
use super::super::adapter::effective_transform;
use super::super::{HostAdapter, PLAYER_REFERENCE, ScriptAngles};
use super::WorldQueryHost;
use super::support::{
    RecordDefaults, in_my_owned_cell, optional_reference_field, reference_base, reference_cell,
    require_reference, require_target,
};

impl WorldQueryHost for HostAdapter<'_> {
    fn frame_delta(&self) -> f32 {
        self.view.frame_delta
    }

    fn same_cell(&self, owner: FormId, target: FormId) -> Result<bool, ScriptError> {
        let owner = reference_cell(self.world, self.view, owner)?;
        let target = if target == PLAYER_REFERENCE {
            self.view
                .player_cell
                .and_then(|id| self.world.cell_by_id(id))
        } else if self.world.has_reference(target) {
            reference_cell(self.world, self.view, target)?
        } else {
            None
        };

        Ok(owner.is_some() && owner == target)
    }

    fn in_cell_named(&self, reference: Option<FormId>, cell: FormId) -> Result<bool, ScriptError> {
        let Some(reference) = reference else {
            return Ok(false);
        };
        let reference = reference_cell(self.world, self.view, reference)?;
        let target = self
            .world
            .form(cell)
            .and_then(|handle| self.world.form_data(handle))
            .filter(|form| form.kind() == RecordKind::Cell)
            .and_then(|_| self.world.cell_by_id(cell));
        let (Some(reference), Some(target)) = (reference, target) else {
            return Ok(false);
        };

        Ok(self.world.cells_share_name(reference, target))
    }

    fn in_worldspace(&self, owner: FormId, worldspace: FormId) -> Result<bool, ScriptError> {
        let Some(space_form) = self.world.form(worldspace) else {
            return Ok(false);
        };

        if self.world.form_data(space_form).map(|form| form.kind()) != Some(RecordKind::Worldspace)
        {
            return Ok(false);
        }

        let Some(cell) = reference_cell(self.world, self.view, owner)? else {
            return Ok(false);
        };
        let same = self
            .world
            .cell(cell)
            .and_then(|cell| cell.worldspace())
            .and_then(|handle| self.world.form_data(handle))
            .is_some_and(|form| form.id() == worldspace);

        Ok(same)
    }

    fn reference_base_is(&self, owner: FormId, base: FormId) -> Result<bool, ScriptError> {
        Ok(reference_base(self.world, owner)? == Some(base))
    }

    fn reference_linked_ref(&self, form: FormId) -> Result<Option<FormId>, ScriptError> {
        optional_reference_field(self.world, form, |world, id| world.reference_linked_ref(id))
    }

    fn reference_parent_ref(&self, form: FormId) -> Result<Option<FormId>, ScriptError> {
        optional_reference_field(self.world, form, |world, id| world.reference_parent_ref(id))
    }

    fn heading_angle(&self, owner: FormId, target: FormId) -> Result<f64, ScriptError> {
        let Some(owner_transform) = effective_transform(self.world, self.view, self.shared, owner)
        else {
            return Ok(0.0);
        };
        let Some(target_transform) =
            effective_transform(self.world, self.view, self.shared, target)
        else {
            return Ok(0.0);
        };
        let dx = f64::from(target_transform.position.x - owner_transform.position.x);
        let dy = f64::from(target_transform.position.y - owner_transform.position.y);
        let target_angle = dx.atan2(dy);
        let current = f64::from(owner_transform.rotation.yaw);
        let mut delta = target_angle - current;
        let tau = std::f64::consts::TAU;
        let pi = std::f64::consts::PI;

        while delta < -pi {
            delta += tau;
        }

        while delta >= pi {
            delta -= tau;
        }

        Ok(delta.to_degrees())
    }

    fn starting_position(&self, form: FormId) -> Result<Position, ScriptError> {
        if form == PLAYER_REFERENCE {
            return Ok(self.view.feet);
        }

        let transform = self
            .world
            .starting_transform(form)
            .ok_or(ScriptError::MissingReference)?;

        Ok(transform.position)
    }

    fn starting_angles(&self, form: FormId) -> Result<ScriptAngles, ScriptError> {
        let rotation = if form == PLAYER_REFERENCE {
            self.view.rotation
        } else {
            self.world
                .starting_transform(form)
                .ok_or(ScriptError::MissingReference)?
                .rotation
        };
        let degrees = 180.0 / std::f32::consts::PI;

        Ok(ScriptAngles {
            x: f64::from(rotation.pitch) * f64::from(degrees),
            y: f64::from(rotation.roll) * f64::from(degrees),
            z: f64::from(rotation.yaw) * f64::from(degrees),
        })
    }

    fn reference_form_type_id(&self, form: FormId) -> Result<u32, ScriptError> {
        if form == PLAYER_REFERENCE {
            // The player has no base record; report the NPC_ form type.
            return Ok(42);
        }

        let base = reference_base(self.world, form)?.ok_or(ScriptError::MissingReference)?;

        self.world
            .form_type_id(base)
            .ok_or(ScriptError::MissingReference)
    }

    fn reference_form_type_signature(&self, form: FormId) -> Result<&'static str, ScriptError> {
        if form == PLAYER_REFERENCE {
            // The player has no base record; report the NPC_ signature.
            return Ok("NPC_");
        }

        let base = reference_base(self.world, form)?.ok_or(ScriptError::MissingReference)?;

        self.world
            .form_type_signature(base)
            .ok_or(ScriptError::MissingReference)
    }

    fn in_form_list(&self, owner: FormId, list: FormId) -> Result<bool, ScriptError> {
        let Some(base) = reference_base(self.world, owner)? else {
            return Ok(false);
        };
        let Some(entries) = self.world.form_list_by_form(list) else {
            return Ok(false);
        };

        Ok(entries.forms.contains(&base))
    }

    fn destroyed(&self, form: FormId) -> Result<bool, ScriptError> {
        require_target(self.world, form)?;

        let override_value = self
            .shared
            .reference_state
            .references
            .get(&form)
            .and_then(|state| state.destroyed);

        Ok(override_value.unwrap_or(false))
    }

    fn default_open(&self, form: FormId) -> Result<bool, ScriptError> {
        if let Some(open) = self
            .shared
            .reference_state
            .references
            .get(&form)
            .and_then(|state| state.default_open)
        {
            return Ok(open);
        }

        if form == PLAYER_REFERENCE {
            return Ok(false);
        }

        let defaults = RecordDefaults::read(self.world, form)?;

        Ok(defaults.open_by_default)
    }

    fn open_state(&self, form: FormId) -> Result<u8, ScriptError> {
        if let Some(state) = self
            .shared
            .reference_state
            .references
            .get(&form)
            .and_then(|state| state.open_state)
        {
            return Ok(state);
        }

        if form == PLAYER_REFERENCE {
            return Ok(0);
        }

        let open = RecordDefaults::read(self.world, form)?.open_by_default;

        Ok(if open { 2 } else { 0 })
    }

    fn locked(&self, form: FormId) -> Result<i32, ScriptError> {
        let Some(lock) = self.lock_state(form)? else {
            return Ok(0);
        };

        if lock.broken_stage != 0 {
            Ok(2)
        } else if lock.locked {
            Ok(1)
        } else {
            Ok(0)
        }
    }

    fn lock_level(&self, form: FormId) -> Result<i32, ScriptError> {
        Ok(self
            .lock_state(form)?
            .map_or(0, |lock| i32::from(lock.level)))
    }

    fn lock_broken(&self, form: FormId) -> Result<bool, ScriptError> {
        Ok(self
            .lock_state(form)?
            .is_some_and(|lock| lock.broken_stage != 0))
    }

    fn persistent_ref_count(&self) -> Result<usize, ScriptError> {
        Ok(self.world.persistent_reference_count())
    }

    fn player_in_region(&self, region: FormId) -> Result<bool, ScriptError> {
        let Some(cell) = self
            .view
            .player_cell
            .and_then(|cell| self.world.cell_by_id(cell))
        else {
            return Ok(false);
        };
        let Some(space) = self.world.cell(cell).and_then(|cell| cell.worldspace()) else {
            return Ok(false);
        };
        let Some(space_id) = self.world.form_data(space).map(|form| form.id()) else {
            return Ok(false);
        };
        let Some(handle) = self.world.form(region) else {
            return Ok(false);
        };
        let Some(value) = self.world.region_data(handle) else {
            return Ok(false);
        };
        let point = RegionPoint {
            x: self.view.feet.x,
            y: self.view.feet.y,
        };

        Ok(value.worldspace == Some(space_id) && value.contains(point))
    }

    fn reference_owner(&self, form: FormId) -> Result<Option<FormId>, ScriptError> {
        if form != PLAYER_REFERENCE {
            require_reference(self.world, form)?;
        }

        Ok(self.world.reference_owner(form))
    }

    fn cell_owner(&self, cell: FormId) -> Result<Option<FormId>, ScriptError> {
        let handle = self
            .world
            .cell_by_id(cell)
            .ok_or(ScriptError::MissingReference)?;

        Ok(self.world.cell_owner(handle))
    }

    fn is_in_my_owned_cell(&self, form: FormId) -> Result<bool, ScriptError> {
        in_my_owned_cell(self.world, self.shared, self.view, form)
    }
}
