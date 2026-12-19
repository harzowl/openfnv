//! Session-visible actor state and console actor-host access.

use openfnv_core::{FormId, GameTime};
use openfnv_data::ActorValue;
use openfnv_obscript::{ActorHost, ScriptRuntime, ScriptView, WorldEditHost};
use openfnv_world::World;

use super::super::Session;

impl Session {
    /// Runs one actor operation against the session world and script state.
    ///
    /// Returns `None` when the session has no current player pose from which
    /// to build the script view.
    pub fn edit_actors<R>(&mut self, edit: impl FnOnce(&mut dyn ActorHost) -> R) -> Option<R> {
        self.with_script_world(|script, world, view| script.edit_actors(world, view, edit))
    }

    /// Runs one world edit against the session world and script state.
    pub fn edit_world<R>(&mut self, edit: impl FnOnce(&mut dyn WorldEditHost) -> R) -> Option<R> {
        self.with_script_world(|script, world, view| script.edit_world(world, view, edit))
    }

    /// Runs one script host edit under the session world write lock.
    pub(crate) fn with_script_world<R>(
        &mut self,
        edit: impl FnOnce(&mut ScriptRuntime, &mut World, &ScriptView) -> R,
    ) -> Option<R> {
        let view = self.script_view()?;
        let world = std::sync::Arc::clone(&self.world);
        let mut guard = world
            .write()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let result = edit(&mut self.script, &mut guard, &view);
        drop(guard);
        self.sync_player_speed_multiplier();

        Some(result)
    }

    /// Returns the player's current actor value after script overrides.
    #[must_use]
    pub fn actor_value(&self, form: FormId, value: ActorValue) -> Option<f32> {
        self.with_world(|world| self.script.actor_value(world, form, value))
    }

    /// Returns one actor value's base value including script overrides.
    #[must_use]
    pub fn base_actor_value(&self, form: FormId, value: ActorValue) -> Option<f32> {
        self.with_world(|world| self.script.base_actor_value(world, form, value))
    }

    /// Returns one actor value's permanent value ignoring temporary damage.
    #[must_use]
    pub fn permanent_actor_value(&self, form: FormId, value: ActorValue) -> Option<f32> {
        self.with_world(|world| self.script.permanent_actor_value(world, form, value))
    }

    /// Returns current health as a percentage of maximum health.
    #[must_use]
    pub fn actor_health_percentage(&self, form: FormId) -> Option<f32> {
        self.with_world(|world| self.script.actor_health_percentage(world, form))
    }

    /// Returns current fatigue as a percentage of maximum fatigue.
    #[must_use]
    pub fn actor_fatigue_percentage(&self, form: FormId) -> Option<f32> {
        self.with_world(|world| self.script.actor_fatigue_percentage(world, form))
    }

    /// Returns whether an actor is dead.
    #[must_use]
    pub fn actor_is_dead(&self, form: FormId) -> Option<bool> {
        self.with_world(|world| self.script.actor_is_dead(world, form))
    }

    /// Returns whether an actor base or reference is essential.
    #[must_use]
    pub fn actor_is_essential(&self, form: FormId) -> bool {
        self.with_world(|world| self.script.actor_is_essential(world, form))
    }

    /// Returns whether a reference has ref-specific essential state.
    #[must_use]
    pub fn actor_ref_essential(&self, form: FormId) -> Option<bool> {
        self.with_world(|world| self.script.actor_ref_essential(world, form))
    }

    /// Counts dead references whose base matches an actor base form.
    #[must_use]
    pub fn actor_dead_count(&self, base: FormId) -> i32 {
        self.with_world(|world| self.script.actor_dead_count(world, base))
    }

    /// Returns game-clock hours since the actor died.
    #[must_use]
    pub fn actor_time_dead(&self, form: FormId) -> Option<f32> {
        self.with_world(|world| {
            self.script
                .actor_time_dead(world, form, GameTime::from_hours(self.game_hour))
        })
    }

    /// Returns the actor's recorded cause-of-death code, or `-1`.
    #[must_use]
    pub fn actor_cause_of_death(&self, form: FormId) -> Option<i32> {
        self.with_world(|world| self.script.actor_cause_of_death(world, form))
    }

    /// Returns an actor's effective level.
    #[must_use]
    pub fn actor_level(&self, form: FormId) -> Option<i32> {
        self.with_world(|world| self.script.actor_level(world, form, 1))
    }

    /// Returns an actor's rank in one faction, or `-1` when absent.
    #[must_use]
    pub fn actor_faction_rank(&self, form: FormId, faction: FormId) -> Option<i32> {
        self.with_world(|world| self.script.actor_faction_rank(world, form, faction))
    }

    /// Returns whether an actor belongs to one faction.
    #[must_use]
    pub fn actor_in_faction(&self, form: FormId, faction: FormId) -> Option<bool> {
        self.with_world(|world| self.script.actor_in_faction(world, form, faction))
    }

    /// Returns an actor's disposition toward another actor.
    #[must_use]
    pub fn actor_disposition(&self, form: FormId, target: FormId) -> Option<i32> {
        self.with_world(|world| self.script.actor_disposition(world, form, target))
    }

    /// Returns whether the actor considers the player a friend.
    #[must_use]
    pub fn actor_has_friend_disposition(&self, form: FormId) -> Option<bool> {
        self.with_world(|world| self.script.actor_has_friend_disposition(world, form))
    }

    /// Returns the actor's rank for one perk, or zero when absent.
    #[must_use]
    pub fn actor_perk_rank(&self, form: FormId, perk: FormId) -> Option<u8> {
        self.with_world(|world| self.script.actor_perk_rank(world, form, perk))
    }

    /// Returns whether an actor is marked as a player teammate.
    #[must_use]
    pub fn actor_is_teammate(&self, form: FormId) -> Option<bool> {
        self.with_world(|world| self.script.actor_is_teammate(world, form))
    }

    /// Returns whether an actor is unconscious.
    #[must_use]
    pub fn actor_is_unconscious(&self, form: FormId) -> Option<bool> {
        self.with_world(|world| self.script.actor_is_unconscious(world, form))
    }

    /// Returns whether an actor is in a cell owned by that actor.
    #[must_use]
    pub fn actor_is_in_my_owned_cell(&self, form: FormId) -> Option<bool> {
        let view = self.script_view()?;

        Some(self.with_world(|world| self.script.actor_is_in_my_owned_cell(world, &view, form)))
    }

    /// Returns whether an actor ignores crimes.
    #[must_use]
    pub fn actor_ignores_crime(&self, form: FormId) -> Option<bool> {
        self.with_world(|world| self.script.actor_ignores_crime(world, form))
    }

    /// Returns the modifier reaction from one faction to another.
    #[must_use]
    pub fn actor_faction_reaction(&self, faction: FormId, target: FormId) -> i32 {
        self.with_world(|world| self.script.actor_faction_reaction(world, faction, target))
    }

    /// Applies a player SpeedMult override to movement speed when present.
    pub(crate) fn sync_player_speed_multiplier(&mut self) {
        let player = FormId::from_raw(0x14);
        let value = self.with_world(|world| {
            self.script
                .actor_explicit_value(world, player, ActorValue::SpeedMult)
        });

        if let Some(value) = value.filter(|value| value.is_finite() && *value > 0.0) {
            self.set_speed_multiplier(value);
        }
    }
}
