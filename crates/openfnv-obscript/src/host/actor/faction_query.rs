//! Actor faction, disposition, perk and flag queries.

use openfnv_core::FormId;

use super::super::super::error::ScriptError;

/// Actor faction, disposition, perk and crime reads.
pub trait ActorFactionQueryHost {
    /// Returns the actor's rank in a faction, or `-1` when absent.
    fn faction_rank(&self, _form: FormId, _faction: FormId) -> Result<i32, ScriptError> {
        Ok(-1)
    }

    /// Returns whether both actors share any faction.
    fn same_faction(&self, _left: FormId, _right: FormId) -> Result<bool, ScriptError> {
        Ok(false)
    }

    /// Returns whether an actor and the player share any faction.
    fn same_faction_as_pc(&self, _form: FormId) -> Result<bool, ScriptError> {
        Ok(false)
    }

    /// Returns whether the player belongs to a faction.
    fn pc_in_faction(&self, _faction: FormId) -> Result<bool, ScriptError> {
        Ok(false)
    }

    /// Returns an actor's disposition toward another actor.
    fn disposition(&self, _form: FormId, _target: FormId) -> Result<i32, ScriptError> {
        Ok(0)
    }

    /// Returns whether an actor's disposition toward the player meets the
    /// friend threshold.
    fn has_friend_disposition(&self, _form: FormId) -> Result<bool, ScriptError> {
        Ok(false)
    }

    /// Returns the actor's rank for one perk, or zero when absent.
    fn perk_rank(&self, _form: FormId, _perk: FormId) -> Result<u8, ScriptError> {
        Ok(0)
    }

    /// Returns whether the actor's alignment index matches.
    fn is_alignment(&self, _form: FormId, _alignment: i32) -> Result<bool, ScriptError> {
        Ok(false)
    }

    /// Returns the numeric reaction value from one faction to another.
    fn faction_reaction(&self, _faction: FormId, _target: FormId) -> Result<i32, ScriptError> {
        Ok(0)
    }

    /// Returns the fight reaction from one faction to another.
    fn faction_fight_reaction(
        &self,
        _faction: FormId,
        _target: FormId,
    ) -> Result<i32, ScriptError> {
        Ok(0)
    }

    /// Returns an actor's relation toward another actor.
    fn faction_relation(&self, _form: FormId, _target: FormId) -> Result<i32, ScriptError> {
        Ok(0)
    }

    /// Returns whether a faction expelled the player.
    fn pc_expelled(&self, _faction: FormId) -> Result<bool, ScriptError> {
        Ok(false)
    }

    /// Returns whether the player murdered a faction member.
    fn pc_faction_murder(&self, _faction: FormId) -> Result<bool, ScriptError> {
        Ok(false)
    }

    /// Returns whether the player is an enemy of a faction.
    fn pc_enemy_of_faction(&self, _faction: FormId) -> Result<bool, ScriptError> {
        Ok(false)
    }

    /// Returns whether the player attacked a faction member.
    fn pc_faction_attack(&self, _faction: FormId) -> Result<bool, ScriptError> {
        Ok(false)
    }

    /// Returns an actor's major-crime count.
    fn major_crime_count(&self, _form: FormId) -> Result<i32, ScriptError> {
        Ok(0)
    }

    /// Returns an actor's minor-crime count.
    fn minor_crime_count(&self, _form: FormId) -> Result<i32, ScriptError> {
        Ok(0)
    }

    /// Returns whether an actor is unconscious.
    fn unconscious(&self, _form: FormId) -> Result<bool, ScriptError> {
        Ok(false)
    }

    /// Returns whether an actor ignores friendly hits.
    fn ignore_friendly_hits(&self, _form: FormId) -> Result<bool, ScriptError> {
        Ok(false)
    }

    /// Returns the actor's recorded friend-hit count.
    fn friend_hits(&self, _form: FormId) -> Result<i32, ScriptError> {
        Ok(0)
    }

    /// Returns whether an actor is a player teammate.
    fn teammate(&self, _form: FormId) -> Result<bool, ScriptError> {
        Ok(false)
    }

    /// Counts actors marked as player teammates.
    fn teammate_count(&self) -> Result<i32, ScriptError> {
        Ok(0)
    }

    /// Returns whether the actor is sneaking.
    fn is_sneaking(&self, _form: FormId) -> Result<bool, ScriptError> {
        Ok(false)
    }

    /// Returns whether crimes committed by the actor are ignored.
    fn ignore_crime(&self, _form: FormId) -> Result<bool, ScriptError> {
        Ok(false)
    }

    /// Returns whether the actor is part of an evil faction.
    fn is_actor_evil(&self, _form: FormId) -> Result<bool, ScriptError> {
        Ok(false)
    }
}
