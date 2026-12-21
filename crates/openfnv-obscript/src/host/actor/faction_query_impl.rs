//! Actor faction, disposition, perk and flag query implementation.

use std::collections::BTreeMap;

use openfnv_core::FormId;
use openfnv_data::ActorValue;

use super::super::super::error::ScriptError;
use super::query_support::{crime_total, same_faction};
use super::support::{
    actor_pair, alignment_for_karma, both_actors, current_value, disposition, faction_map,
    faction_rank as rank_in, friend_threshold, require_actor,
};
use super::{ActorFactionQueryHost, HostAdapter, PLAYER_REFERENCE};

impl HostAdapter<'_> {
    /// Returns runtime faction state for one form when it exists.
    fn faction_state(&self, faction: FormId) -> Option<&crate::actor_state::FactionRuntimeState> {
        self.shared.actor_state.faction_states.get(&faction)
    }

    /// Returns runtime actor state for one form when it exists.
    fn actor_state_entry(&self, form: FormId) -> Option<&crate::actor_state::ActorState> {
        self.shared.actor_state.actors.get(&form)
    }
}

impl ActorFactionQueryHost for HostAdapter<'_> {
    fn faction_rank(&self, form: FormId, faction: FormId) -> Result<i32, ScriptError> {
        if !require_actor(self.world, form)? || faction.raw() == 0 {
            return Ok(-1);
        }

        Ok(rank_in(self.world, self.shared, form, faction))
    }

    fn same_faction(&self, left: FormId, right: FormId) -> Result<bool, ScriptError> {
        Ok(both_actors(self.world, left, right) && same_faction(self, left, right))
    }

    fn same_faction_as_pc(&self, form: FormId) -> Result<bool, ScriptError> {
        self.same_faction(form, PLAYER_REFERENCE)
    }

    fn pc_in_faction(&self, faction: FormId) -> Result<bool, ScriptError> {
        Ok(super::support::in_faction(
            self.world,
            self.shared,
            PLAYER_REFERENCE,
            faction,
        ))
    }

    fn disposition(&self, form: FormId, target: FormId) -> Result<i32, ScriptError> {
        if !actor_pair(self.world, form, target)? {
            return Ok(0);
        }

        Ok(disposition(self.world, self.shared, form, target))
    }

    fn has_friend_disposition(&self, form: FormId) -> Result<bool, ScriptError> {
        if !require_actor(self.world, form)? {
            return Ok(false);
        }

        Ok(disposition(self.world, self.shared, form, PLAYER_REFERENCE)
            >= friend_threshold(self.world))
    }

    fn perk_rank(&self, form: FormId, perk: FormId) -> Result<u8, ScriptError> {
        if !require_actor(self.world, form)? {
            return Ok(0);
        }

        Ok(self
            .shared
            .actor_state
            .actors
            .get(&form)
            .and_then(|state| state.perks.get(&perk))
            .copied()
            .unwrap_or(0))
    }

    fn is_alignment(&self, form: FormId, alignment: i32) -> Result<bool, ScriptError> {
        if !require_actor(self.world, form)? {
            return Ok(false);
        }

        let karma = current_value(self.world, self.shared, form, ActorValue::Karma);

        Ok(alignment_for_karma(self.world, karma) == alignment)
    }

    fn faction_reaction(&self, faction: FormId, target: FormId) -> Result<i32, ScriptError> {
        if !reactable(faction, target) {
            return Ok(0);
        }

        Ok(
            match stored_reaction(&self.shared.actor_state.faction_reactions, faction, target) {
                Some(value) => value,
                None => self
                    .world
                    .faction_record_relation(faction, target)
                    .map_or(0, |relation| relation.modifier),
            },
        )
    }

    fn faction_fight_reaction(
        &self,
        first_faction: FormId,
        other_faction: FormId,
    ) -> Result<i32, ScriptError> {
        if !reactable(first_faction, other_faction) {
            return Ok(0);
        }

        Ok(
            match stored_reaction(
                &self.shared.actor_state.faction_fight_reactions,
                first_faction,
                other_faction,
            ) {
                Some(value) => value,
                None => self
                    .world
                    .faction_record_relation(first_faction, other_faction)
                    .map_or(0, |relation| relation.fight_reaction.raw() as i32),
            },
        )
    }

    fn faction_relation(&self, source: FormId, other: FormId) -> Result<i32, ScriptError> {
        if !actor_pair(self.world, source, other)? {
            return Ok(0);
        }

        let left = faction_map(self.world, self.shared, source);
        let right = faction_map(self.world, self.shared, other);

        for left_faction in left.keys() {
            for right_faction in right.keys() {
                let reaction = self.faction_fight_reaction(*left_faction, *right_faction)?;

                if reaction != 0 {
                    return Ok(reaction);
                }
            }
        }

        Ok(0)
    }

    fn pc_expelled(&self, faction: FormId) -> Result<bool, ScriptError> {
        Ok(self
            .faction_state(faction)
            .is_some_and(|state| state.pc_expelled))
    }

    fn pc_faction_murder(&self, faction: FormId) -> Result<bool, ScriptError> {
        Ok(self
            .faction_state(faction)
            .is_some_and(|state| state.pc_murder))
    }

    fn pc_enemy_of_faction(&self, faction: FormId) -> Result<bool, ScriptError> {
        Ok(self
            .faction_state(faction)
            .is_some_and(|state| state.pc_enemy || state.player_enemy_flag))
    }

    fn pc_faction_attack(&self, faction: FormId) -> Result<bool, ScriptError> {
        Ok(self
            .faction_state(faction)
            .is_some_and(|state| state.pc_attack))
    }

    fn major_crime_count(&self, form: FormId) -> Result<i32, ScriptError> {
        crime_count_for(self, form, true)
    }

    fn minor_crime_count(&self, form: FormId) -> Result<i32, ScriptError> {
        crime_count_for(self, form, false)
    }

    fn unconscious(&self, form: FormId) -> Result<bool, ScriptError> {
        Ok(self
            .actor_state_entry(form)
            .is_some_and(|state| state.unconscious))
    }

    fn ignore_friendly_hits(&self, form: FormId) -> Result<bool, ScriptError> {
        Ok(self
            .actor_state_entry(form)
            .is_some_and(|state| state.ignore_friendly_hits))
    }

    fn friend_hits(&self, form: FormId) -> Result<i32, ScriptError> {
        Ok(self
            .actor_state_entry(form)
            .map_or(0, |state| state.friend_hits))
    }

    fn teammate(&self, form: FormId) -> Result<bool, ScriptError> {
        Ok(self
            .actor_state_entry(form)
            .is_some_and(|state| state.teammate))
    }

    fn teammate_count(&self) -> Result<i32, ScriptError> {
        let count = self
            .shared
            .actor_state
            .actors
            .values()
            .filter(|state| state.teammate)
            .count();

        Ok(i32::try_from(count).unwrap_or(i32::MAX))
    }

    fn is_sneaking(&self, form: FormId) -> Result<bool, ScriptError> {
        if !require_actor(self.world, form)? {
            return Ok(false);
        }

        Ok(self
            .actor_state_entry(form)
            .is_some_and(|state| state.sneaking))
    }

    fn ignore_crime(&self, form: FormId) -> Result<bool, ScriptError> {
        Ok(self
            .actor_state_entry(form)
            .is_some_and(|state| state.ignore_crime))
    }

    fn is_actor_evil(&self, form: FormId) -> Result<bool, ScriptError> {
        if !require_actor(self.world, form)? {
            return Ok(false);
        }

        Ok(faction_map(self.world, self.shared, form)
            .keys()
            .any(|faction| {
                self.world
                    .faction_by_form(*faction)
                    .is_some_and(|record| record.is_evil())
            }))
    }
}

/// Returns whether both faction arguments are non-zero forms.
fn reactable(faction: FormId, target: FormId) -> bool {
    faction.raw() != 0 && target.raw() != 0
}

/// Looks up one sparse runtime faction reaction override.
fn stored_reaction(
    table: &BTreeMap<FormId, BTreeMap<FormId, i32>>,
    faction: FormId,
    target: FormId,
) -> Option<i32> {
    table
        .get(&faction)
        .and_then(|map| map.get(&target))
        .copied()
}

/// Validates an actor and totals one crime category across its factions.
fn crime_count_for(host: &HostAdapter<'_>, form: FormId, major: bool) -> Result<i32, ScriptError> {
    if !require_actor(host.world, form)? {
        return Ok(0);
    }

    Ok(crime_total(host, form, major))
}
