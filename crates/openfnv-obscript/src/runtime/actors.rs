//! Session-visible actor state and console-side actor host access.

use openfnv_core::{FormId, GameTime};
use openfnv_data::ActorValue;
use openfnv_world::World;

use super::ScriptRuntime;
use crate::host::actor::support as actor_support;
use crate::host::{
    ActorHost, HostAdapter, PLAYER_REFERENCE, ScriptView, WorldEditHost, in_my_owned_cell,
};

impl ScriptRuntime {
    /// Runs one actor command or query against runtime actor state.
    ///
    /// The closure receives the same actor host surface used by compiled
    /// scripts, allowing console handlers to share command semantics without
    /// reaching into the script runtime's private state.
    pub fn edit_actors<R>(
        &mut self,
        world: &mut World,
        view: &ScriptView,
        edit: impl FnOnce(&mut dyn ActorHost) -> R,
    ) -> R {
        let mut host = self.host_adapter(world, view);

        edit(&mut host)
    }

    /// Runs one world edit through the same script host adapter.
    pub fn edit_world<R>(
        &mut self,
        world: &mut World,
        view: &ScriptView,
        edit: impl FnOnce(&mut dyn WorldEditHost) -> R,
    ) -> R {
        let mut host = self.host_adapter(world, view);

        edit(&mut host)
    }

    /// Builds the transient host adapter over the runtime's shared state.
    pub(crate) fn host_adapter<'a>(
        &'a mut self,
        world: &'a mut World,
        view: &'a ScriptView,
    ) -> HostAdapter<'a> {
        HostAdapter {
            world,
            view,
            shared: &mut self.shared,
            seconds_passed: 0.0,
            processor_count: 1,
        }
    }

    /// Returns one current actor value when the form names an actor.
    #[must_use]
    pub fn actor_value(&self, world: &World, form: FormId, value: ActorValue) -> Option<f32> {
        self.actor_read(world, form, || {
            actor_support::current_value(world, &self.shared, form, value)
        })
    }

    /// Returns one actor value's base value including script overrides.
    #[must_use]
    pub fn base_actor_value(&self, world: &World, form: FormId, value: ActorValue) -> Option<f32> {
        self.actor_read(world, form, || {
            actor_support::base_with_override(world, &self.shared, form, value)
        })
    }

    /// Returns one actor value's permanent value ignoring temporary damage.
    #[must_use]
    pub fn permanent_actor_value(
        &self,
        world: &World,
        form: FormId,
        value: ActorValue,
    ) -> Option<f32> {
        self.actor_read(world, form, || {
            actor_support::permanent_value(world, &self.shared, form, value)
        })
    }

    /// Returns current health as a percentage of maximum health.
    #[must_use]
    pub fn actor_health_percentage(&self, world: &World, form: FormId) -> Option<f32> {
        self.actor_percentage(world, form, ActorValue::Health)
    }

    /// Returns current fatigue as a percentage of maximum fatigue.
    #[must_use]
    pub fn actor_fatigue_percentage(&self, world: &World, form: FormId) -> Option<f32> {
        self.actor_percentage(world, form, ActorValue::Fatigue)
    }

    /// Returns whether an actor is dead.
    #[must_use]
    pub fn actor_is_dead(&self, world: &World, form: FormId) -> Option<bool> {
        self.actor_read(world, form, || {
            actor_support::is_dead(world, &self.shared, form)
        })
    }

    /// Returns whether an actor base or reference is essential.
    #[must_use]
    pub fn actor_is_essential(&self, world: &World, form: FormId) -> bool {
        if let Some(base) = world.actor_base_by_form(form) {
            return base.is_essential();
        }

        let base_essential =
            actor_support::actor_base(world, form).is_some_and(|base| base.is_essential());
        let ref_essential = actor_support::essential_override(&self.shared, form).unwrap_or(false);

        base_essential || ref_essential
    }

    /// Returns whether a reference has ref-specific essential state.
    #[must_use]
    pub fn actor_ref_essential(&self, world: &World, form: FormId) -> Option<bool> {
        if !self.is_actor_target(world, form) {
            return None;
        }

        Some(actor_support::essential_override(&self.shared, form).unwrap_or(false))
    }

    /// Counts dead references whose base matches an actor base form.
    #[must_use]
    pub fn actor_dead_count(&self, world: &World, base: FormId) -> i32 {
        actor_support::dead_count_value(world, &self.shared, base)
    }

    /// Returns game-clock hours since the actor died.
    #[must_use]
    pub fn actor_time_dead(&self, world: &World, form: FormId, game_time: GameTime) -> Option<f32> {
        if !self.is_actor_target(world, form) {
            return None;
        }

        if !actor_support::is_dead(world, &self.shared, form) {
            return Some(0.0);
        }

        let start = self
            .shared
            .actors
            .get(&form)
            .and_then(|state| state.dead_at)
            .unwrap_or(0.0);

        Some((game_time.hours() - start).max(0.0))
    }

    /// Returns the actor's recorded cause-of-death code, or `-1`.
    #[must_use]
    pub fn actor_cause_of_death(&self, world: &World, form: FormId) -> Option<i32> {
        if !self.is_actor_target(world, form) {
            return None;
        }

        Some(
            self.shared
                .actors
                .get(&form)
                .and_then(|state| state.cause_of_death)
                .unwrap_or(-1),
        )
    }

    /// Returns the actor's effective level.
    #[must_use]
    pub fn actor_level(&self, world: &World, form: FormId, player_level: u32) -> Option<i32> {
        if !self.is_actor_target(world, form) {
            return None;
        }

        Some(actor_support::actor_level_for(
            world,
            &self.shared,
            form,
            player_level,
        ))
    }

    /// Returns an actor's rank in one faction, or `-1` when absent.
    #[must_use]
    pub fn actor_faction_rank(&self, world: &World, form: FormId, faction: FormId) -> Option<i32> {
        if !self.is_actor_target(world, form) {
            return None;
        }

        Some(actor_support::faction_rank(
            world,
            &self.shared,
            form,
            faction,
        ))
    }

    /// Returns whether an actor belongs to one faction.
    #[must_use]
    pub fn actor_in_faction(&self, world: &World, form: FormId, faction: FormId) -> Option<bool> {
        if !self.is_actor_target(world, form) {
            return None;
        }

        Some(actor_support::in_faction(
            world,
            &self.shared,
            form,
            faction,
        ))
    }

    /// Returns an actor's disposition toward another actor.
    #[must_use]
    pub fn actor_disposition(&self, world: &World, form: FormId, target: FormId) -> Option<i32> {
        if !self.is_actor_target(world, form) || !self.is_actor_target(world, target) {
            return None;
        }

        Some(actor_support::disposition(
            world,
            &self.shared,
            form,
            target,
        ))
    }

    /// Returns whether the actor considers the player a friend.
    #[must_use]
    pub fn actor_has_friend_disposition(&self, world: &World, form: FormId) -> Option<bool> {
        let disposition = self.actor_disposition(world, form, PLAYER_REFERENCE)?;

        Some(disposition >= actor_support::friend_threshold(world))
    }

    /// Returns the actor's rank for one perk, or zero when absent.
    #[must_use]
    pub fn actor_perk_rank(&self, world: &World, form: FormId, perk: FormId) -> Option<u8> {
        if !self.is_actor_target(world, form) {
            return None;
        }

        Some(
            self.shared
                .actors
                .get(&form)
                .and_then(|state| state.perks.get(&perk))
                .copied()
                .unwrap_or(0),
        )
    }

    /// Returns whether an actor has been marked as a teammate.
    #[must_use]
    pub fn actor_is_teammate(&self, world: &World, form: FormId) -> Option<bool> {
        self.actor_flag(world, form, |state| state.teammate)
    }

    /// Returns whether the actor is unconscious.
    #[must_use]
    pub fn actor_is_unconscious(&self, world: &World, form: FormId) -> Option<bool> {
        self.actor_flag(world, form, |state| state.unconscious)
    }

    /// Returns whether an actor is in a cell owned by that actor.
    #[must_use]
    pub fn actor_is_in_my_owned_cell(
        &self,
        world: &World,
        view: &ScriptView,
        form: FormId,
    ) -> bool {
        in_my_owned_cell(world, &self.shared, view, form).unwrap_or(false)
    }

    /// Returns whether the actor ignores crimes.
    #[must_use]
    pub fn actor_ignores_crime(&self, world: &World, form: FormId) -> Option<bool> {
        self.actor_flag(world, form, |state| state.ignore_crime)
    }

    /// Returns the modifier reaction from one faction to another.
    #[must_use]
    pub fn actor_faction_reaction(&self, world: &World, faction: FormId, target: FormId) -> i32 {
        if let Some(value) = self
            .shared
            .faction_reactions
            .get(&faction)
            .and_then(|map| map.get(&target))
        {
            return *value;
        }

        world
            .faction_record_relation(faction, target)
            .map_or(0, |relation| relation.modifier)
    }

    /// Returns a current actor value only when a script or console write
    /// created an explicit value-state entry.
    #[must_use]
    pub fn actor_explicit_value(
        &self,
        world: &World,
        form: FormId,
        value: ActorValue,
    ) -> Option<f32> {
        let state = self.shared.actors.get(&form)?;
        state.values.get(&value.index())?;

        self.is_actor_target(world, form)
            .then(|| actor_support::current_value(world, &self.shared, form, value))
    }

    /// Returns whether one form names the player or a placed actor reference.
    fn is_actor_target(&self, world: &World, form: FormId) -> bool {
        form == PLAYER_REFERENCE || (world.has_reference(form) && world.reference_is_actor(form))
    }

    /// Maps one actor read only when the form names an actor.
    fn actor_read<T>(&self, world: &World, form: FormId, read: impl FnOnce() -> T) -> Option<T> {
        self.is_actor_target(world, form).then(read)
    }

    /// Reads one boolean actor-state flag when the form names an actor.
    fn actor_flag(
        &self,
        world: &World,
        form: FormId,
        read: impl FnOnce(&crate::actor_state::ActorState) -> bool,
    ) -> Option<bool> {
        if !self.is_actor_target(world, form) {
            return None;
        }

        Some(self.shared.actors.get(&form).is_some_and(read))
    }

    /// Returns one percentage actor value when the form names an actor.
    fn actor_percentage(&self, world: &World, form: FormId, value: ActorValue) -> Option<f32> {
        if !self.is_actor_target(world, form) {
            return None;
        }

        Some(actor_support::percentage(world, &self.shared, form, value))
    }
}
