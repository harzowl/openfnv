//! Player combat skills and the ranged/melee damage stages.

use bevy::prelude::*;
use openfnv_formats::esm::{Record, Signature, Weapon};
use tracing::warn;

use crate::cell::{PluginLoadOrder, resolve_record};
use crate::inventory::{Equipment, PlayerHealth};

/// TEMPORARY: player level until progression lands in #400.
const PLAYER_LEVEL: u32 = 1;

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

    /// Player level.
    pub level: u32,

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
            level: PLAYER_LEVEL,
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
    stats.level = PLAYER_LEVEL;
    health.max = health_max(f32::from(npc.special[SPECIAL_ENDURANCE]), stats.level).max(1.0);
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

/// Applies the ranged damage formula's skill and armour stages.
pub(super) fn weapon_damage(
    weapon: &Weapon,
    stats: PlayerStats,
    damage_threshold: f32,
    damage_resistance: f32,
) -> f32 {
    let skill = weapon
        .skill
        .map_or(0.0, |actor_value| stats.skill(actor_value));
    // TEMPORARY: condition and standard-ammo multipliers are 1.0. Condition,
    // ammo effects, perks, criticals, sneak and difficulty remain in #375.
    let base = f32::from(weapon.base_damage) * skill_multiplier(skill);

    mitigate(base, damage_threshold, damage_resistance)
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
    fn armour_applies_resistance_then_threshold_with_a_floor() {
        assert!((mitigate(16.5, 4.0, 0.0) - 12.5).abs() < 0.001);
        assert!((mitigate(20.0, 0.0, 0.5) - 10.0).abs() < 0.001);
        assert!((mitigate(10.0, 20.0, 0.0) - 2.0).abs() < 0.001);
    }
}
