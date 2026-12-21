//! World edit implementation for the script host adapter.

use openfnv_core::FormId;
use openfnv_data::ActorValue;

use super::super::super::error::ScriptError;
use super::super::super::state::LockState;
use super::super::{HostAdapter, InventoryHost, PLAYER_REFERENCE};
use super::WorldEditHost;
use super::support::{SPAWN_RING_STEP, require_target, spawn_position};
use crate::host::actor::support as actor_support;

impl HostAdapter<'_> {
    /// Returns mutable runtime override state for one target reference.
    fn reference_edit_state(&mut self, form: FormId) -> &mut crate::state::ReferenceState {
        self.shared
            .reference_state
            .references
            .entry(form)
            .or_default()
    }
}

impl WorldEditHost for HostAdapter<'_> {
    fn set_destroyed(&mut self, form: FormId, destroyed: bool) -> Result<(), ScriptError> {
        require_target(self.world, form)?;

        // TODO(#417): swap destruction meshes and effects when the renderer owns destruction visuals.
        self.reference_edit_state(form).destroyed = Some(destroyed);

        Ok(())
    }

    fn clear_destruction(&mut self, form: FormId) -> Result<(), ScriptError> {
        require_target(self.world, form)?;

        if let Some(state) = self.shared.reference_state.references.get_mut(&form) {
            state.destroyed = None;
        }

        Ok(())
    }

    fn set_default_open(&mut self, form: FormId, open: bool) -> Result<(), ScriptError> {
        require_target(self.world, form)?;

        let state = self
            .shared
            .reference_state
            .references
            .entry(form)
            .or_default();
        state.default_open = Some(open);
        state.open_state = Some(if open { 2 } else { 0 });

        Ok(())
    }

    fn set_open_state(&mut self, form: FormId, open: bool) -> Result<(), ScriptError> {
        require_target(self.world, form)?;

        // TODO(#417): play open and close animations when the renderer tracks them.
        self.reference_edit_state(form).open_state = Some(if open { 2 } else { 0 });

        Ok(())
    }

    fn lock_reference(
        &mut self,
        form: FormId,
        level: i32,
        as_owner: bool,
    ) -> Result<(), ScriptError> {
        require_target(self.world, form)?;

        let current = self.lock_state(form)?;
        let mut next = current.unwrap_or(LockState {
            level: 0,
            locked: false,
            broken_stage: 0,
        });

        if level != 0 {
            next.level = level.clamp(0, 255) as u8;
        }

        next.locked = true;
        self.shared
            .reference_state
            .references
            .entry(form)
            .or_default()
            .lock = Some(next);

        if as_owner {
            self.set_connected_cells_public(form, false);
        }

        Ok(())
    }

    fn unlock_reference(&mut self, form: FormId, as_owner: bool) -> Result<(), ScriptError> {
        require_target(self.world, form)?;

        if let Some(mut lock) = self.lock_state(form)? {
            lock.locked = false;
            lock.broken_stage = 0;
            self.shared
                .reference_state
                .references
                .entry(form)
                .or_default()
                .lock = Some(lock);

            if as_owner {
                self.set_connected_cells_public(form, true);
            }
        }

        Ok(())
    }

    fn spawn_at_me(
        &mut self,
        caller: FormId,
        object: FormId,
        amount: i32,
        offset: i32,
        mode: i32,
        health: Option<f32>,
    ) -> Result<FormId, ScriptError> {
        if amount <= 0 || self.world.form(object).is_none() {
            return Ok(FormId::from_raw(0));
        }

        let Some(placement) = self.owner_placement(caller)? else {
            return Ok(FormId::from_raw(0));
        };
        let start_angle = (self.shared.clock.random.unsigned_below(1_000_000) as f32 / 1_000_000.0)
            * SPAWN_RING_STEP;
        let mut last = FormId::from_raw(0);

        for index in 0..amount {
            let position = spawn_position(&placement.transform, index, offset, mode, start_angle);
            let spawn_transform =
                openfnv_data::Transform::new(position, placement.transform.rotation);
            let Ok(handle) =
                self.world
                    .spawn_reference(object, placement.cell, spawn_transform, 1.0)
            else {
                return Ok(FormId::from_raw(0));
            };
            let Some(id) = self
                .world
                .reference(handle)
                .and_then(|reference| self.world.form_data(reference.form()))
                .map(|form| form.id())
            else {
                return Ok(FormId::from_raw(0));
            };
            last = id;

            if let Some(health) = health {
                self.shared
                    .reference_state
                    .references
                    .entry(id)
                    .or_default()
                    .health = Some(health);
                apply_spawn_health(self, id, health);
            }
        }

        Ok(last)
    }

    fn drop_item(&mut self, owner: FormId, item: FormId, count: i32) -> Result<(), ScriptError> {
        let removed = <Self as InventoryHost>::remove_item(self, owner, item, count)?;

        if removed > 0 && self.world.form(item).is_some() {
            self.spawn_at_me(owner, item, removed, 0, 0, None)?;
        }

        Ok(())
    }

    fn delete_reference(&mut self, form: FormId) -> Result<(), ScriptError> {
        if form == PLAYER_REFERENCE {
            return Ok(());
        }

        self.world.delete_reference(form);
        self.shared.reference_state.references.remove(&form);

        Ok(())
    }

    fn set_cell_public(&mut self, cell: FormId, public: bool) -> Result<(), ScriptError> {
        if let Some(handle) = self.world.cell_by_id(cell) {
            self.world.set_cell_public(handle, public);
        }

        Ok(())
    }

    fn add_form_to_form_list(&mut self, list: FormId, form: FormId) -> Result<(), ScriptError> {
        if self.world.form(form).is_some() {
            self.world.add_form_to_form_list(list, form);
        }

        Ok(())
    }

    fn add_item_to_leveled_list(
        &mut self,
        list: FormId,
        item: FormId,
        level: i32,
        count: i32,
        health_percent: f32,
    ) -> Result<(), ScriptError> {
        if self.world.form(item).is_some() {
            self.world.add_leveled_item_entry(
                list,
                level.clamp(i32::from(i16::MIN), i32::from(i16::MAX)) as i16,
                item,
                count.clamp(i32::from(i16::MIN), i32::from(i16::MAX)) as i16,
                health_percent,
            );
        }

        Ok(())
    }

    fn remap_water_type(&mut self, source: FormId, target: FormId) -> Result<(), ScriptError> {
        self.world.set_water_remap(source, target);

        Ok(())
    }

    fn set_last_exterior_door(&mut self, door: FormId) -> Result<(), ScriptError> {
        // TODO(#416): update the world-map root space once the map UI consumes this state.
        self.shared.reference_state.last_exterior_door =
            (door.raw() != 0 && self.world.form(door).is_some()).then_some(door);

        Ok(())
    }

    fn set_reference_owner(&mut self, form: FormId, owner: FormId) -> Result<(), ScriptError> {
        require_target(self.world, form)?;
        self.world.set_reference_owner(form, Some(owner));

        Ok(())
    }

    fn clear_reference_owner(&mut self, form: FormId) -> Result<(), ScriptError> {
        require_target(self.world, form)?;
        self.world.set_reference_owner(form, None);

        Ok(())
    }

    fn set_cell_owner(&mut self, cell: FormId, owner: FormId) -> Result<(), ScriptError> {
        let handle = self
            .world
            .cell_by_id(cell)
            .ok_or(ScriptError::MissingReference)?;

        if !self.world.set_cell_owner(handle, owner) {
            return Err(ScriptError::MissingReference);
        }

        Ok(())
    }
}

impl HostAdapter<'_> {
    /// Updates temporary public state on owned cells connected through a load door.
    fn set_connected_cells_public(&mut self, form: FormId, public: bool) {
        let cells = {
            let Some(placed) = self.reference_of(form) else {
                return;
            };
            let Some(link) = placed.reference.data().teleport else {
                return;
            };
            let source = placed.reference.cell();
            let destination = self
                .world
                .form(link.door)
                .and_then(|handle| self.world.reference_by_form(handle))
                .and_then(|handle| self.world.reference(handle))
                .map(openfnv_world::Reference::cell);
            let mut cells = vec![source];

            if let Some(destination) = destination
                && destination != source
            {
                cells.push(destination);
            }

            cells.retain(|cell| self.world.cell_owner(*cell).is_some());

            cells
        };

        for cell in cells {
            self.world.set_cell_temp_public(cell, public);
        }
    }
}

/// Applies a spawn health percentage to one spawned actor's damage layer.
fn apply_spawn_health(host: &mut HostAdapter<'_>, form: FormId, health: f32) {
    if !host.world.reference_is_actor(form) || !health.is_finite() {
        return;
    }

    let maximum = actor_support::maximum_value(host.world, host.shared, form, ActorValue::Health);

    if maximum <= 0.0 {
        return;
    }

    let ratio = (health / 100.0).clamp(0.0, 1.0);
    let damage = maximum * (1.0 - ratio);
    host.shared
        .actor_state
        .actors
        .entry(form)
        .or_default()
        .layers(ActorValue::Health)
        .damage = damage;
}
