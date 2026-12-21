//! Lowercase actor-value script names and parsing.

use super::ActorValue;

impl ActorValue {
    /// Returns the lowercase script name used by console commands and completion.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Aggression => "aggression",
            Self::Confidence => "confidence",
            Self::Energy => "energy",
            Self::Responsibility => "responsibility",
            Self::Mood => "mood",
            Self::Strength => "strength",
            Self::Perception => "perception",
            Self::Endurance => "endurance",
            Self::Charisma => "charisma",
            Self::Intelligence => "intelligence",
            Self::Agility => "agility",
            Self::Luck => "luck",
            Self::ActionPoints => "actionpoints",
            Self::CarryWeight => "carryweight",
            Self::CritChance => "critchance",
            Self::HealRate => "healrate",
            Self::Health => "health",
            Self::MeleeDamage => "meleedamage",
            Self::DamageResist => "damageresist",
            Self::PoisonResist => "poisonresist",
            Self::RadResist => "radresist",
            Self::SpeedMult => "speedmult",
            Self::Fatigue => "fatigue",
            Self::Karma => "karma",
            Self::Xp => "xp",
            Self::PerceptionCondition => "perceptioncondition",
            Self::EnduranceCondition => "endurancecondition",
            Self::LeftAttackCondition => "leftattackcondition",
            Self::RightAttackCondition => "rightattackcondition",
            Self::LeftMobilityCondition => "leftmobilitycondition",
            Self::RightMobilityCondition => "rightmobilitycondition",
            Self::BrainCondition => "braincondition",
            Self::Barter => "barter",
            Self::BigGuns => "bigguns",
            Self::EnergyWeapons => "energyweapons",
            Self::Explosives => "explosives",
            Self::Lockpick => "lockpick",
            Self::Medicine => "medicine",
            Self::MeleeWeapons => "meleeweapons",
            Self::Repair => "repair",
            Self::Science => "science",
            Self::Guns => "guns",
            Self::Sneak => "sneak",
            Self::Speech => "speech",
            Self::Survival => "survival",
            Self::Unarmed => "unarmed",
            Self::InventoryWeight => "inventoryweight",
            Self::Paralysis => "paralysis",
            Self::Invisibility => "invisibility",
            Self::Chameleon => "chameleon",
            Self::NightEye => "nighteye",
            Self::Turbo => "turbo",
            Self::FireResist => "fireresist",
            Self::WaterBreathing => "waterbreathing",
            Self::RadiationRads => "radiationrads",
            Self::BloodyMess => "bloodymess",
            Self::UnarmedDamage => "unarmeddamage",
            Self::Assistance => "assistance",
            Self::ElectricResist => "electricresist",
            Self::FrostResist => "frostresist",
            Self::EnergyResist => "energyresist",
            Self::EmpResist => "empresist",
            Self::VariableOne => "variable01",
            Self::VariableTwo => "variable02",
            Self::VariableThree => "variable03",
            Self::VariableFour => "variable04",
            Self::VariableFive => "variable05",
            Self::VariableSix => "variable06",
            Self::VariableSeven => "variable07",
            Self::VariableEight => "variable08",
            Self::VariableNine => "variable09",
            Self::VariableTen => "variable10",
            Self::IgnoreCrippledLimbs => "ignorecrippledlimbs",
            Self::Dehydration => "dehydration",
            Self::Hunger => "hunger",
            Self::SleepDeprevation => "sleepdeprevation",
            Self::DamageThreshold => "damagethreshold",
        }
    }

    /// Returns every accepted actor-value label in completion order.
    #[must_use]
    pub fn labels() -> Vec<String> {
        Self::ALL
            .into_iter()
            .map(|value| value.label().to_string())
            .collect()
    }

    /// Parses a script-name label ignoring ASCII case.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|value| value.label().eq_ignore_ascii_case(text))
    }
}
