//! Actor identity, value, level and death query implementation.

use openfnv_core::FormId;
use openfnv_data::{ActorBase, ActorValue, Race};
use openfnv_world::World;

use super::super::super::error::ScriptError;
use super::query_support::actor_is_female;
use super::support::{
    actor_base, actor_level_for, base_with_override, both_actors, current_value, dead_count_value,
    is_dead as actor_is_dead, percentage, permanent_value, require_actor,
};
use super::{ActorQueryHost, HostAdapter, PLAYER_REFERENCE};

impl ActorQueryHost for HostAdapter<'_> {
    fn is_actor(&self, form: FormId) -> Result<bool, ScriptError> {
        require_actor(self.world, form)
    }

    fn is_creature(&self, form: FormId) -> Result<bool, ScriptError> {
        base_matches(self.world, form, |base| {
            base.creature.creature_type.is_some()
        })
    }

    fn is_creature_type(&self, form: FormId, kind: i32) -> Result<bool, ScriptError> {
        if kind < 0 {
            return Ok(false);
        }

        base_matches(self.world, form, |base| {
            base.creature
                .creature_type
                .is_some_and(|value| i32::from(value) == kind)
        })
    }

    fn is_child(&self, form: FormId) -> Result<bool, ScriptError> {
        self.race_matches(form, |race| race.is_child())
    }

    fn is_playable_race(&self, form: FormId) -> Result<bool, ScriptError> {
        self.race_matches(form, |race| race.is_playable())
    }

    fn is_race(&self, form: FormId, race: FormId) -> Result<bool, ScriptError> {
        base_matches(self.world, form, |base| base.relations.race == Some(race))
    }

    fn is_class(&self, form: FormId, class: FormId) -> Result<bool, ScriptError> {
        base_matches(self.world, form, |base| base.relations.class == Some(class))
    }

    fn is_sex(&self, form: FormId, sex: i32) -> Result<bool, ScriptError> {
        if !require_actor(self.world, form)? {
            return Ok(false);
        }

        Ok(i32::from(actor_is_female(self, form)) == sex)
    }

    fn is_voice_type(&self, form: FormId, voice: FormId) -> Result<bool, ScriptError> {
        base_matches(self.world, form, |base| {
            base.relations.voice_type == Some(voice)
        })
    }

    fn same_race(&self, left: FormId, right: FormId) -> Result<bool, ScriptError> {
        let left_race = actor_base(self.world, left).and_then(|base| base.relations.race);
        let right_race = actor_base(self.world, right).and_then(|base| base.relations.race);

        Ok(both_actors(self.world, left, right) && left_race.is_some() && left_race == right_race)
    }

    fn same_sex(&self, left: FormId, right: FormId) -> Result<bool, ScriptError> {
        Ok(both_actors(self.world, left, right)
            && actor_is_female(self, left) == actor_is_female(self, right))
    }

    fn pc_is_race(&self, race: FormId) -> Result<bool, ScriptError> {
        self.is_race(PLAYER_REFERENCE, race)
    }

    fn pc_is_class(&self, class: FormId) -> Result<bool, ScriptError> {
        self.is_class(PLAYER_REFERENCE, class)
    }

    fn pc_is_sex(&self, sex: i32) -> Result<bool, ScriptError> {
        self.is_sex(PLAYER_REFERENCE, sex)
    }

    fn actor_value(&self, form: FormId, value: ActorValue) -> Result<f32, ScriptError> {
        read_value(self, form, |world, shared| {
            current_value(world, shared, form, value)
        })
    }

    fn base_actor_value(&self, form: FormId, value: ActorValue) -> Result<f32, ScriptError> {
        read_value(self, form, |world, shared| {
            base_with_override(world, shared, form, value)
        })
    }

    fn permanent_actor_value(&self, form: FormId, value: ActorValue) -> Result<f32, ScriptError> {
        read_value(self, form, |world, shared| {
            permanent_value(world, shared, form, value)
        })
    }

    fn health_percentage(&self, form: FormId) -> Result<f32, ScriptError> {
        let stat = ActorValue::Health;

        read_value(self, form, |world, shared| {
            percentage(world, shared, form, stat)
        })
    }

    fn fatigue_percentage(&self, form: FormId) -> Result<f32, ScriptError> {
        let stat = ActorValue::Fatigue;

        read_value(self, form, |world, shared| {
            percentage(world, shared, form, stat)
        })
    }

    fn actor_level(&self, form: FormId) -> Result<i32, ScriptError> {
        if !require_actor(self.world, form)? {
            return Ok(0);
        }

        Ok(actor_level_for(
            self.world,
            self.shared,
            form,
            self.view.player_level,
        ))
    }

    fn is_essential(&self, form: FormId) -> Result<bool, ScriptError> {
        if let Some(base) = self.world.actor_base_by_form(form) {
            return Ok(base.is_essential());
        }

        if !require_actor(self.world, form)? {
            return Ok(false);
        }

        let base_essential = actor_base(self.world, form).is_some_and(|base| base.is_essential());
        let ref_essential = self.shared.essential_override(form).unwrap_or(false);

        Ok(base_essential || ref_essential)
    }

    fn is_actor_ref_essential(&self, form: FormId) -> Result<bool, ScriptError> {
        if !require_actor(self.world, form)? {
            return Ok(false);
        }

        let essential = self.shared.essential_override(form).unwrap_or(false);

        Ok(essential)
    }

    fn is_dead(&self, form: FormId) -> Result<bool, ScriptError> {
        if !require_actor(self.world, form)? {
            return Ok(false);
        }

        Ok(actor_is_dead(self.world, self.shared, form))
    }

    fn dead_count(&self, base: FormId) -> Result<i32, ScriptError> {
        Ok(dead_count_value(self.world, self.shared, base))
    }

    fn time_dead(&self, form: FormId) -> Result<f32, ScriptError> {
        if !require_actor(self.world, form)? {
            return Ok(0.0);
        }

        if !actor_is_dead(self.world, self.shared, form) {
            return Ok(0.0);
        }

        let start = self
            .shared
            .actor_state
            .actors
            .get(&form)
            .and_then(|state| state.dead_at)
            .unwrap_or(0.0);

        Ok((self.view.game_time.hours() - start).max(0.0))
    }

    fn cause_of_death(&self, form: FormId) -> Result<i32, ScriptError> {
        if !require_actor(self.world, form)? {
            return Ok(-1);
        }

        Ok(self
            .shared
            .actor_state
            .actors
            .get(&form)
            .and_then(|state| state.cause_of_death)
            .unwrap_or(-1))
    }

    fn is_killer(&self, target: FormId, killer: FormId) -> Result<bool, ScriptError> {
        if !require_actor(self.world, target)? {
            return Ok(false);
        }

        Ok(self
            .shared
            .actor_state
            .actors
            .get(&target)
            .and_then(|state| state.killer)
            == Some(killer))
    }

    fn killer_in_list(&self, target: FormId, list: FormId) -> Result<bool, ScriptError> {
        if !require_actor(self.world, target)? {
            return Ok(false);
        }

        let Some(killer) = self
            .shared
            .actor_state
            .actors
            .get(&target)
            .and_then(|state| state.killer)
        else {
            return Ok(false);
        };

        Ok(self
            .world
            .form_list_by_form(list)
            .is_some_and(|entries| entries.forms.contains(&killer)))
    }
}

impl HostAdapter<'_> {
    /// Checks one predicate against the actor's race record.
    fn race_matches(
        &self,
        form: FormId,
        check: impl FnOnce(&Race) -> bool,
    ) -> Result<bool, ScriptError> {
        base_matches(self.world, form, |base| {
            base.relations
                .race
                .and_then(|race| self.world.race_by_form(race))
                .is_some_and(check)
        })
    }
}

/// Checks one actor base property after validating the target exists.
fn base_matches(
    world: &World,
    form: FormId,
    check: impl FnOnce(&ActorBase) -> bool,
) -> Result<bool, ScriptError> {
    if !require_actor(world, form)? {
        return Ok(false);
    }

    Ok(actor_base(world, form).is_some_and(check))
}

/// Validates an actor and reads one shared-state actor value.
fn read_value(
    host: &HostAdapter<'_>,
    form: FormId,
    read: impl FnOnce(&World, &super::super::super::state::SharedState) -> f32,
) -> Result<f32, ScriptError> {
    require_actor(host.world, form)?;

    Ok(read(host.world, host.shared))
}
