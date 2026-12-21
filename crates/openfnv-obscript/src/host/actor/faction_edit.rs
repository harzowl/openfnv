//! Actor faction, disposition and reaction edit implementation.

use std::collections::BTreeMap;

use openfnv_core::FormId;
use openfnv_data::FactionReaction;

use super::super::super::actor_state::FactionRuntimeState;
use super::super::super::error::ScriptError;
use super::super::super::state::SharedState;
use super::support::{
    actor_pair, disposition, faction_map, faction_target_ok, friend_threshold, require_actor,
};
use super::{ActorFactionEditHost, ActorFactionQueryHost, HostAdapter, PLAYER_REFERENCE};

impl ActorFactionEditHost for HostAdapter<'_> {
    fn set_faction_rank(
        &mut self,
        form: FormId,
        faction: FormId,
        rank: i32,
    ) -> Result<(), ScriptError> {
        if let Some(map) = editable_factions(self.world, self.shared, form, faction)? {
            map.insert(faction, clamp_rank(rank));
        }

        Ok(())
    }

    fn mod_faction_rank(
        &mut self,
        form: FormId,
        faction: FormId,
        delta: i32,
    ) -> Result<(), ScriptError> {
        let Some(map) = editable_factions(self.world, self.shared, form, faction)? else {
            return Ok(());
        };
        let current = map.get(&faction).copied().map_or(-1, i32::from);
        let next = current.saturating_add(delta);

        if next < 0 {
            map.remove(&faction);
        } else {
            map.insert(faction, clamp_rank(next));
        }

        Ok(())
    }

    fn add_to_faction(
        &mut self,
        form: FormId,
        faction: FormId,
        rank: i32,
    ) -> Result<(), ScriptError> {
        self.set_faction_rank(form, faction, rank)
    }

    fn remove_from_faction(&mut self, form: FormId, faction: FormId) -> Result<(), ScriptError> {
        if let Some(map) = editable_memberships(self.world, self.shared, form)? {
            map.remove(&faction);
        }

        Ok(())
    }

    fn remove_from_all_factions(&mut self, form: FormId) -> Result<(), ScriptError> {
        if let Some(map) = editable_memberships(self.world, self.shared, form)? {
            map.clear();
        }

        Ok(())
    }

    fn set_disposition(
        &mut self,
        form: FormId,
        target: FormId,
        value: i32,
    ) -> Result<i32, ScriptError> {
        if !actor_pair(self.world, form, target)? {
            return Ok(0);
        }

        self.shared.store_disposition(form, target, value);

        Ok(value)
    }

    fn mod_disposition(
        &mut self,
        form: FormId,
        target: FormId,
        delta: i32,
    ) -> Result<i32, ScriptError> {
        if !actor_pair(self.world, form, target)? {
            return Ok(0);
        }

        let current = disposition(self.world, self.shared, form, target);
        let next = current.saturating_add(delta);
        self.shared.store_disposition(form, target, next);

        Ok(next)
    }

    fn friend_disposition_boost(&mut self, form: FormId) -> Result<(), ScriptError> {
        if !require_actor(self.world, form)? {
            return Ok(());
        }

        let threshold = friend_threshold(self.world);
        let current = disposition(self.world, self.shared, form, PLAYER_REFERENCE);

        if current < threshold {
            self.shared
                .store_disposition(form, PLAYER_REFERENCE, threshold);
        }

        Ok(())
    }

    fn set_faction_reaction(
        &mut self,
        faction: FormId,
        target: FormId,
        value: i32,
    ) -> Result<(), ScriptError> {
        if faction.raw() == 0 || target.raw() == 0 {
            return Ok(());
        }

        let map = self
            .shared
            .actor_state
            .faction_reactions
            .entry(faction)
            .or_default();

        if value == 0 {
            map.remove(&target);
        } else {
            map.insert(target, value);
        }

        Ok(())
    }

    fn mod_faction_reaction(
        &mut self,
        faction: FormId,
        target: FormId,
        delta: i32,
    ) -> Result<(), ScriptError> {
        let current = self.faction_reaction(faction, target)?;

        self.set_faction_reaction(faction, target, current.saturating_add(delta))
    }

    fn set_factions_enemy(
        &mut self,
        first: FormId,
        second: FormId,
        first_friend: i32,
        second_friend: i32,
    ) -> Result<(), ScriptError> {
        self.set_reciprocal(first, second, first_friend, second_friend, enemy_or_neutral)
    }

    fn set_factions_ally(
        &mut self,
        left: FormId,
        right: FormId,
        left_friend: i32,
        right_friend: i32,
    ) -> Result<(), ScriptError> {
        self.set_reciprocal(left, right, left_friend, right_friend, ally_or_friend)
    }

    fn set_pc_expelled(&mut self, faction: FormId, value: bool) -> Result<(), ScriptError> {
        update_faction_state(self.shared, faction, |state| state.pc_expelled = value)
    }

    fn set_pc_faction_murder(&mut self, faction: FormId, value: bool) -> Result<(), ScriptError> {
        update_faction_state(self.shared, faction, |state| state.pc_murder = value)
    }

    fn set_pc_enemy_of_faction(&mut self, faction: FormId, value: bool) -> Result<(), ScriptError> {
        update_faction_state(self.shared, faction, |state| state.pc_enemy = value)
    }

    fn set_pc_faction_attack(&mut self, faction: FormId, value: bool) -> Result<(), ScriptError> {
        update_faction_state(self.shared, faction, |state| state.pc_attack = value)
    }
}

impl HostAdapter<'_> {
    /// Stores reciprocal reactions selected by one direction mapper.
    fn set_reciprocal(
        &mut self,
        first: FormId,
        second: FormId,
        first_friend: i32,
        second_friend: i32,
        select: fn(i32) -> FactionReaction,
    ) -> Result<(), ScriptError> {
        self.set_fight_reaction(first, second, select(first_friend));
        self.set_fight_reaction(second, first, select(second_friend));

        Ok(())
    }

    /// Stores one override for a faction-to-faction fight reaction.
    fn set_fight_reaction(&mut self, faction: FormId, target: FormId, reaction: FactionReaction) {
        if faction.raw() == 0 || target.raw() == 0 {
            return;
        }

        let map = self
            .shared
            .actor_state
            .faction_fight_reactions
            .entry(faction)
            .or_default();

        if reaction == FactionReaction::Neutral {
            map.remove(&target);
        } else {
            map.insert(target, reaction.raw() as i32);
        }
    }
}

/// Selects the enemy-direction reaction from an optional neutral flag.
fn enemy_or_neutral(flag: i32) -> FactionReaction {
    if flag != 0 {
        FactionReaction::Neutral
    } else {
        FactionReaction::Enemy
    }
}

/// Selects the ally-direction reaction from an optional friend flag.
fn ally_or_friend(flag: i32) -> FactionReaction {
    if flag != 0 {
        FactionReaction::Friend
    } else {
        FactionReaction::Ally
    }
}

/// Returns mutable memberships when the actor exists.
fn editable_memberships<'a>(
    world: &openfnv_world::World,
    shared: &'a mut SharedState,
    form: FormId,
) -> Result<Option<&'a mut BTreeMap<FormId, i8>>, ScriptError> {
    if !require_actor(world, form)? {
        return Ok(None);
    }

    Ok(Some(actor_factions_mut(world, shared, form)))
}

/// Returns mutable memberships after validating the actor and faction form.
fn editable_factions<'a>(
    world: &openfnv_world::World,
    shared: &'a mut SharedState,
    form: FormId,
    faction: FormId,
) -> Result<Option<&'a mut BTreeMap<FormId, i8>>, ScriptError> {
    if !faction_target_ok(world, form, faction)? {
        return Ok(None);
    }

    Ok(Some(actor_factions_mut(world, shared, form)))
}

/// Returns mutable faction memberships seeded from the actor base.
fn actor_factions_mut<'a>(
    world: &openfnv_world::World,
    shared: &'a mut SharedState,
    form: FormId,
) -> &'a mut BTreeMap<FormId, i8> {
    let seeded = faction_map(world, shared, form);
    let state = shared.actor_state.actors.entry(form).or_default();

    state.factions.get_or_insert(seeded)
}

/// Updates runtime flags for one faction, creating default flags.
fn update_faction_state(
    shared: &mut SharedState,
    faction: FormId,
    update: impl FnOnce(&mut FactionRuntimeState),
) -> Result<(), ScriptError> {
    update(
        shared
            .actor_state
            .faction_states
            .entry(faction)
            .or_default(),
    );

    Ok(())
}

/// Clamps a rank value to the signed rank byte stored on actor bases.
fn clamp_rank(rank: i32) -> i8 {
    rank.clamp(i32::from(i8::MIN), i32::from(i8::MAX)) as i8
}
