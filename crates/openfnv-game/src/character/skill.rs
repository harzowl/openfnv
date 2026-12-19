//! Selectable player skills and derived skill values.

use openfnv_data::ActorValue;

/// One of the thirteen visible player skills in `Fallout: New Vegas`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Skill {
    /// Barter skill used for merchant prices and trade dialogue.
    Barter,

    /// Energy Weapons skill for laser, plasma and electrical weapons.
    EnergyWeapons,

    /// Explosives skill for grenades, mines and demolition checks.
    Explosives,

    /// Lockpick skill for opening mechanical locks.
    Lockpick,

    /// Medicine skill for healing and medical dialogue checks.
    Medicine,

    /// Melee Weapons skill for close-combat weapons.
    MeleeWeapons,

    /// Repair skill for maintaining gear and crafting ammunition.
    Repair,

    /// Science skill for terminals, robots and technical checks.
    Science,

    /// Guns skill for conventional firearms.
    Guns,

    /// Sneak skill for stealth movement and pickpocketing.
    Sneak,

    /// Speech skill for persuasion and conversation checks.
    Speech,

    /// Survival skill for wilderness crafting and travel checks.
    Survival,

    /// Unarmed skill for fists and unarmed strikes.
    Unarmed,
}

impl Skill {
    /// Every selectable skill in the tag-skill screen order.
    pub const ALL: [Self; 13] = [
        Skill::Barter,
        Skill::EnergyWeapons,
        Skill::Explosives,
        Skill::Lockpick,
        Skill::Medicine,
        Skill::MeleeWeapons,
        Skill::Repair,
        Skill::Science,
        Skill::Guns,
        Skill::Sneak,
        Skill::Speech,
        Skill::Survival,
        Skill::Unarmed,
    ];

    /// Returns the actor-value index for this skill.
    #[must_use]
    pub const fn actor_value(self) -> ActorValue {
        match self {
            Self::Barter => ActorValue::Barter,
            Self::EnergyWeapons => ActorValue::EnergyWeapons,
            Self::Explosives => ActorValue::Explosives,
            Self::Lockpick => ActorValue::Lockpick,
            Self::Medicine => ActorValue::Medicine,
            Self::MeleeWeapons => ActorValue::MeleeWeapons,
            Self::Repair => ActorValue::Repair,
            Self::Science => ActorValue::Science,
            Self::Guns => ActorValue::Guns,
            Self::Sneak => ActorValue::Sneak,
            Self::Speech => ActorValue::Speech,
            Self::Survival => ActorValue::Survival,
            Self::Unarmed => ActorValue::Unarmed,
        }
    }

    /// Resolves the selectable skill for an actor value, excluding removed Big Guns.
    #[must_use]
    pub fn from_actor_value(value: ActorValue) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|skill| skill.actor_value() == value)
    }

    /// Returns the governing SPECIAL attribute for this skill.
    #[must_use]
    pub const fn primary_attribute(self) -> ActorValue {
        match self {
            Self::Barter | Self::Speech => ActorValue::Charisma,
            Self::EnergyWeapons | Self::Explosives | Self::Lockpick => ActorValue::Perception,
            Self::Medicine | Self::Repair | Self::Science => ActorValue::Intelligence,
            Self::MeleeWeapons => ActorValue::Strength,
            Self::Guns | Self::Sneak => ActorValue::Agility,
            Self::Survival | Self::Unarmed => ActorValue::Endurance,
        }
    }

    /// Returns the UI label for this skill.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Barter => "Barter",
            Self::EnergyWeapons => "Energy Weapons",
            Self::Explosives => "Explosives",
            Self::Lockpick => "Lockpick",
            Self::Medicine => "Medicine",
            Self::MeleeWeapons => "Melee Weapons",
            Self::Repair => "Repair",
            Self::Science => "Science",
            Self::Guns => "Guns",
            Self::Sneak => "Sneak",
            Self::Speech => "Speech",
            Self::Survival => "Survival",
            Self::Unarmed => "Unarmed",
        }
    }

    /// Returns the GMST editor ID naming this skill's base value.
    pub(super) const fn base_setting(self) -> &'static str {
        match self {
            Self::Barter => "fAVDSkillBarterBase",
            Self::EnergyWeapons => "fAVDSkillEnergyWeaponsBase",
            Self::Explosives => "fAVDSkillExplosivesBase",
            Self::Lockpick => "fAVDSkillLockpickBase",
            Self::Medicine => "fAVDSkillMedicineBase",
            Self::MeleeWeapons => "fAVDSkillMeleeWeaponsBase",
            Self::Repair => "fAVDSkillRepairBase",
            Self::Science => "fAVDSkillScienceBase",
            Self::Guns => "fAVDSkillSmallGunsBase",
            Self::Sneak => "fAVDSkillSneakBase",
            Self::Speech => "fAVDSkillSpeechBase",
            Self::Survival => "fAVDSkillSurvivalBase",
            Self::Unarmed => "fAVDSkillUnarmedBase",
        }
    }
}

/// Values of all thirteen derived starting skills.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SkillSheet {
    /// Barter skill value.
    pub barter: f32,

    /// Energy Weapons skill value.
    pub energy_weapons: f32,

    /// Explosives skill value.
    pub explosives: f32,

    /// Lockpick skill value.
    pub lockpick: f32,

    /// Medicine skill value.
    pub medicine: f32,

    /// Melee Weapons skill value.
    pub melee_weapons: f32,

    /// Repair skill value.
    pub repair: f32,

    /// Science skill value.
    pub science: f32,

    /// Guns skill value.
    pub guns: f32,

    /// Sneak skill value.
    pub sneak: f32,

    /// Speech skill value.
    pub speech: f32,

    /// Survival skill value.
    pub survival: f32,

    /// Unarmed skill value.
    pub unarmed: f32,
}

impl SkillSheet {
    /// Returns one skill value.
    #[must_use]
    pub const fn get(&self, skill: Skill) -> f32 {
        match skill {
            Skill::Barter => self.barter,
            Skill::EnergyWeapons => self.energy_weapons,
            Skill::Explosives => self.explosives,
            Skill::Lockpick => self.lockpick,
            Skill::Medicine => self.medicine,
            Skill::MeleeWeapons => self.melee_weapons,
            Skill::Repair => self.repair,
            Skill::Science => self.science,
            Skill::Guns => self.guns,
            Skill::Sneak => self.sneak,
            Skill::Speech => self.speech,
            Skill::Survival => self.survival,
            Skill::Unarmed => self.unarmed,
        }
    }
}
