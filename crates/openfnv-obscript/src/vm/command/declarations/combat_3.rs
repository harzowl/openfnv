//! Non-runnable `combat` declarations (part 3).

use crate::ObscriptCommand;

/// Blocked 'GetCombatTarget' declaration for the combat subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x0e8, name = "GetCombatTarget", docs = "https://geckwiki.com/index.php/GetCombatTarget", owner, unimplemented, blocked = combat)]
struct GetCombatTarget {}

/// Blocked 'GetVatsTargetHeight' declaration for the combat subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x0eb, name = "GetVatsTargetHeight", docs = "https://geckwiki.com/index.php/GetVatsTargetHeight", unimplemented, blocked = combat)]
struct GetVatsTargetHeight {}

/// Blocked 'StopCombatAlarmOnActor' declaration for the combat subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x101, name = "StopCombatAlarmOnActor", alias = "SCAOnActor", docs = "https://geckwiki.com/index.php/StopCombatAlarmOnActor", owner, unimplemented, blocked = combat)]
struct StopCombatAlarmOnActor {}

/// Blocked 'IsInCombat' declaration for the combat subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x121, name = "IsInCombat", docs = "https://geckwiki.com/index.php/IsInCombat", owner, unimplemented, blocked = combat)]
struct IsInCombat {}

/// Blocked 'PlayMagicShaderVisuals' declaration for the combat subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x123, name = "PlayMagicShaderVisuals", alias = "PMS", docs = "https://geckwiki.com/index.php/PlayMagicShaderVisuals", owner, unimplemented, blocked = combat, parameters = [(36, 0, "Effect Shader ID"), (2, 1, "Time")])]
struct PlayMagicShaderVisuals {}

/// Blocked 'PlayMagicEffectVisuals' declaration for the combat subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x124, name = "PlayMagicEffectVisuals", alias = "PME", docs = "https://geckwiki.com/index.php/PlayMagicEffectVisuals", owner, unimplemented, blocked = combat, parameters = [(31, 0, "Magic Effect"), (2, 1, "Time")])]
struct PlayMagicEffectVisuals {}

/// Blocked 'StopMagicShaderVisuals' declaration for the combat subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x125, name = "StopMagicShaderVisuals", alias = "SMS", docs = "https://geckwiki.com/index.php/StopMagicShaderVisuals", owner, unimplemented, blocked = combat, parameters = [(36, 0, "Effect Shader ID")])]
struct StopMagicShaderVisuals {}

/// Blocked 'StopMagicEffectVisuals' declaration for the combat subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x126, name = "StopMagicEffectVisuals", alias = "SME", docs = "https://geckwiki.com/index.php/StopMagicEffectVisuals", owner, unimplemented, blocked = combat, parameters = [(31, 0, "Magic Effect")])]
struct StopMagicEffectVisuals {}

/// Blocked 'ResetFallDamageTimer' declaration for the combat subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x134, name = "ResetFallDamageTimer", docs = "https://geckwiki.com/index.php/ResetFallDamageTimer", owner, unimplemented, blocked = combat)]
struct ResetFallDamageTimer {}

/// Blocked 'IsActorAVictim' declaration for the combat subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x13a, name = "IsActorAVictim", docs = "https://geckwiki.com/index.php/IsActorAVictim", owner, unimplemented, blocked = combat)]
struct IsActorAVictim {}

/// Blocked 'Dispel' declaration for the combat subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x142, name = "Dispel", docs = "https://geckwiki.com/index.php/Dispel", owner, unimplemented, blocked = combat, parameters = [(11, 0, "Magic Item")])]
struct Dispel {}

/// Blocked 'DispelAllSpells' declaration for the combat subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x148, name = "DispelAllSpells", docs = "https://geckwiki.com/index.php/DispelAllSpells", owner, unimplemented, blocked = combat)]
struct DispelAllSpells {}

/// Blocked 'EssentialDeathReload' declaration for the combat subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x14d, name = "EssentialDeathReload", docs = "https://geckwiki.com/index.php/EssentialDeathReload", unimplemented, blocked = combat, parameters = [(0, 0, "String")])]
struct EssentialDeathReload {}

/// Blocked 'PreloadMagicEffect' declaration for the combat subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x163, name = "PreloadMagicEffect", docs = "https://geckwiki.com/index.php/PreloadMagicEffect", owner, unimplemented, blocked = combat, parameters = [(31, 0, "Magic Effect")])]
struct PreloadMagicEffect {}

/// Blocked 'DamageObject' declaration for the combat subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x16c, name = "DamageObject", alias = "do", docs = "https://geckwiki.com/index.php/DamageObject", owner, unimplemented, blocked = combat, parameters = [(2, 0, "Float")])]
struct DamageObject {}

/// Blocked 'GetHitLocation' declaration for the combat subsystem. What BGSBodyPart::LIMB_ENUM was hit. -1 = none, 0 = torso, ...
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x187, name = "GetHitLocation", description = "What BGSBodyPart::LIMB_ENUM was hit. -1 = none, 0 = torso, ...", docs = "https://geckwiki.com/index.php/GetHitLocation", owner, unimplemented, blocked = combat)]
struct GetHitLocation {}
