//! Actor query surface implemented by script hosts.

use openfnv_core::FormId;
use openfnv_data::ActorValue;

use super::super::super::error::ScriptError;

/// Actor reads available to script commands.
pub trait ActorQueryHost {
    /// Returns whether a target is the player or an actor reference.
    fn is_actor(&self, _form: FormId) -> Result<bool, ScriptError> {
        Ok(false)
    }

    /// Returns whether the actor base is a creature record.
    fn is_creature(&self, _form: FormId) -> Result<bool, ScriptError> {
        Ok(false)
    }

    /// Returns whether a creature base matches a family byte.
    fn is_creature_type(&self, _form: FormId, _kind: i32) -> Result<bool, ScriptError> {
        Ok(false)
    }

    /// Returns whether the actor belongs to a child race.
    fn is_child(&self, _form: FormId) -> Result<bool, ScriptError> {
        Ok(false)
    }

    /// Returns whether the actor's race is marked playable.
    fn is_playable_race(&self, _form: FormId) -> Result<bool, ScriptError> {
        Ok(false)
    }

    /// Returns whether the actor's base race matches a form.
    fn is_race(&self, _form: FormId, _race: FormId) -> Result<bool, ScriptError> {
        Ok(false)
    }

    /// Returns whether the actor's base class matches a form.
    fn is_class(&self, _form: FormId, _class: FormId) -> Result<bool, ScriptError> {
        Ok(false)
    }

    /// Returns whether the actor's sex matches the engine code (`0` male, `1` female).
    fn is_sex(&self, _form: FormId, _sex: i32) -> Result<bool, ScriptError> {
        Ok(false)
    }

    /// Returns whether the actor's voice type matches a form.
    fn is_voice_type(&self, _form: FormId, _voice: FormId) -> Result<bool, ScriptError> {
        Ok(false)
    }

    /// Returns whether two actors share a race.
    fn same_race(&self, _left: FormId, _right: FormId) -> Result<bool, ScriptError> {
        Ok(false)
    }

    /// Returns whether two actors share a sex.
    fn same_sex(&self, _left: FormId, _right: FormId) -> Result<bool, ScriptError> {
        Ok(false)
    }

    /// Returns whether the player's race matches a form.
    fn pc_is_race(&self, _race: FormId) -> Result<bool, ScriptError> {
        Ok(false)
    }

    /// Returns whether the player's class matches a form.
    fn pc_is_class(&self, _class: FormId) -> Result<bool, ScriptError> {
        Ok(false)
    }

    /// Returns whether the player's sex matches an engine sex code.
    fn pc_is_sex(&self, _sex: i32) -> Result<bool, ScriptError> {
        Ok(false)
    }

    /// Returns an actor value after permanent and temporary modifiers.
    fn actor_value(&self, _form: FormId, _value: ActorValue) -> Result<f32, ScriptError> {
        Ok(0.0)
    }

    /// Returns an actor value's base after permanent modifiers but before damage.
    fn base_actor_value(&self, _form: FormId, _value: ActorValue) -> Result<f32, ScriptError> {
        Ok(0.0)
    }

    /// Returns an actor value's permanent value excluding temporary effects.
    fn permanent_actor_value(&self, _form: FormId, _value: ActorValue) -> Result<f32, ScriptError> {
        Ok(0.0)
    }

    /// Returns current health as a percentage of maximum health.
    fn health_percentage(&self, _form: FormId) -> Result<f32, ScriptError> {
        Ok(0.0)
    }

    /// Returns current fatigue as a percentage of maximum fatigue.
    fn fatigue_percentage(&self, _form: FormId) -> Result<f32, ScriptError> {
        Ok(0.0)
    }

    /// Returns the actor's effective level.
    fn actor_level(&self, _form: FormId) -> Result<i32, ScriptError> {
        Ok(0)
    }

    /// Returns whether the actor base or reference override marks the actor essential.
    fn is_essential(&self, _form: FormId) -> Result<bool, ScriptError> {
        Ok(false)
    }

    /// Returns whether the reference-specific essential override is set.
    fn is_actor_ref_essential(&self, _form: FormId) -> Result<bool, ScriptError> {
        Ok(false)
    }

    /// Returns whether the actor is dead.
    fn is_dead(&self, _form: FormId) -> Result<bool, ScriptError> {
        Ok(false)
    }

    /// Counts dead references whose base matches one actor base.
    fn dead_count(&self, _base: FormId) -> Result<i32, ScriptError> {
        Ok(0)
    }

    /// Returns game-clock hours since the actor died.
    fn time_dead(&self, _form: FormId) -> Result<f32, ScriptError> {
        Ok(0.0)
    }

    /// Returns the recorded cause-of-death code, or `-1` when unset.
    fn cause_of_death(&self, _form: FormId) -> Result<i32, ScriptError> {
        Ok(-1)
    }

    /// Returns whether one actor killed the target actor.
    fn is_killer(&self, _target: FormId, _killer: FormId) -> Result<bool, ScriptError> {
        Ok(false)
    }

    /// Returns whether the target's killer is in a form list.
    fn killer_in_list(&self, _target: FormId, _list: FormId) -> Result<bool, ScriptError> {
        Ok(false)
    }
}
