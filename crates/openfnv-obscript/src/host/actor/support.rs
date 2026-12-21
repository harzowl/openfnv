//! Shared actor-value, faction and death-state helpers for the host adapter.

use std::collections::BTreeMap;

use openfnv_core::FormId;
use openfnv_data::{ActorBase, ActorValue};
use openfnv_world::World;

use super::super::super::error::ScriptError;
use super::super::super::state::SharedState;
use super::PLAYER_REFERENCE;
use crate::actor_state::ActorValueLayers;

/// Actor form ID of the player base record in the retail master file.
pub(crate) const PLAYER_BASE: FormId = FormId::from_raw(0x0000_0007);

// TODO(#483): confirm player and GMST fallback values against the retail oracle.

/// Fallback health when no player actor base is loaded.
const DEFAULT_PLAYER_HEALTH: f32 = 100.0;

/// Fallback fatigue when no player actor base is loaded.
const DEFAULT_PLAYER_FATIGUE: f32 = 100.0;

/// Fallback SpeedMult when no player actor base is loaded.
const DEFAULT_PLAYER_SPEED: f32 = 100.0;

/// Fallback karma alignment thresholds from the retail GMST defaults.
const DEFAULT_EVIL_MAX_KARMA: f32 = -250.0;

/// Fallback good minimum karma from the retail GMST defaults.
const DEFAULT_GOOD_MIN_KARMA: f32 = 250.0;

/// Fallback very evil maximum karma from the retail GMST defaults.
const DEFAULT_VERY_EVIL_MAX_KARMA: f32 = -750.0;

/// Fallback very good minimum karma from the retail GMST defaults.
const DEFAULT_VERY_GOOD_MIN_KARMA: f32 = 750.0;

/// Fallback friend-disposition threshold from the retail GMST default.
pub(crate) const DEFAULT_FRIEND_DISPOSITION: i32 = 50;

/// Validates a reference form and returns whether it is an actor.
pub(crate) fn target_is_actor(world: &World, form: FormId) -> bool {
    form == PLAYER_REFERENCE || world.reference_is_actor(form)
}

/// Returns whether both forms name actor targets.
pub(crate) fn both_actors(world: &World, left: FormId, right: FormId) -> bool {
    target_is_actor(world, left) && target_is_actor(world, right)
}

/// Returns one reference's stored essential override when it has been set.
pub(crate) fn essential_override(shared: &SharedState, form: FormId) -> Option<bool> {
    shared
        .actors
        .get(&form)
        .and_then(|state| state.essential_override)
}

/// Validates two targets and reports whether both are actor references.
pub(crate) fn actor_pair(world: &World, left: FormId, right: FormId) -> Result<bool, ScriptError> {
    Ok(require_actor(world, left)? && require_actor(world, right)?)
}

/// Validates one actor and a non-zero faction form.
pub(crate) fn faction_target_ok(
    world: &World,
    form: FormId,
    faction: FormId,
) -> Result<bool, ScriptError> {
    Ok(require_actor(world, form)? && faction.raw() != 0)
}

/// Stores one disposition override on an actor.
pub(crate) fn store_disposition(
    shared: &mut SharedState,
    form: FormId,
    target: FormId,
    value: i32,
) {
    shared
        .actors
        .entry(form)
        .or_default()
        .dispositions
        .insert(target, value);
}

/// Validates a target reference and returns whether it has an actor base.
pub(crate) fn require_actor(world: &World, form: FormId) -> Result<bool, ScriptError> {
    if form == PLAYER_REFERENCE {
        return Ok(true);
    }

    if world.has_reference(form) {
        return Ok(world.reference_is_actor(form));
    }

    // A loaded actor base can be passed to actor-base-only commands.
    if world.form(form).is_some() {
        return Ok(false);
    }

    Err(ScriptError::MissingReference)
}

/// Returns the actor base record for a player or placed reference.
pub(crate) fn actor_base(world: &World, form: FormId) -> Option<&ActorBase> {
    if form == PLAYER_REFERENCE {
        return world.actor_base_by_form(PLAYER_BASE);
    }

    world.reference_actor(form)
}

/// Returns a base actor-value value for the player with documented defaults
/// when the retail player base record is not loaded.
pub(crate) fn player_base_value(world: &World, value: ActorValue) -> f32 {
    if let Some(base) = world.actor_base_by_form(PLAYER_BASE) {
        return base.base_actor_value(value);
    }

    match value {
        ActorValue::Health => DEFAULT_PLAYER_HEALTH,
        ActorValue::Fatigue => DEFAULT_PLAYER_FATIGUE,
        ActorValue::SpeedMult => DEFAULT_PLAYER_SPEED,
        _ => 0.0,
    }
}

/// Returns the immutable base value for one actor identity.
pub(crate) fn base_value(world: &World, form: FormId, value: ActorValue) -> f32 {
    if form == PLAYER_REFERENCE {
        return player_base_value(world, value);
    }

    actor_base(world, form).map_or(0.0, |base| base.base_actor_value(value))
}

/// Returns current actor-value layers for one actor value.
pub(crate) fn layers(shared: &SharedState, form: FormId, value: ActorValue) -> ActorValueLayers {
    let state = shared.actors.get(&form);
    let base = state
        .and_then(|state| state.values.get(&value.index()))
        .and_then(|layers| layers.base);
    let permanent = state
        .map(|state| state.existing_layers(value).permanent)
        .unwrap_or(0.0);
    let damage = state
        .map(|state| state.existing_layers(value).damage)
        .unwrap_or(0.0);

    ActorValueLayers {
        base,
        permanent,
        damage,
    }
}

/// Resolves the base layer, applying a runtime base override when present.
fn resolved_base(world: &World, shared: &SharedState, form: FormId, value: ActorValue) -> f32 {
    if let Some(base_override) = layers(shared, form, value).base
        && !base_override.is_nan()
    {
        return base_override;
    }

    if form == PLAYER_REFERENCE
        && let Some(attribute) = shared.player.special.get(value)
    {
        return f32::from(attribute);
    }

    base_value(world, form, value)
}

/// Returns the current value after layers without applying the death rule.
fn raw_current(world: &World, shared: &SharedState, form: FormId, value: ActorValue) -> f32 {
    let layers = layers(shared, form, value);

    (resolved_base(world, shared, form, value) + layers.permanent - layers.damage).max(0.0)
}

/// Returns the current actor value after all layers, honouring death.
pub(crate) fn current_value(
    world: &World,
    shared: &SharedState,
    form: FormId,
    value: ActorValue,
) -> f32 {
    let current = raw_current(world, shared, form, value);

    if value == ActorValue::Health && is_dead(world, shared, form) {
        0.0
    } else {
        current
    }
}

/// Returns the permanent actor value ignoring temporary damage.
pub(crate) fn permanent_value(
    world: &World,
    shared: &SharedState,
    form: FormId,
    value: ActorValue,
) -> f32 {
    let layers = layers(shared, form, value);

    resolved_base(world, shared, form, value) + layers.permanent
}

/// Returns the base value including any explicit runtime base override.
pub(crate) fn base_with_override(
    world: &World,
    shared: &SharedState,
    form: FormId,
    value: ActorValue,
) -> f32 {
    resolved_base(world, shared, form, value)
}

/// Returns the maximum value used for percentage calculations.
pub(crate) fn maximum_value(
    world: &World,
    shared: &SharedState,
    form: FormId,
    value: ActorValue,
) -> f32 {
    permanent_value(world, shared, form, value)
}

/// Returns whether an actor is dead from explicit death or zero health.
pub(crate) fn is_dead(world: &World, shared: &SharedState, form: FormId) -> bool {
    let Some(state) = shared.actors.get(&form) else {
        return false;
    };

    if state.dead {
        return true;
    }

    if state.invulnerable {
        return false;
    }

    if !state.values.contains_key(&ActorValue::Health.index()) {
        return false;
    }

    current_value_without_death(world, shared, form, ActorValue::Health) <= 0.0
}

/// Returns the current value without recursing into the death check.
pub(crate) fn current_value_without_death(
    world: &World,
    shared: &SharedState,
    form: FormId,
    value: ActorValue,
) -> f32 {
    raw_current(world, shared, form, value)
}

/// Computes a current/maximum percentage for one actor value.
pub(crate) fn percentage(
    world: &World,
    shared: &SharedState,
    form: FormId,
    value: ActorValue,
) -> f32 {
    let maximum = maximum_value(world, shared, form, value);

    if maximum <= 0.0 {
        return 0.0;
    }

    current_value(world, shared, form, value) / maximum * 100.0
}

// TODO(#483): confirm player-level scaling and clamp boundaries against retail.

/// Applies the engine level scaling rule to one base level tuple.
fn effective_level_for(level: u16, pc_mult: bool, min: i32, max: i32, player: u32) -> i32 {
    let scaled = if pc_mult {
        (player as f32 * (f32::from(level) / 1000.0)).floor() as i32
    } else {
        i32::from(level)
    };
    let mut result = scaled.max(min);

    if max > 0 {
        result = result.min(max);
    }

    result.max(1)
}

/// Computes an actor's level including runtime overrides and calc range.
pub(crate) fn actor_level_for(
    world: &World,
    shared: &SharedState,
    form: FormId,
    player_level: u32,
) -> i32 {
    let state = shared.actors.get(&form);
    let player = i32::try_from(player_level).unwrap_or(i32::MAX);
    let Some(base) = actor_base(world, form) else {
        return state
            .and_then(|state| state.level_override)
            .map_or(player, i32::from);
    };
    let level = state
        .and_then(|state| state.level_override)
        .unwrap_or(base.level as u16);
    let pc_mult = state
        .and_then(|state| state.level_pc_mult)
        .unwrap_or(base.pc_level_mult);
    let min = state
        .and_then(|state| state.level_calc_min)
        .unwrap_or(base.calc_level_min) as i32;
    let max = state
        .and_then(|state| state.level_calc_max)
        .unwrap_or(base.calc_level_max) as i32;

    effective_level_for(level, pc_mult, min, max, player_level)
}

/// Counts dead actors whose base matches one actor base form.
pub(crate) fn dead_count_value(world: &World, shared: &SharedState, base: FormId) -> i32 {
    let mut count = i32::from(base == PLAYER_BASE && is_dead(world, shared, PLAYER_REFERENCE));

    for entry in world.references() {
        let Some(form) = world
            .form_data(entry.reference.form())
            .map(|form| form.id())
        else {
            continue;
        };

        if world.reference_base(form) == Some(base) && is_dead(world, shared, form) {
            count = count.saturating_add(1);
        }
    }

    count
}

/// Returns the faction membership map for one actor, seeding from its base.
pub(crate) fn faction_map(
    world: &World,
    shared: &SharedState,
    form: FormId,
) -> BTreeMap<FormId, i8> {
    if let Some(state) = shared.actors.get(&form)
        && let Some(map) = &state.factions
    {
        return map.clone();
    }

    actor_base(world, form)
        .into_iter()
        .flat_map(|base| base.factions.iter().copied())
        .map(|entry| (entry.faction, entry.rank))
        .collect()
}

/// Returns the rank in one faction, or `-1` when not a member.
pub(crate) fn faction_rank(
    world: &World,
    shared: &SharedState,
    form: FormId,
    faction: FormId,
) -> i32 {
    if let Some(state) = shared.actors.get(&form)
        && let Some(map) = &state.factions
    {
        return map.get(&faction).map_or(-1, |rank| i32::from(*rank));
    }

    actor_base(world, form)
        .and_then(|base| base.faction_rank(faction))
        .map_or(-1, i32::from)
}

/// Returns whether one actor belongs to a faction.
pub(crate) fn in_faction(
    world: &World,
    shared: &SharedState,
    form: FormId,
    faction: FormId,
) -> bool {
    if faction.raw() == 0 {
        return false;
    }

    if let Some(state) = shared.actors.get(&form)
        && let Some(map) = &state.factions
    {
        return map.contains_key(&faction);
    }

    actor_base(world, form).is_some_and(|base| base.faction_rank(faction).is_some())
}

/// Returns the target's disposition toward another actor, or the base value.
pub(crate) fn disposition(
    world: &World,
    shared: &SharedState,
    form: FormId,
    target: FormId,
) -> i32 {
    if let Some(state) = shared.actors.get(&form)
        && let Some(value) = state.dispositions.get(&target)
    {
        return *value;
    }

    if form == PLAYER_REFERENCE {
        return 0;
    }

    actor_base(world, form).map_or(0, |base| i32::from(base.disposition))
}

/// Returns the friend-disposition threshold from game settings or its default.
pub(crate) fn friend_threshold(world: &World) -> i32 {
    world
        .game_setting_int("iDialogueDispositionFriendValue")
        .unwrap_or(DEFAULT_FRIEND_DISPOSITION)
}

/// Returns the alignment code for one karma value using loaded settings.
pub(crate) fn alignment_for_karma(world: &World, karma: f32) -> i32 {
    let evil_max = setting_float(world, "fAlignEvilMaxKarma", DEFAULT_EVIL_MAX_KARMA);
    let good_min = setting_float(world, "fAlignGoodMinKarma", DEFAULT_GOOD_MIN_KARMA);
    let very_evil_max = setting_float(world, "fAlignVeryEvilMaxKarma", DEFAULT_VERY_EVIL_MAX_KARMA);
    let very_good_min = setting_float(world, "fAlignVeryGoodMinKarma", DEFAULT_VERY_GOOD_MIN_KARMA);

    if karma <= evil_max {
        if karma <= very_evil_max { 4 } else { 2 }
    } else if karma >= good_min {
        if karma >= very_good_min { 3 } else { 0 }
    } else {
        1
    }
}

/// Reads a finite game setting or its documented fallback.
fn setting_float(world: &World, name: &str, fallback: f32) -> f32 {
    let value = world.game_setting_float(name);

    if value.is_some_and(f32::is_finite) {
        value.unwrap_or(fallback)
    } else {
        fallback
    }
}

/// Health and limb-condition values cleared on reset or revive, in reset order.
const CONDITION_VALUES: &[ActorValue] = &[
    ActorValue::Health,
    ActorValue::PerceptionCondition,
    ActorValue::EnduranceCondition,
    ActorValue::LeftAttackCondition,
    ActorValue::RightAttackCondition,
    ActorValue::LeftMobilityCondition,
    ActorValue::RightMobilityCondition,
    ActorValue::BrainCondition,
];

/// Returns the health and limb-condition values cleared on reset or revive.
pub(crate) fn condition_values() -> &'static [ActorValue] {
    CONDITION_VALUES
}
