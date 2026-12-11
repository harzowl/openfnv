//! Player combat skills and the ranged/melee damage stages.

use bevy::prelude::*;
use openfnv_formats::FormId;
use openfnv_formats::esm::{Record, Signature, Weapon};
use tracing::warn;

use crate::cell::{PluginLoadOrder, resolve_record};
use crate::inventory::{Equipment, PlayerHealth};
use crate::player::PlayerLevel;

/// Index of Endurance in the `NPC_` SPECIAL array.
const SPECIAL_ENDURANCE: usize = 2;

/// Player combat skills read from the player `NPC_` base.
#[derive(Debug, Clone, Copy, Resource)]
pub struct PlayerStats {
    /// Guns skill.
    pub guns: f32,

    /// Energy Weapons skill.
    pub energy: f32,

    /// Melee Weapons skill.
    pub melee: f32,

    /// Unarmed skill.
    pub unarmed: f32,

    /// Medicine skill.
    pub medicine: f32,

    /// Whether the player base has been found.
    initialized: bool,
}

impl Default for PlayerStats {
    fn default() -> Self {
        Self {
            guns: 0.0,
            energy: 0.0,
            melee: 0.0,
            unarmed: 0.0,
            medicine: 0.0,
            initialized: false,
        }
    }
}

impl PlayerStats {
    /// Returns the player skill for one actor value.
    fn skill(self, actor_value: i32) -> f32 {
        match actor_value {
            41 => self.guns,
            34 => self.energy,
            38 => self.melee,
            45 => self.unarmed,
            _ => 0.0,
        }
    }
}

/// Reads the player skills and base health once the load order is available.
pub(super) fn init_player_stats(
    order: Option<Res<PluginLoadOrder>>,
    level: Res<PlayerLevel>,
    mut stats: ResMut<PlayerStats>,
    mut health: ResMut<PlayerHealth>,
) {
    if stats.initialized {
        return;
    }

    let Some(order) = order else {
        return;
    };
    let Some(plugin) = order.order.plugins().first() else {
        return;
    };

    stats.initialized = true;

    let npc = plugin.records().iter().find_map(|info| {
        if info.signature != Signature::NPC_ {
            return None;
        }

        let Ok(Some(Record::Npc { npc })) = plugin.record(info.form_id) else {
            return None;
        };

        (npc.editor_id.as_deref() == Some("Player")).then_some(npc)
    });

    let Some(npc) = npc else {
        warn!("player NPC_ base is missing");

        return;
    };

    stats.guns = f32::from(npc.skills[9]);
    stats.energy = f32::from(npc.skills[2]);
    stats.melee = f32::from(npc.skills[6]);
    stats.unarmed = f32::from(npc.skills[13]);
    stats.medicine = f32::from(npc.skills[5]);
    health.max = health_max(f32::from(npc.special[SPECIAL_ENDURANCE]), level.level).max(1.0);
    health.current = health.max;
}

/// Returns the player's maximum health from Endurance and level.
fn health_max(endurance: f32, level: u32) -> f32 {
    100.0 + endurance * 20.0 + (level.saturating_sub(1) as f32) * 5.0
}

/// Resolves the equipped apparel's damage threshold and resistance.
pub(super) fn equipped_armor(order: Option<&PluginLoadOrder>, equipment: &Equipment) -> (f32, f32) {
    let Some(item) = equipment.apparel else {
        return (0.0, 0.0);
    };
    let Some(order) = order else {
        return (0.0, 0.0);
    };
    let Some(plugin) = order.order.plugins().first() else {
        return (0.0, 0.0);
    };
    let Some((item_plugin, local)) = resolve_record(order.order.as_ref(), plugin, item) else {
        return (0.0, 0.0);
    };

    match item_plugin.record(local).ok().flatten() {
        Some(Record::Model { model_record }) if model_record.signature == Signature::ARMO => (
            model_record.damage_threshold.unwrap_or(0.0),
            model_record.damage_resistance.unwrap_or(0.0),
        ),
        _ => (0.0, 0.0),
    }
}

/// The condition, difficulty and ammo factors for one shot.
#[derive(Debug, Clone, Copy)]
pub(super) struct DamageFactors {
    /// Weapon condition in `0..=1`.
    pub condition: f32,

    /// Difficulty multiplier after armour.
    pub difficulty: f32,

    /// Ammo effects.
    pub ammo: AmmoModifiers,
}

/// Ammo damage, DR and DT modifiers.
#[derive(Debug, Clone, Copy)]
pub(super) struct AmmoModifiers {
    damage_multiplier: f32,
    damage_add: f32,
    dt_multiplier: f32,
    dt_add: f32,
}

impl Default for AmmoModifiers {
    fn default() -> Self {
        Self {
            damage_multiplier: 1.0,
            damage_add: 0.0,
            dt_multiplier: 1.0,
            dt_add: 0.0,
        }
    }
}

/// Resolves the equipped ammo's AMEF effects.
pub(super) fn ammo_modifiers(
    order: Option<&PluginLoadOrder>,
    ammo: Option<FormId>,
) -> AmmoModifiers {
    let mut modifiers = AmmoModifiers::default();
    let (Some(order), Some(ammo)) = (order, ammo) else {
        return modifiers;
    };
    let Some(plugin) = order.order.plugins().first() else {
        return modifiers;
    };
    let Some((ammo_plugin, local)) = resolve_record(order.order.as_ref(), plugin, ammo) else {
        return modifiers;
    };
    let Ok(Some(Record::Model { model_record })) = ammo_plugin.record(local) else {
        return modifiers;
    };

    for effect in &model_record.ammo_effects {
        let Some((effect_plugin, local)) =
            resolve_record(order.order.as_ref(), ammo_plugin, *effect)
        else {
            continue;
        };
        let Ok(Some(Record::AmmoEffect { ammo_effect })) = effect_plugin.record(local) else {
            continue;
        };

        match ammo_effect.effect_type {
            0 => apply_operation(
                &mut modifiers.damage_multiplier,
                &mut modifiers.damage_add,
                ammo_effect.operation,
                ammo_effect.value,
            ),
            2 => apply_operation(
                &mut modifiers.dt_multiplier,
                &mut modifiers.dt_add,
                ammo_effect.operation,
                ammo_effect.value,
            ),
            // DR, spread, condition and fatigue effects need sourced units and
            // remain in #375.
            _ => {}
        }
    }

    modifiers
}

/// Applies one AMEF operation.
fn apply_operation(multiplier: &mut f32, add: &mut f32, operation: u32, value: f32) {
    match operation {
        0 => *add += value,
        1 => *multiplier *= value,
        2 => *add -= value,
        _ => {}
    }
}

/// Applies the ranged damage formula's skill, condition, ammo and armour stages.
pub(super) fn weapon_damage(
    weapon: &Weapon,
    stats: PlayerStats,
    factors: DamageFactors,
    damage_threshold: f32,
    damage_resistance: f32,
) -> f32 {
    let skill = weapon
        .skill
        .map_or(0.0, |actor_value| stats.skill(actor_value));
    let base = f32::from(weapon.base_damage)
        * skill_multiplier(skill)
        * condition_multiplier(factors.condition);
    let base = (base * factors.ammo.damage_multiplier + factors.ammo.damage_add).max(0.0);
    let threshold = (damage_threshold * factors.ammo.dt_multiplier + factors.ammo.dt_add).max(0.0);

    mitigate(base, threshold, damage_resistance) * factors.difficulty.max(0.0)
}

/// Returns the New Vegas weapon-condition damage multiplier.
fn condition_multiplier(condition: f32) -> f32 {
    0.5 + (0.5 * condition.clamp(0.0, 1.0) / 0.75).min(0.5)
}

/// Returns the weapon-skill damage multiplier.
fn skill_multiplier(skill: f32) -> f32 {
    (0.5 + skill / 100.0).clamp(0.5, 1.5)
}

/// Applies damage resistance and threshold with the 20 percent floor.
pub(super) fn mitigate(damage: f32, damage_threshold: f32, damage_resistance: f32) -> f32 {
    let after_resistance = damage * (1.0 - damage_resistance).clamp(0.15, 1.0);

    (after_resistance - damage_threshold.max(0.0))
        .max(after_resistance * 0.2)
        .max(0.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::test_support::retail_order;

    #[test]
    fn skill_multiplier_spans_half_to_one_and_a_half() {
        assert!((skill_multiplier(0.0) - 0.5).abs() < 0.001);
        assert!((skill_multiplier(25.0) - 0.75).abs() < 0.001);
        assert!((skill_multiplier(100.0) - 1.5).abs() < 0.001);
    }

    #[test]
    fn health_uses_endurance_and_level() {
        assert!((health_max(5.0, 1) - 200.0).abs() < 0.001);
        assert!((health_max(10.0, 30) - 445.0).abs() < 0.001);
    }

    #[test]
    fn hollow_point_ammo_multiplies_damage_and_threshold() {
        let Some(order) = retail_order() else {
            return;
        };
        let standard = ammo_modifiers(Some(&order), Some(FormId::from_raw(0x0000_4241)));
        let hollow_point = ammo_modifiers(Some(&order), Some(FormId::from_raw(0x0013_E43B)));

        assert!((standard.damage_multiplier - 1.0).abs() < 0.001);
        assert!((standard.dt_multiplier - 1.0).abs() < 0.001);
        assert!((hollow_point.damage_multiplier - 1.75).abs() < 0.001);
        assert!((hollow_point.dt_multiplier - 3.0).abs() < 0.001);
    }

    #[test]
    fn condition_multiplier_falls_from_full_at_three_quarters() {
        assert!((condition_multiplier(1.0) - 1.0).abs() < 0.001);
        assert!((condition_multiplier(0.75) - 1.0).abs() < 0.001);
        assert!((condition_multiplier(0.5) - 0.8333).abs() < 0.001);
        assert!((condition_multiplier(0.0) - 0.5).abs() < 0.001);
    }

    #[test]
    fn armour_applies_resistance_then_threshold_with_a_floor() {
        assert!((mitigate(16.5, 4.0, 0.0) - 12.5).abs() < 0.001);
        assert!((mitigate(20.0, 0.0, 0.5) - 10.0).abs() < 0.001);
        assert!((mitigate(10.0, 20.0, 0.0) - 2.0).abs() < 0.001);
    }
}
