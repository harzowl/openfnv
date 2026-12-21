//! Actor essential, death, perk and flag edit implementation.

use openfnv_core::FormId;
use openfnv_data::ActorValue;

use super::super::super::error::ScriptError;
use super::support::{condition_values, maximum_value, require_actor, target_is_actor};
use super::{ActorStateEditHost, HostAdapter, PLAYER_REFERENCE};

impl crate::state::SharedState {
    /// Returns one reference's stored essential override when it has been set.
    pub(crate) fn essential_override(&self, form: FormId) -> Option<bool> {
        self.actor_state
            .actors
            .get(&form)
            .and_then(|state| state.essential_override)
    }

    /// Stores one disposition override on an actor.
    pub(crate) fn store_disposition(&mut self, form: FormId, target: FormId, value: i32) {
        self.actor_state
            .actors
            .entry(form)
            .or_default()
            .dispositions
            .insert(target, value);
    }

    /// Returns current actor-value layers for one actor value.
    pub(crate) fn value_layers(
        &self,
        form: FormId,
        value: ActorValue,
    ) -> crate::actor_state::ActorValueLayers {
        let state = self.actor_state.actors.get(&form);
        let base = state
            .and_then(|state| state.values.get(&value.index()))
            .and_then(|layers| layers.base);
        let permanent = state
            .map(|state| state.existing_layers(value).permanent)
            .unwrap_or(0.0);
        let damage = state
            .map(|state| state.existing_layers(value).damage)
            .unwrap_or(0.0);

        crate::actor_state::ActorValueLayers {
            base,
            permanent,
            damage,
        }
    }
}

impl ActorStateEditHost for HostAdapter<'_> {
    fn set_actor_base_essential(
        &mut self,
        base: FormId,
        essential: bool,
    ) -> Result<(), ScriptError> {
        if base.raw() == 0 || !self.world.set_actor_base_essential(base, essential) {
            return Err(ScriptError::MissingReference);
        }

        Ok(())
    }

    fn set_actor_ref_essential(
        &mut self,
        form: FormId,
        essential: bool,
    ) -> Result<(), ScriptError> {
        if !require_actor(self.world, form)? {
            return Ok(());
        }

        self.shared
            .actor_state
            .actors
            .entry(form)
            .or_default()
            .essential_override = Some(essential);

        Ok(())
    }

    fn kill_actor(&mut self, form: FormId, killer: Option<FormId>) -> Result<(), ScriptError> {
        if !require_actor(self.world, form)? || self.invulnerable(form) {
            return Ok(());
        }

        self.mark_dead(form, killer);

        Ok(())
    }

    fn kill_all_actors(&mut self, killer: Option<FormId>) -> Result<(), ScriptError> {
        let mut actors: Vec<FormId> = self
            .world
            .references()
            .filter_map(|entry| {
                let form = self.world.form_data(entry.reference.form())?.id();

                target_is_actor(self.world, form).then_some(form)
            })
            .collect();

        if target_is_actor(self.world, PLAYER_REFERENCE) {
            actors.push(PLAYER_REFERENCE);
        }

        for actor in actors {
            self.kill_actor(actor, killer)?;
        }

        Ok(())
    }

    fn resurrect_actor(&mut self, form: FormId) -> Result<(), ScriptError> {
        let Some(state) = self.editable_actor(form)? else {
            return Ok(());
        };
        state.dead = false;
        state.dead_at = None;
        state.killer = None;
        state.cause_of_death = None;
        state.unconscious = false;

        for &value in condition_values() {
            state.layers(value).damage = 0.0;
        }

        Ok(())
    }

    fn add_perk(&mut self, form: FormId, perk: FormId) -> Result<u8, ScriptError> {
        if !require_actor(self.world, form)? || self.world.form(perk).is_none() {
            return Ok(0);
        }

        let max_rank = self
            .world
            .perk_by_form(perk)
            .map_or(1, |record| record.max_rank());
        let state = self.shared.actor_state.actors.entry(form).or_default();
        let current = state.perks.get(&perk).copied().unwrap_or(0);

        if current >= max_rank {
            return Ok(current);
        }

        let next = current.saturating_add(1);
        state.perks.insert(perk, next);

        Ok(next)
    }

    fn remove_perk(&mut self, form: FormId, perk: FormId) -> Result<(), ScriptError> {
        if let Some(state) = self.editable_actor(form)? {
            state.perks.remove(&perk);
        }

        Ok(())
    }

    fn set_unconscious(&mut self, form: FormId, value: bool) -> Result<(), ScriptError> {
        self.set_actor_flag(form, |state| state.unconscious = value)
    }

    fn set_ignore_friendly_hits(&mut self, form: FormId, value: bool) -> Result<(), ScriptError> {
        self.set_actor_flag(form, |state| state.ignore_friendly_hits = value)
    }

    fn set_teammate(&mut self, form: FormId, value: bool) -> Result<(), ScriptError> {
        self.set_actor_flag(form, |state| state.teammate = value)
    }

    fn set_ignore_crime(&mut self, form: FormId, value: bool) -> Result<(), ScriptError> {
        self.set_actor_flag(form, |state| state.ignore_crime = value)
    }

    fn set_sneaking(&mut self, form: FormId, value: bool) -> Result<(), ScriptError> {
        self.set_actor_flag(form, |state| state.sneaking = value)
    }

    fn set_actor_full_name(&mut self, form: FormId, name: String) -> Result<(), ScriptError> {
        self.set_actor_flag(form, |state| state.full_name = Some(name.clone()))
    }

    fn toggle_invulnerable(&mut self) -> Result<bool, ScriptError> {
        // TODO(#483): confirm whether god and demigod modes need distinct survival effects.
        let state = self
            .shared
            .actor_state
            .actors
            .entry(PLAYER_REFERENCE)
            .or_default();
        state.invulnerable = !state.invulnerable;

        Ok(state.invulnerable)
    }
}

impl HostAdapter<'_> {
    /// Returns mutable state for one validated actor reference.
    fn editable_actor(
        &mut self,
        form: FormId,
    ) -> Result<Option<&mut super::super::super::actor_state::ActorState>, ScriptError> {
        if !require_actor(self.world, form)? {
            return Ok(None);
        }

        Ok(Some(
            self.shared.actor_state.actors.entry(form).or_default(),
        ))
    }

    /// Applies one boolean flag edit to a validated actor.
    fn set_actor_flag(
        &mut self,
        form: FormId,
        update: impl FnOnce(&mut super::super::super::actor_state::ActorState),
    ) -> Result<(), ScriptError> {
        if require_actor(self.world, form)? {
            update(self.shared.actor_state.actors.entry(form).or_default());
        }

        Ok(())
    }

    /// Returns whether an actor is currently protected from death.
    pub(super) fn invulnerable(&self, form: FormId) -> bool {
        self.shared
            .actor_state
            .actors
            .get(&form)
            .is_some_and(|state| state.invulnerable)
    }

    /// Marks an actor dead and records the clock and optional killer.
    pub(super) fn mark_dead(&mut self, form: FormId, killer: Option<FormId>) {
        let health_max = maximum_value(self.world, self.shared, form, ActorValue::Health);
        let state = self.shared.actor_state.actors.entry(form).or_default();
        let layers = state.layers(ActorValue::Health);
        layers.damage = health_max.max(layers.damage);
        state.dead = true;
        state.dead_at = Some(self.view.game_time.hours());
        state.killer = killer.filter(|form| form.raw() != 0);

        // TODO(#483): confirm scripted cause-of-death codes against the retail oracle.
        state.cause_of_death = Some(0);
        state.unconscious = false;
    }
}
