//! World and reference host operations for script commands.

mod edit;
mod query;
pub(crate) mod support;

use openfnv_core::{FormId, Position};

use super::ScriptAngles;
use crate::error::ScriptError;

/// Combined world host surface implemented by adapters.
pub trait WorldHost: WorldQueryHost + WorldEditHost {}

impl<T: WorldQueryHost + WorldEditHost> WorldHost for T {}

/// World queries and reference state reads available to script commands.
pub trait WorldQueryHost {
    /// Returns the frame delta in seconds for per-second script actions.
    fn frame_delta(&self) -> f32;

    /// Reports whether two references share the same parent cell.
    fn same_cell(&self, owner: FormId, target: FormId) -> Result<bool, ScriptError>;

    /// Reports whether a reference's cell has the same name as a loaded cell.
    fn in_cell_named(&self, reference: Option<FormId>, cell: FormId) -> Result<bool, ScriptError>;

    /// Reports whether a reference is in the supplied worldspace.
    fn in_worldspace(&self, owner: FormId, worldspace: FormId) -> Result<bool, ScriptError>;

    /// Reports whether a reference instantiates the supplied base form.
    fn reference_base_is(&self, owner: FormId, base: FormId) -> Result<bool, ScriptError>;

    /// Returns a reference's linked reference form when present.
    fn reference_linked_ref(&self, form: FormId) -> Result<Option<FormId>, ScriptError>;

    /// Returns a reference's enable-state parent form when present.
    fn reference_parent_ref(&self, form: FormId) -> Result<Option<FormId>, ScriptError>;

    /// Returns the heading angle to a target in degrees.
    fn heading_angle(&self, owner: FormId, target: FormId) -> Result<f64, ScriptError>;

    /// Returns a reference's initial position.
    fn starting_position(&self, form: FormId) -> Result<Position, ScriptError>;

    /// Returns a reference's initial rotation angles in degrees.
    fn starting_angles(&self, form: FormId) -> Result<ScriptAngles, ScriptError>;

    /// Returns the engine form type code of a reference's base form.
    fn reference_form_type_id(&self, form: FormId) -> Result<u32, ScriptError>;

    /// Returns the record signature of a reference's base form.
    fn reference_form_type_signature(&self, form: FormId) -> Result<&'static str, ScriptError>;

    /// Returns whether a reference's base form is in one form list.
    fn in_form_list(&self, owner: FormId, list: FormId) -> Result<bool, ScriptError>;

    /// Returns whether a reference is marked destroyed.
    fn destroyed(&self, form: FormId) -> Result<bool, ScriptError>;

    /// Returns whether a reference is open by default.
    fn default_open(&self, form: FormId) -> Result<bool, ScriptError>;

    /// Returns a reference's open-close state code.
    fn open_state(&self, form: FormId) -> Result<u8, ScriptError>;

    /// Returns a reference's access state: zero unlocked, one locked, two broken.
    fn locked(&self, form: FormId) -> Result<i32, ScriptError>;

    /// Returns a reference's raw lock level.
    fn lock_level(&self, form: FormId) -> Result<i32, ScriptError>;

    /// Returns whether a reference's lock is broken.
    fn lock_broken(&self, form: FormId) -> Result<bool, ScriptError>;

    /// Counts persistent references in the loaded world.
    fn persistent_ref_count(&self) -> Result<usize, ScriptError>;

    /// Reports whether the player currently occupies a region.
    fn player_in_region(&self, region: FormId) -> Result<bool, ScriptError>;

    /// Returns a reference's effective direct owner when present.
    fn reference_owner(&self, _form: FormId) -> Result<Option<FormId>, ScriptError> {
        Ok(None)
    }

    /// Returns a cell's effective owner when present.
    fn cell_owner(&self, _cell: FormId) -> Result<Option<FormId>, ScriptError> {
        Ok(None)
    }

    /// Returns whether an actor is in a cell owned by that actor.
    fn is_in_my_owned_cell(&self, _form: FormId) -> Result<bool, ScriptError> {
        Ok(false)
    }
}

/// World edits and reference lifecycle operations available to script commands.
pub trait WorldEditHost {
    /// Sets or clears a reference's destroyed state.
    fn set_destroyed(&mut self, form: FormId, destroyed: bool) -> Result<(), ScriptError>;

    /// Clears a reference's destruction override.
    fn clear_destruction(&mut self, form: FormId) -> Result<(), ScriptError>;

    /// Sets whether a reference is open by default and applies its open state.
    fn set_default_open(&mut self, form: FormId, open: bool) -> Result<(), ScriptError>;

    /// Sets a reference open or closed.
    fn set_open_state(&mut self, form: FormId, open: bool) -> Result<(), ScriptError>;

    /// Locks a reference at an optional new level.
    fn lock_reference(
        &mut self,
        form: FormId,
        level: i32,
        as_owner: bool,
    ) -> Result<(), ScriptError>;

    /// Unlocks a reference.
    fn unlock_reference(&mut self, form: FormId, as_owner: bool) -> Result<(), ScriptError>;

    /// Spawns dynamic references at the owner and returns the last FormID.
    fn spawn_at_me(
        &mut self,
        owner: FormId,
        base: FormId,
        count: i32,
        distance: i32,
        direction: i32,
        health_percent: Option<f32>,
    ) -> Result<FormId, ScriptError>;

    /// Removes items from an owner and drops matching references.
    fn drop_item(&mut self, owner: FormId, item: FormId, count: i32) -> Result<(), ScriptError>;

    /// Removes or marks a reference for deletion.
    fn delete_reference(&mut self, form: FormId) -> Result<(), ScriptError>;

    /// Changes a cell's public-place flag.
    fn set_cell_public(&mut self, cell: FormId, public: bool) -> Result<(), ScriptError>;

    /// Appends a form to a form list.
    fn add_form_to_form_list(&mut self, list: FormId, form: FormId) -> Result<(), ScriptError>;

    /// Appends an item entry to a leveled item list.
    fn add_item_to_leveled_list(
        &mut self,
        list: FormId,
        item: FormId,
        level: i32,
        count: i32,
        health_percent: f32,
    ) -> Result<(), ScriptError>;

    /// Remaps one water type form to another.
    fn remap_water_type(&mut self, source: FormId, target: FormId) -> Result<(), ScriptError>;

    /// Records the last exterior door activated by the player.
    fn set_last_exterior_door(&mut self, door: FormId) -> Result<(), ScriptError>;

    /// Sets a reference's runtime owner override.
    fn set_reference_owner(&mut self, form: FormId, owner: FormId) -> Result<(), ScriptError>;

    /// Clears a reference's ownership.
    fn clear_reference_owner(&mut self, form: FormId) -> Result<(), ScriptError>;

    /// Sets a cell's runtime owner override.
    fn set_cell_owner(&mut self, cell: FormId, owner: FormId) -> Result<(), ScriptError>;
}
