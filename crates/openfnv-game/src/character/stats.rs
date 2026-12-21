//! Starting derived statistics and formula settings loaded from game data.

use openfnv_world::World;

use super::PLAYER_BASE;
use super::sheet::CharacterSheet;
use super::skill::{CombatSkillValues, GeneralSkillValues, Skill, SkillSheet};

/// Derived starting values from SPECIAL, tags, level and loaded GMSTs.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DerivedStats {
    /// Maximum hit points from Endurance, level and loaded formula settings.
    pub health: f32,

    /// Action points available for V.A.T.S. and sprinting.
    pub action_points: f32,

    /// Maximum encumbrance in weight units.
    pub carry_weight: f32,

    /// Critical hit chance.
    pub crit_chance: f32,

    /// Melee damage bonus.
    pub melee_damage: f32,

    /// Fatigue pool size from the player actor record.
    pub fatigue: f32,
}

/// Skill-primary, Luck and tag bonus coefficients.
#[derive(Debug, Clone, Copy, PartialEq)]
struct SkillFormulaSettings {
    /// Multiplier on the governing SPECIAL attribute for every skill.
    skill_primary_bonus_mult: f32,

    /// Coefficient applied to Luck when computing each skill total.
    skill_luck_bonus_mult: f32,

    /// Bonus added for each tagged skill.
    tag_skill_bonus: f32,
}

/// Per-skill base values in [`Skill::ALL`] order.
#[derive(Debug, Clone, PartialEq)]
struct SkillBaseTable {
    /// Per-skill base values, always 13 entries.
    values: Vec<f32>,
}

impl SkillBaseTable {
    /// Returns the base value for one skill position.
    fn get(&self, index: usize) -> f32 {
        self.values.get(index).copied().unwrap_or(0.0)
    }

    /// Replaces one loaded skill base.
    fn set(&mut self, index: usize, value: f32) {
        if let Some(entry) = self.values.get_mut(index) {
            *entry = value;
        }
    }
}

/// Health, level and fatigue-pool formula settings.
#[derive(Debug, Clone, Copy, PartialEq)]
struct VitalsFormulaSettings {
    /// Health endurance multiplier (`fAVDHealthEnduranceMult`).
    health_endurance_mult: f32,

    /// Health endurance offset (`fAVDHealthEnduranceOffset`).
    health_endurance_offset: f32,

    /// Health gained per level after level one (`fAVDHealthLevelMult`).
    health_level_mult: f32,

    /// Player base fatigue from the player actor record.
    fatigue: f32,
}

/// Action-point formula settings.
#[derive(Debug, Clone, Copy, PartialEq)]
struct ActionPointFormula {
    /// AP per Agility (`fAVDActionPointsMult`).
    agility_mult: f32,

    /// Base AP (`fAVDActionPointsBase`).
    base: f32,
}

/// Carry-weight formula settings.
#[derive(Debug, Clone, Copy, PartialEq)]
struct CarryWeightFormula {
    /// Carry weight per Strength (`fAVDCarryWeightMult`).
    strength_mult: f32,

    /// Base carry weight (`fAVDCarryWeightsBase`).
    base: f32,
}

/// Critical-chance formula settings.
#[derive(Debug, Clone, Copy, PartialEq)]
struct CriticalChanceFormula {
    /// Base critical chance (`fAVDCritLuckBase`).
    luck_base: f32,

    /// Critical chance per Luck (`fAVDCritLuckMult`).
    luck_mult: f32,
}

/// Melee-damage formula settings.
#[derive(Debug, Clone, Copy, PartialEq)]
struct MeleeDamageFormula {
    /// Melee damage per Strength (`fAVDMeleeDamageStrengthMult`).
    strength_mult: f32,

    /// Melee damage Strength offset (`fAVDMeleeDamageStrengthOffset`).
    strength_offset: f32,
}

/// Loaded formula settings with their executable defaults as fallbacks.
#[derive(Debug, Clone, PartialEq)]
pub struct StatSettings {
    /// Skill-primary, Luck and tag coefficients.
    skills: SkillFormulaSettings,

    /// Per-skill base values in [`Skill::ALL`] order.
    skill_bases: SkillBaseTable,

    /// Health, level and fatigue-pool settings.
    vitals: VitalsFormulaSettings,

    /// Action-point formula settings.
    action_points: ActionPointFormula,

    /// Carry-weight formula settings.
    carry_weight: CarryWeightFormula,

    /// Critical-chance formula settings.
    crit: CriticalChanceFormula,

    /// Melee-damage formula settings.
    melee: MeleeDamageFormula,
}

impl StatSettings {
    /// Reads the starting-stat formulas from loaded GMSTs and player data.
    ///
    /// Missing GMSTs fall back to the executable initializer defaults recorded
    /// in #524; missing skill bases use those executable defaults, while a
    /// loaded `FalloutNV.esm` supplies its plugin overrides.
    #[must_use]
    pub fn from_world(world: &World) -> Self {
        let setting = |name: &str, fallback: f32| game_setting_or(world, name, fallback);
        let mut settings = Self::executable_defaults();
        settings.skills.skill_primary_bonus_mult = setting(
            "fAVDSkillPrimaryBonusMult",
            settings.skills.skill_primary_bonus_mult,
        );
        settings.skills.skill_luck_bonus_mult = setting(
            "fAVDSkillLuckBonusMult",
            settings.skills.skill_luck_bonus_mult,
        );
        settings.skills.tag_skill_bonus =
            setting("fAVDTagSkillBonus", settings.skills.tag_skill_bonus);
        settings.vitals.health_endurance_mult = setting(
            "fAVDHealthEnduranceMult",
            settings.vitals.health_endurance_mult,
        );
        settings.vitals.health_endurance_offset = setting(
            "fAVDHealthEnduranceOffset",
            settings.vitals.health_endurance_offset,
        );
        settings.vitals.health_level_mult =
            setting("fAVDHealthLevelMult", settings.vitals.health_level_mult);
        settings.action_points.agility_mult =
            setting("fAVDActionPointsMult", settings.action_points.agility_mult);
        settings.action_points.base = setting("fAVDActionPointsBase", settings.action_points.base);
        settings.carry_weight.strength_mult =
            setting("fAVDCarryWeightMult", settings.carry_weight.strength_mult);
        settings.carry_weight.base = setting("fAVDCarryWeightsBase", settings.carry_weight.base);
        settings.crit.luck_base = setting("fAVDCritLuckBase", settings.crit.luck_base);
        settings.crit.luck_mult = setting("fAVDCritLuckMult", settings.crit.luck_mult);
        settings.melee.strength_mult =
            setting("fAVDMeleeDamageStrengthMult", settings.melee.strength_mult);
        settings.melee.strength_offset = setting(
            "fAVDMeleeDamageStrengthOffset",
            settings.melee.strength_offset,
        );

        for (index, skill) in Skill::ALL.into_iter().enumerate() {
            if let Some(value) = world
                .game_setting_float(skill.base_setting())
                .filter(|value| value.is_finite())
            {
                settings.skill_bases.set(index, value);
            }
        }

        if let Some(player) = world.actor_base_by_form(PLAYER_BASE) {
            settings.vitals.fatigue = f32::from(player.fatigue);
        }

        settings
    }

    /// Returns the executable initializer defaults before plugin overrides.
    fn executable_defaults() -> Self {
        Self {
            skills: SkillFormulaSettings {
                skill_primary_bonus_mult: 2.0,
                skill_luck_bonus_mult: 0.5,
                tag_skill_bonus: 10.0,
            },
            skill_bases: SkillBaseTable {
                values: vec![
                    3.0, 0.0, 3.0, 3.0, 4.0, 12.0, 3.0, 4.0, 7.0, 4.0, 4.0, 0.0, 15.0,
                ],
            },
            vitals: VitalsFormulaSettings {
                health_endurance_mult: 5.0,
                health_endurance_offset: -1.0,
                health_level_mult: 20.0,
                fatigue: 200.0,
            },
            action_points: ActionPointFormula {
                agility_mult: 2.0,
                base: 65.0,
            },
            carry_weight: CarryWeightFormula {
                strength_mult: 25.0,
                base: 150.0,
            },
            crit: CriticalChanceFormula {
                luck_base: 0.0,
                luck_mult: 1.0,
            },
            melee: MeleeDamageFormula {
                strength_mult: 1.0,
                strength_offset: -6.0,
            },
        }
    }

    /// Returns the base value for one skill before attribute and tag terms.
    #[must_use]
    pub fn skill_base(&self, skill: Skill) -> f32 {
        let index = Skill::ALL
            .iter()
            .position(|entry| *entry == skill)
            .unwrap_or(0);

        self.skill_bases.get(index)
    }
}

impl CharacterSheet {
    /// Computes one skill value from attribute, Luck, base and tag terms.
    #[must_use]
    pub fn skill(&self, skill: Skill, settings: &StatSettings) -> f32 {
        let primary = self
            .special()
            .get(skill.primary_attribute())
            .map_or(0.0, f32::from);
        let luck = f32::from(self.special().luck);
        let primary_term =
            (f64::from(primary) * f64::from(settings.skills.skill_primary_bonus_mult)).floor();
        let luck_term = (f64::from(luck) * f64::from(settings.skills.skill_luck_bonus_mult)).ceil();
        let base = f64::from(settings.skill_base(skill));
        let tag = if self.is_tagged(skill) {
            f64::from(settings.skills.tag_skill_bonus)
        } else {
            0.0
        };

        (base + primary_term + luck_term + tag) as f32
    }

    /// Computes every starting skill value.
    #[must_use]
    pub fn skills(&self, settings: &StatSettings) -> SkillSheet {
        SkillSheet {
            combat: CombatSkillValues {
                energy_weapons: self.skill(Skill::EnergyWeapons, settings),
                explosives: self.skill(Skill::Explosives, settings),
                melee_weapons: self.skill(Skill::MeleeWeapons, settings),
                guns: self.skill(Skill::Guns, settings),
                unarmed: self.skill(Skill::Unarmed, settings),
            },
            general: GeneralSkillValues {
                barter: self.skill(Skill::Barter, settings),
                lockpick: self.skill(Skill::Lockpick, settings),
                medicine: self.skill(Skill::Medicine, settings),
                repair: self.skill(Skill::Repair, settings),
                science: self.skill(Skill::Science, settings),
                sneak: self.skill(Skill::Sneak, settings),
                speech: self.skill(Skill::Speech, settings),
                survival: self.skill(Skill::Survival, settings),
            },
        }
    }

    /// Computes derived starting stats from SPECIAL, level and settings.
    #[must_use]
    pub fn derived(&self, settings: &StatSettings) -> DerivedStats {
        let strength = f32::from(self.special().strength);
        let endurance = f32::from(self.special().endurance);
        let agility = f32::from(self.special().agility);
        let luck = f32::from(self.special().luck);
        let level_after_first = self.level().saturating_sub(1) as f32;
        let health = (endurance + settings.vitals.health_endurance_offset)
            * settings.vitals.health_endurance_mult
            + level_after_first * settings.vitals.health_level_mult;
        let action_points =
            agility * settings.action_points.agility_mult + settings.action_points.base;
        let carry_weight =
            strength * settings.carry_weight.strength_mult + settings.carry_weight.base;
        let crit_chance = settings.crit.luck_base + luck * settings.crit.luck_mult;
        let melee_damage =
            ((strength + settings.melee.strength_offset) * settings.melee.strength_mult).floor();

        DerivedStats {
            health,
            action_points,
            carry_weight,
            crit_chance,
            melee_damage,
            fatigue: settings.vitals.fatigue,
        }
    }
}

/// Reads one finite game-setting float or returns the supplied fallback.
pub(crate) fn game_setting_or(world: &World, name: &str, fallback: f32) -> f32 {
    world
        .game_setting_float(name)
        .filter(|value| value.is_finite())
        .unwrap_or(fallback)
}
