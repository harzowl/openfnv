//! Actor edit surfaces implemented by script hosts.

use openfnv_core::FormId;
use openfnv_data::ActorValue;

use super::super::super::error::ScriptError;

/// Actor value, health and level edits.
pub trait ActorValueEditHost {
    /// Sets one actor value's base value.
    fn set_actor_value(
        &mut self,
        _form: FormId,
        _value: ActorValue,
        _amount: f32,
    ) -> Result<(), ScriptError> {
        Ok(())
    }

    /// Adds a permanent delta to one actor value.
    fn mod_actor_value(
        &mut self,
        _form: FormId,
        _value: ActorValue,
        _delta: f32,
    ) -> Result<(), ScriptError> {
        Ok(())
    }

    /// Adjusts an actor value's permanent layer so its current value becomes
    /// the requested target.
    fn force_actor_value(
        &mut self,
        _form: FormId,
        _value: ActorValue,
        _target: f32,
    ) -> Result<(), ScriptError> {
        Ok(())
    }

    /// Applies temporary damage to one actor value.
    fn damage_actor_value(
        &mut self,
        _form: FormId,
        _value: ActorValue,
        _amount: f32,
    ) -> Result<(), ScriptError> {
        Ok(())
    }

    /// Restores temporary damage on one actor value.
    fn restore_actor_value(
        &mut self,
        _form: FormId,
        _value: ActorValue,
        _amount: f32,
    ) -> Result<(), ScriptError> {
        Ok(())
    }

    /// Restores health to maximum and clears limb-condition damage.
    fn reset_health(&mut self, _form: FormId) -> Result<(), ScriptError> {
        Ok(())
    }

    /// Sets an actor's level and optional calc fields.
    fn set_actor_level(
        &mut self,
        _form: FormId,
        _level: i32,
        _use_calc: bool,
        _minimum: Option<i32>,
        _maximum: Option<i32>,
    ) -> Result<(), ScriptError> {
        Ok(())
    }
}

/// Actor essential, death, perk and flag edits.
pub trait ActorStateEditHost {
    /// Sets or clears the essential flag on a loaded actor base.
    fn set_actor_base_essential(
        &mut self,
        _base: FormId,
        _essential: bool,
    ) -> Result<(), ScriptError> {
        Ok(())
    }

    /// Sets or clears a reference-specific essential override.
    fn set_actor_ref_essential(
        &mut self,
        _form: FormId,
        _essential: bool,
    ) -> Result<(), ScriptError> {
        Ok(())
    }

    /// Kills an actor at the current game clock hour.
    fn kill_actor(&mut self, _form: FormId, _killer: Option<FormId>) -> Result<(), ScriptError> {
        Ok(())
    }

    /// Kills every loaded actor.
    fn kill_all_actors(&mut self, _killer: Option<FormId>) -> Result<(), ScriptError> {
        Ok(())
    }

    /// Resurrects an actor and restores health.
    fn resurrect_actor(&mut self, _form: FormId) -> Result<(), ScriptError> {
        Ok(())
    }

    /// Adds a perk to an actor and returns its resulting rank.
    fn add_perk(&mut self, _form: FormId, _perk: FormId) -> Result<u8, ScriptError> {
        Ok(0)
    }

    /// Removes a perk from an actor.
    fn remove_perk(&mut self, _form: FormId, _perk: FormId) -> Result<(), ScriptError> {
        Ok(())
    }

    /// Sets an actor's unconscious state.
    fn set_unconscious(&mut self, _form: FormId, _value: bool) -> Result<(), ScriptError> {
        Ok(())
    }

    /// Sets whether an actor ignores friendly hits.
    fn set_ignore_friendly_hits(&mut self, _form: FormId, _value: bool) -> Result<(), ScriptError> {
        Ok(())
    }

    /// Sets an actor's player-teammate state.
    fn set_teammate(&mut self, _form: FormId, _value: bool) -> Result<(), ScriptError> {
        Ok(())
    }

    /// Sets whether an actor ignores crimes.
    fn set_ignore_crime(&mut self, _form: FormId, _value: bool) -> Result<(), ScriptError> {
        Ok(())
    }

    /// Sets an actor's sneaking state.
    fn set_sneaking(&mut self, _form: FormId, _value: bool) -> Result<(), ScriptError> {
        Ok(())
    }

    /// Records replacement display text for an actor reference.
    fn set_actor_full_name(&mut self, _form: FormId, _name: String) -> Result<(), ScriptError> {
        Ok(())
    }

    /// Toggles player invulnerability for god-mode console commands.
    fn toggle_invulnerable(&mut self) -> Result<bool, ScriptError> {
        Ok(false)
    }
}

/// Faction membership, disposition and reaction edits.
pub trait ActorFactionEditHost {
    /// Sets one actor's rank in a faction.
    fn set_faction_rank(
        &mut self,
        _form: FormId,
        _faction: FormId,
        _rank: i32,
    ) -> Result<(), ScriptError> {
        Ok(())
    }

    /// Adds a signed delta to one actor's faction rank.
    fn mod_faction_rank(
        &mut self,
        _form: FormId,
        _faction: FormId,
        _delta: i32,
    ) -> Result<(), ScriptError> {
        Ok(())
    }

    /// Adds or replaces one actor's faction membership.
    fn add_to_faction(
        &mut self,
        _form: FormId,
        _faction: FormId,
        _rank: i32,
    ) -> Result<(), ScriptError> {
        Ok(())
    }

    /// Removes one faction from an actor.
    fn remove_from_faction(&mut self, _form: FormId, _faction: FormId) -> Result<(), ScriptError> {
        Ok(())
    }

    /// Removes every faction from an actor.
    fn remove_from_all_factions(&mut self, _form: FormId) -> Result<(), ScriptError> {
        Ok(())
    }

    /// Tracks one disposition change and returns the new disposition.
    fn set_disposition(
        &mut self,
        _form: FormId,
        _target: FormId,
        _value: i32,
    ) -> Result<i32, ScriptError> {
        Ok(0)
    }

    /// Adds to an actor's disposition toward a target and returns the result.
    fn mod_disposition(
        &mut self,
        _form: FormId,
        _target: FormId,
        _delta: i32,
    ) -> Result<i32, ScriptError> {
        Ok(0)
    }

    /// Raises an actor's disposition toward the player to the friend threshold.
    fn friend_disposition_boost(&mut self, _form: FormId) -> Result<(), ScriptError> {
        Ok(())
    }

    /// Sets the modifier reaction value between two factions.
    fn set_faction_reaction(
        &mut self,
        _faction: FormId,
        _target: FormId,
        _value: i32,
    ) -> Result<(), ScriptError> {
        Ok(())
    }

    /// Adds a delta to the modifier reaction between two factions.
    fn mod_faction_reaction(
        &mut self,
        _faction: FormId,
        _target: FormId,
        _delta: i32,
    ) -> Result<(), ScriptError> {
        Ok(())
    }

    /// Sets reciprocal enemy or neutral fight reactions between factions.
    fn set_factions_enemy(
        &mut self,
        _left: FormId,
        _right: FormId,
        _left_friend: i32,
        _right_friend: i32,
    ) -> Result<(), ScriptError> {
        Ok(())
    }

    /// Sets reciprocal ally or friend fight reactions between factions.
    fn set_factions_ally(
        &mut self,
        _first: FormId,
        _second: FormId,
        _first_friend: i32,
        _second_friend: i32,
    ) -> Result<(), ScriptError> {
        Ok(())
    }

    /// Updates the player's expelled flag for one faction.
    fn set_pc_expelled(&mut self, _faction: FormId, _value: bool) -> Result<(), ScriptError> {
        Ok(())
    }

    /// Updates the player's faction-murder flag.
    fn set_pc_faction_murder(&mut self, _faction: FormId, _value: bool) -> Result<(), ScriptError> {
        Ok(())
    }

    /// Updates the player's enemy-of-faction flag.
    fn set_pc_enemy_of_faction(
        &mut self,
        _faction: FormId,
        _value: bool,
    ) -> Result<(), ScriptError> {
        Ok(())
    }

    /// Updates the player's faction-attack flag.
    fn set_pc_faction_attack(&mut self, _faction: FormId, _value: bool) -> Result<(), ScriptError> {
        Ok(())
    }
}
