//! Actor-value enum, index order and skill ordering.

/// One actor value in the engine's fixed index order.
///
/// The enum discriminant is the compiled script operand index. `NPC_` and
/// `CREA` skill records use the fourteen skill variants in declaration order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(u8)]
pub enum ActorValue {
    /// Aggression AI attribute.
    Aggression,

    /// Confidence AI attribute.
    Confidence,

    /// Energy AI attribute.
    Energy,

    /// Responsibility AI attribute.
    Responsibility,

    /// Mood AI attribute.
    Mood,

    /// Strength SPECIAL attribute.
    Strength,

    /// Perception SPECIAL attribute.
    Perception,

    /// Endurance SPECIAL attribute.
    Endurance,

    /// Charisma SPECIAL attribute.
    Charisma,

    /// Intelligence SPECIAL attribute.
    Intelligence,

    /// Agility SPECIAL attribute.
    Agility,

    /// Luck SPECIAL attribute.
    Luck,

    /// Action points derived attribute.
    ActionPoints,

    /// Carry weight derived attribute.
    CarryWeight,

    /// Critical hit chance derived attribute.
    CritChance,

    /// Healing rate derived attribute.
    HealRate,

    /// Health derived attribute.
    Health,

    /// Melee damage derived attribute.
    MeleeDamage,

    /// Damage resistance.
    DamageResist,

    /// Poison resistance.
    PoisonResist,

    /// Radiation resistance.
    RadResist,

    /// Movement speed multiplier.
    SpeedMult,

    /// Fatigue derived attribute.
    Fatigue,

    /// Karma alignment value.
    Karma,

    /// Experience points.
    Xp,

    /// Perception condition limb value.
    PerceptionCondition,

    /// Endurance condition limb value.
    EnduranceCondition,

    /// Left attack condition limb value.
    LeftAttackCondition,

    /// Right attack condition limb value.
    RightAttackCondition,

    /// Left mobility condition limb value.
    LeftMobilityCondition,

    /// Right mobility condition limb value.
    RightMobilityCondition,

    /// Brain condition limb value.
    BrainCondition,

    /// Barter skill.
    Barter,

    /// Big guns skill retained by the index table.
    BigGuns,

    /// Energy weapons skill.
    EnergyWeapons,

    /// Explosives skill.
    Explosives,

    /// Lockpick skill.
    Lockpick,

    /// Medicine skill.
    Medicine,

    /// Melee weapons skill.
    MeleeWeapons,

    /// Repair skill.
    Repair,

    /// Science skill.
    Science,

    /// Guns skill.
    Guns,

    /// Sneak skill.
    Sneak,

    /// Speech skill.
    Speech,

    /// Survival skill.
    Survival,

    /// Unarmed skill.
    Unarmed,

    /// Sum of carried item weights used by encumbrance rules.
    InventoryWeight,

    /// Paralysis condition value.
    Paralysis,

    /// Visibility penalty applied by stealth and chameleon effects.
    Invisibility,

    /// Partial visibility modifier set by chameleon effects.
    Chameleon,

    /// Night-eye bonus value.
    NightEye,

    /// Action-point regeneration multiplier during turbo mode.
    Turbo,

    /// Fire resistance.
    FireResist,

    /// Whether the actor can breathe while submerged.
    WaterBreathing,

    /// Radiation exposure value.
    RadiationRads,

    /// Chance of triggering gory death effects.
    BloodyMess,

    /// Unarmed damage derived value.
    UnarmedDamage,

    /// Assistance AI attribute.
    Assistance,

    /// Electrical resistance.
    ElectricResist,

    /// Frost resistance.
    FrostResist,

    /// Energy resistance.
    EnergyResist,

    /// EMP resistance.
    EmpResist,

    /// Script-visible variable one.
    VariableOne,

    /// Script-visible variable two.
    VariableTwo,

    /// Script-visible variable three.
    VariableThree,

    /// Script-visible variable four.
    VariableFour,

    /// Script-visible variable five.
    VariableFive,

    /// Script-visible variable six.
    VariableSix,

    /// Script-visible variable seven.
    VariableSeven,

    /// Script-visible variable eight.
    VariableEight,

    /// Script-visible variable nine.
    VariableNine,

    /// Script-visible variable ten.
    VariableTen,

    /// Whether crippled limb conditions are ignored by movement checks.
    IgnoreCrippledLimbs,

    /// Hardcore dehydration stage.
    Dehydration,

    /// Hardcore hunger stage.
    Hunger,

    /// Hardcore sleep-deprivation stage, preserving the retail script spelling.
    SleepDeprevation,

    /// Flat damage reduction applied before health loss.
    DamageThreshold,
}

impl ActorValue {
    /// Every actor value in engine index order.
    pub const ALL: [Self; 77] = [
        Self::Aggression,
        Self::Confidence,
        Self::Energy,
        Self::Responsibility,
        Self::Mood,
        Self::Strength,
        Self::Perception,
        Self::Endurance,
        Self::Charisma,
        Self::Intelligence,
        Self::Agility,
        Self::Luck,
        Self::ActionPoints,
        Self::CarryWeight,
        Self::CritChance,
        Self::HealRate,
        Self::Health,
        Self::MeleeDamage,
        Self::DamageResist,
        Self::PoisonResist,
        Self::RadResist,
        Self::SpeedMult,
        Self::Fatigue,
        Self::Karma,
        Self::Xp,
        Self::PerceptionCondition,
        Self::EnduranceCondition,
        Self::LeftAttackCondition,
        Self::RightAttackCondition,
        Self::LeftMobilityCondition,
        Self::RightMobilityCondition,
        Self::BrainCondition,
        Self::Barter,
        Self::BigGuns,
        Self::EnergyWeapons,
        Self::Explosives,
        Self::Lockpick,
        Self::Medicine,
        Self::MeleeWeapons,
        Self::Repair,
        Self::Science,
        Self::Guns,
        Self::Sneak,
        Self::Speech,
        Self::Survival,
        Self::Unarmed,
        Self::InventoryWeight,
        Self::Paralysis,
        Self::Invisibility,
        Self::Chameleon,
        Self::NightEye,
        Self::Turbo,
        Self::FireResist,
        Self::WaterBreathing,
        Self::RadiationRads,
        Self::BloodyMess,
        Self::UnarmedDamage,
        Self::Assistance,
        Self::ElectricResist,
        Self::FrostResist,
        Self::EnergyResist,
        Self::EmpResist,
        Self::VariableOne,
        Self::VariableTwo,
        Self::VariableThree,
        Self::VariableFour,
        Self::VariableFive,
        Self::VariableSix,
        Self::VariableSeven,
        Self::VariableEight,
        Self::VariableNine,
        Self::VariableTen,
        Self::IgnoreCrippledLimbs,
        Self::Dehydration,
        Self::Hunger,
        Self::SleepDeprevation,
        Self::DamageThreshold,
    ];
}
