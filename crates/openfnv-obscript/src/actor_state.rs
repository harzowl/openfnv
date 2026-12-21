//! Runtime actor, faction, actor-value and death state shared by scripts.

use std::collections::BTreeMap;
use std::ops::{Deref, DerefMut};

use openfnv_core::FormId;
use openfnv_data::ActorValue;

/// Per-actor-value base, permanent and damage layers.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub(crate) struct ActorValueLayers {
    /// Explicit base override from `SetActorValue` or `ForceActorValue`.
    pub(crate) base: Option<f32>,

    /// Permanent delta applied by `ModActorValue`.
    pub(crate) permanent: f32,

    /// Damage or temporary reduction applied by `DamageActorValue`.
    pub(crate) damage: f32,
}

/// Optional level calculation overrides for one actor.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct ActorLevelOverrides {
    /// Optional level override set by `SetLevel`.
    pub(crate) level_override: Option<u16>,

    /// Whether the level override uses player-level scaling.
    pub(crate) level_pc_mult: Option<bool>,

    /// Optional minimum calculated level override.
    pub(crate) level_calc_min: Option<u16>,

    /// Optional maximum calculated level override.
    pub(crate) level_calc_max: Option<u16>,
}

/// Death, social, crime and invulnerability flags for one actor.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct ActorSocialState {
    /// Whether the actor has entered the dead state.
    pub(crate) dead: bool,

    /// Unconscious flag set by `SetUnconscious`.
    pub(crate) unconscious: bool,

    /// Whether the actor is a player teammate.
    pub(crate) teammate: bool,

    /// Whether friendly hits are ignored.
    pub(crate) ignore_friendly_hits: bool,

    /// Count of friendly hits recorded on the actor.
    pub(crate) friend_hits: i32,

    /// Whether the actor is currently sneaking.
    pub(crate) sneaking: bool,

    /// Whether crimes committed by the actor are ignored.
    pub(crate) ignore_crime: bool,

    /// Player god-mode style invulnerability toggle.
    pub(crate) invulnerable: bool,
}

/// Script-written state for one actor reference or the player.
#[derive(Debug, Clone, Default)]
pub(crate) struct ActorState {
    /// Per-value overrides keyed by actor-value index.
    pub(crate) values: BTreeMap<u8, ActorValueLayers>,

    /// Runtime faction memberships, seeded from the actor base on first access.
    pub(crate) factions: Option<BTreeMap<FormId, i8>>,

    /// Perk ranks keyed by perk form; absent or zero means not owned.
    pub(crate) perks: BTreeMap<FormId, u8>,

    /// Target-specific disposition overrides keyed by target actor form.
    pub(crate) dispositions: BTreeMap<FormId, i32>,

    /// Game-clock hour at which the actor died.
    pub(crate) dead_at: Option<f32>,

    /// Actor that caused the scripted kill.
    pub(crate) killer: Option<FormId>,

    /// Cause-of-death code reported by `GetCauseofDeath`.
    pub(crate) cause_of_death: Option<i32>,

    /// Optional sex override used by `SexChange` or reference overrides.
    pub(crate) sex_override: Option<bool>,

    /// Replacement display name set by `SetActorFullName`.
    pub(crate) full_name: Option<String>,

    /// Reference-specific essential override.
    pub(crate) essential_override: Option<bool>,

    /// Death, social, crime and invulnerability flags.
    pub(crate) social: ActorSocialState,

    /// Optional level calculation overrides.
    pub(crate) level_overrides: ActorLevelOverrides,
}

impl Deref for ActorState {
    type Target = ActorSocialState;

    fn deref(&self) -> &Self::Target {
        &self.social
    }
}

impl DerefMut for ActorState {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.social
    }
}

impl ActorState {
    /// Returns mutable layers for one actor value, creating default layers.
    pub(crate) fn layers(&mut self, value: ActorValue) -> &mut ActorValueLayers {
        self.values.entry(value.index()).or_default()
    }

    /// Returns the layers for one actor value when explicitly written.
    pub(crate) fn existing_layers(&self, value: ActorValue) -> ActorValueLayers {
        self.values.get(&value.index()).copied().unwrap_or_default()
    }
}

/// Runtime reaction flags and crime totals for one faction.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct FactionRuntimeState {
    /// Major crimes attributed to this faction.
    pub(crate) major_crime: i32,

    /// Minor crimes attributed to this faction.
    pub(crate) minor_crime: i32,

    /// Whether the player is expelled from the faction.
    pub(crate) pc_expelled: bool,

    /// Whether the player murdered a faction member.
    pub(crate) pc_murder: bool,

    /// Whether the player attacked a faction member.
    pub(crate) pc_attack: bool,

    /// Whether the player is an enemy of the faction.
    pub(crate) pc_enemy: bool,

    /// Faction-level player-enemy flag cleared by
    /// `ClearFactionPlayerEnemyFlag`.
    pub(crate) player_enemy_flag: bool,
}
