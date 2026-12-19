//! Blocked or non-runnable `combat` script declarations.

use crate::ObscriptCommand;

/// Blocked 'StartCombat' declaration for the combat subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x016, name = "StartCombat", docs = "https://geckwiki.com/index.php/StartCombat", owner, unimplemented, blocked = combat, parameters = [(6, 0, "Actor")])]
struct StartCombat {}

/// Blocked 'StopCombat' declaration for the combat subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x017, name = "StopCombat", docs = "https://geckwiki.com/index.php/StopCombat", owner, unimplemented, blocked = combat)]
struct StopCombat {}

/// Blocked 'AddSpell' declaration for the combat subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x01c, name = "AddSpell", docs = "https://geckwiki.com/index.php/AddSpell", owner, unimplemented, blocked = combat, parameters = [(7, 0, "Spell Item")])]
struct AddSpell {}

/// Blocked 'RemoveSpell' declaration for the combat subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x01d, name = "RemoveSpell", docs = "https://geckwiki.com/index.php/RemoveSpell", owner, unimplemented, blocked = combat, parameters = [(7, 0, "Spell Item")])]
struct RemoveSpell {}

/// Blocked 'Cast' declaration for the combat subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x01e, name = "Cast", docs = "https://geckwiki.com/index.php/Cast", owner, unimplemented, blocked = combat, parameters = [(11, 0, "Magic Item"), (4, 0, "ObjectReferenceID")])]
struct Cast {}

/// Blocked 'GetDisease' declaration for the combat subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x027, name = "GetDisease", docs = "https://geckwiki.com/index.php/GetDisease", owner, unimplemented, blocked = combat)]
struct GetDisease {}

/// Blocked 'GetVampire' declaration for the combat subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x028, name = "GetVampire", docs = "https://geckwiki.com/index.php/GetVampire", owner, unimplemented, blocked = combat)]
struct GetVampire {}

/// Blocked 'GetAttacked' declaration for the combat subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x03f, name = "GetAttacked", docs = "https://geckwiki.com/index.php/GetAttacked", owner, unimplemented, blocked = combat)]
struct GetAttacked {}

/// Blocked 'IsWeaponOut' declaration for the combat subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x065, name = "IsWeaponOut", docs = "https://geckwiki.com/index.php/IsWeaponOut", owner, unimplemented, blocked = combat)]
struct IsWeaponOut {}

/// Blocked 'GetKnockedState' declaration for the combat subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x06b, name = "GetKnockedState", docs = "https://geckwiki.com/index.php/GetKnockedState", owner, unimplemented, blocked = combat)]
struct GetKnockedState {}

/// Blocked 'GetWeaponAnimType' declaration for the combat subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x06c, name = "GetWeaponAnimType", docs = "https://geckwiki.com/index.php/GetWeaponAnimType", owner, unimplemented, blocked = combat)]
struct GetWeaponAnimType {}

/// Blocked 'IsWeaponSkillType' declaration for the combat subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x06d, name = "IsWeaponSkillType", docs = "https://geckwiki.com/index.php/IsWeaponSkillType", owner, unimplemented, blocked = combat, parameters = [(5, 0, "Actor Value")])]
struct IsWeaponSkillType {}

/// Blocked 'StartMisterSandMan' declaration for the combat subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x07c, name = "StartMisterSandMan", docs = "https://geckwiki.com/index.php/StartMisterSandMan", owner, unimplemented, blocked = combat, parameters = [(6, 0, "Actor")])]
struct StartMisterSandMan {}

/// Blocked 'StartCannibal' declaration for the combat subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x07e, name = "StartCannibal", docs = "https://geckwiki.com/index.php/StartCannibal", owner, unimplemented, blocked = combat, parameters = [(6, 0, "Actor")])]
struct StartCannibal {}

/// Blocked 'HasBeenEaten' declaration for the combat subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x07f, name = "HasBeenEaten", docs = "https://geckwiki.com/index.php/HasBeenEaten", owner, unimplemented, blocked = combat)]
struct HasBeenEaten {}

/// Blocked 'SetCombatStyle' declaration for the combat subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x0b1, name = "SetCombatStyle", alias = "setcs", docs = "https://geckwiki.com/index.php/SetCombatStyle", owner, unimplemented, blocked = combat, parameters = [(30, 1, "Combat Style")])]
struct SetCombatStyle {}

/// Blocked 'SelectPlayerSpell' declaration for the combat subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x0b3, name = "SelectPlayerSpell", alias = "spspell", docs = "https://geckwiki.com/index.php/SelectPlayerSpell", unimplemented, blocked = combat, parameters = [(7, 0, "Spell Item")])]
struct SelectPlayerSpell {}

/// Blocked 'HasMagicEffect' declaration for the combat subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x0d6, name = "HasMagicEffect", docs = "https://geckwiki.com/index.php/HasMagicEffect", owner, unimplemented, blocked = combat, parameters = [(31, 0, "Magic Effect")])]
struct HasMagicEffect {}

/// Blocked 'IsSpellTarget' declaration for the combat subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x0df, name = "IsSpellTarget", docs = "https://geckwiki.com/index.php/IsSpellTarget", owner, unimplemented, blocked = combat, parameters = [(11, 0, "Magic Item")])]
struct IsSpellTarget {}

/// Blocked 'GetVATSMode' declaration for the combat subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x0e0, name = "GetVATSMode", docs = "https://geckwiki.com/index.php/GetVATSMode", unimplemented, blocked = combat)]
struct GetVATSMode {}

/// Blocked 'GetSandman' declaration for the combat subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x0e2, name = "GetSandman", docs = "https://geckwiki.com/index.php/GetSandman", owner, unimplemented, blocked = combat)]
struct GetSandman {}

/// Blocked 'GetCannibal' declaration for the combat subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x0e3, name = "GetCannibal", docs = "https://geckwiki.com/index.php/GetCannibal", owner, unimplemented, blocked = combat)]
struct GetCannibal {}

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

/// Blocked 'IsLimbGone' declaration for the combat subsystem. Is BGSBodyPart::LIMB_ENUM been dismembered
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x18e, name = "IsLimbGone", description = "Is BGSBodyPart::LIMB_ENUM been dismembered", docs = "https://geckwiki.com/index.php/IsLimbGone", owner, unimplemented, blocked = combat, parameters = [(1, 0, "Integer"), (1, 1, "Integer")])]
struct IsLimbGone {}

/// Blocked 'IsWeaponInList' declaration for the combat subsystem. Is the current weapon in the form list
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x18f, name = "IsWeaponInList", description = "Is the current weapon in the form list", docs = "https://geckwiki.com/index.php/IsWeaponInList", owner, unimplemented, blocked = combat, parameters = [(37, 0, "Form List")])]
struct IsWeaponInList {}

/// Blocked 'GetVATSValue' declaration for the combat subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x198, name = "GetVATSValue", docs = "https://geckwiki.com/index.php/GetVATSValue", unimplemented, blocked = combat, parameters = [(1, 0, "Integer"), (1, 1, "Integer")])]
struct GetVATSValue {}

/// Blocked 'GetFactionCombatReaction' declaration for the combat subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x19b, name = "GetFactionCombatReaction", docs = "https://geckwiki.com/index.php/GetFactionCombatReaction", unimplemented, blocked = combat, parameters = [(17, 0, "Faction"), (17, 0, "Faction")])]
struct GetFactionCombatReaction {}

/// Blocked 'UseWeapon' declaration for the combat subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x19c, name = "UseWeapon", docs = "https://geckwiki.com/index.php/UseWeapon", owner, unimplemented, blocked = combat, parameters = [(21, 0, "Weapon"), (4, 0, "Location"), (4, 0, "Target"), (1, 0, "NumAttacks"), (1, 1, "CrouchToReload"), (1, 1, "HoldFire"), (1, 1, "AlwaysHit"), (1, 1, "DoNoDamage"), (4, 1, "TargetLocation")])]
struct UseWeapon {}

/// Blocked 'EvaluateSpellConditions' declaration for the combat subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x19d, name = "EvaluateSpellConditions", alias = "esc", docs = "https://geckwiki.com/index.php/EvaluateSpellConditions", owner, unimplemented, blocked = combat)]
struct EvaluateSpellConditions {}

/// Blocked 'GetPlantedExplosive' declaration for the combat subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x1ac, name = "GetPlantedExplosive", docs = "https://geckwiki.com/index.php/GetPlantedExplosive", owner, unimplemented, blocked = combat)]
struct GetPlantedExplosive {}

/// Blocked 'GetBroadcastState' declaration for the combat subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x1d4, name = "GetBroadcastState", docs = "https://geckwiki.com/index.php/GetBroadcastState", owner, unimplemented, blocked = combat)]
struct GetBroadcastState {}

/// Blocked 'SetBroadcastState' declaration for the combat subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x1d5, name = "SetBroadcastState", docs = "https://geckwiki.com/index.php/SetBroadcastState", owner, unimplemented, blocked = combat, parameters = [(1, 0, "Integer")])]
struct SetBroadcastState {}

/// Blocked 'CastImmediateOnSelf' declaration for the combat subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x1d9, name = "CastImmediateOnSelf", alias = "cios", docs = "https://geckwiki.com/index.php/CastImmediateOnSelf", owner, unimplemented, blocked = combat, parameters = [(11, 0, "Magic Item")])]
struct CastImmediateOnSelf {}

/// Blocked 'FireWeapon' declaration for the combat subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x1e2, name = "FireWeapon", docs = "https://geckwiki.com/index.php/FireWeapon", owner, unimplemented, blocked = combat, parameters = [(21, 0, "Weapon")])]
struct FireWeapon {}

/// Blocked 'GetConcussed' declaration for the combat subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x1e9, name = "GetConcussed", docs = "https://geckwiki.com/index.php/GetConcussed", owner, unimplemented, blocked = combat)]
struct GetConcussed {}

/// Blocked 'SetVATSTarget' declaration for the combat subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x1eb, name = "SetVATSTarget", docs = "https://geckwiki.com/index.php/SetVATSTarget", owner, unimplemented, blocked = combat, parameters = [(1, 0, "Integer")])]
struct SetVATSTarget {}

/// Blocked 'GetKillingBlowLimb' declaration for the combat subsystem. Which BGSBodyPart::LIMB_ENUM received the killing blow
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x1f0, name = "GetKillingBlowLimb", description = "Which BGSBodyPart::LIMB_ENUM received the killing blow", docs = "https://geckwiki.com/index.php/GetKillingBlowLimb", owner, unimplemented, blocked = combat)]
struct GetKillingBlowLimb {}

/// Blocked 'GetWeaponHealthPerc' declaration for the combat subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x1f4, name = "GetWeaponHealthPerc", docs = "https://geckwiki.com/index.php/GetWeaponHealthPerc", owner, unimplemented, blocked = combat)]
struct GetWeaponHealthPerc {}

/// Blocked 'SetWeaponHealthPerc' declaration for the combat subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x1f5, name = "SetWeaponHealthPerc", docs = "https://geckwiki.com/index.php/SetWeaponHealthPerc", owner, unimplemented, blocked = combat, parameters = [(2, 0, "Float")])]
struct SetWeaponHealthPerc {}

/// Blocked 'ModWeaponHealthPerc' declaration for the combat subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x1f6, name = "ModWeaponHealthPerc", docs = "https://geckwiki.com/index.php/ModWeaponHealthPerc", owner, unimplemented, blocked = combat, parameters = [(2, 0, "Float")])]
struct ModWeaponHealthPerc {}

/// Blocked 'GetRadiationLevel' declaration for the combat subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x1f7, name = "GetRadiationLevel", docs = "https://geckwiki.com/index.php/GetRadiationLevel", owner, unimplemented, blocked = combat)]
struct GetRadiationLevel {}

/// Blocked 'GetLastHitCritical' declaration for the combat subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x1fe, name = "GetLastHitCritical", docs = "https://geckwiki.com/index.php/GetLastHitCritical", owner, unimplemented, blocked = combat)]
struct GetLastHitCritical {}

/// Blocked 'IsCombatTarget' declaration for the combat subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x203, name = "IsCombatTarget", docs = "https://geckwiki.com/index.php/IsCombatTarget", owner, unimplemented, blocked = combat, parameters = [(6, 0, "Actor")])]
struct IsCombatTarget {}

/// Blocked 'TriggerScreenBlood' declaration for the combat subsystem. Trigger screen blood
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x205, name = "TriggerScreenBlood", alias = "tsb", description = "Trigger screen blood", docs = "https://geckwiki.com/index.php/TriggerScreenBlood", unimplemented, blocked = combat, parameters = [(1, 0, "Integer")])]
struct TriggerScreenBlood {}

/// Blocked 'GetVATSRightAreaFree' declaration for the combat subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x206, name = "GetVATSRightAreaFree", docs = "https://geckwiki.com/index.php/GetVATSRightAreaFree", owner, unimplemented, blocked = combat, parameters = [(4, 1, "TESObjectREFR")])]
struct GetVATSRightAreaFree {}

/// Blocked 'GetVATSLeftAreaFree' declaration for the combat subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x207, name = "GetVATSLeftAreaFree", docs = "https://geckwiki.com/index.php/GetVATSLeftAreaFree", owner, unimplemented, blocked = combat, parameters = [(4, 1, "TESObjectREFR")])]
struct GetVATSLeftAreaFree {}

/// Blocked 'GetVATSBackAreaFree' declaration for the combat subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x208, name = "GetVATSBackAreaFree", docs = "https://geckwiki.com/index.php/GetVATSBackAreaFree", owner, unimplemented, blocked = combat, parameters = [(4, 1, "TESObjectREFR")])]
struct GetVATSBackAreaFree {}

/// Blocked 'GetVATSFrontAreaFree' declaration for the combat subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x209, name = "GetVATSFrontAreaFree", docs = "https://geckwiki.com/index.php/GetVATSFrontAreaFree", owner, unimplemented, blocked = combat, parameters = [(4, 1, "TESObjectREFR")])]
struct GetVATSFrontAreaFree {}

/// Blocked 'GetVATSRightTargetVisible' declaration for the combat subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x20d, name = "GetVATSRightTargetVisible", docs = "https://geckwiki.com/index.php/GetVATSRightTargetVisible", owner, unimplemented, blocked = combat, parameters = [(4, 0, "TESObjectREFR")])]
struct GetVATSRightTargetVisible {}

/// Blocked 'GetVATSLeftTargetVisible' declaration for the combat subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x20e, name = "GetVATSLeftTargetVisible", docs = "https://geckwiki.com/index.php/GetVATSLeftTargetVisible", owner, unimplemented, blocked = combat, parameters = [(4, 0, "TESObjectREFR")])]
struct GetVATSLeftTargetVisible {}

/// Blocked 'GetVATSBackTargetVisible' declaration for the combat subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x20f, name = "GetVATSBackTargetVisible", docs = "https://geckwiki.com/index.php/GetVATSBackTargetVisible", owner, unimplemented, blocked = combat, parameters = [(4, 0, "TESObjectREFR")])]
struct GetVATSBackTargetVisible {}

/// Blocked 'GetVATSFrontTargetVisible' declaration for the combat subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x210, name = "GetVATSFrontTargetVisible", docs = "https://geckwiki.com/index.php/GetVATSFrontTargetVisible", owner, unimplemented, blocked = combat, parameters = [(4, 0, "TESObjectREFR")])]
struct GetVATSFrontTargetVisible {}

/// Blocked 'AttachAshPile' declaration for the combat subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x211, name = "AttachAshPile", docs = "https://geckwiki.com/index.php/AttachAshPile", owner, unimplemented, blocked = combat, parameters = [(1, 1, "Integer")])]
struct AttachAshPile {}

/// Blocked 'SetCriticalStage' declaration for the combat subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x212, name = "SetCriticalStage", docs = "https://geckwiki.com/index.php/SetCriticalStage", owner, unimplemented, blocked = combat, parameters = [(55, 0, "CriticalStage")])]
struct SetCriticalStage {}

/// Blocked 'IsInCriticalStage' declaration for the combat subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x213, name = "IsInCriticalStage", docs = "https://geckwiki.com/index.php/IsInCriticalStage", owner, unimplemented, blocked = combat, parameters = [(55, 0, "CriticalStage")])]
struct IsInCriticalStage {}

/// Blocked 'IsGoreDisabled' declaration for the combat subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x226, name = "IsGoreDisabled", docs = "https://geckwiki.com/index.php/IsGoreDisabled", unimplemented, blocked = combat)]
struct IsGoreDisabled {}

/// Blocked 'GetSpellUsageNum' declaration for the combat subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x22b, name = "GetSpellUsageNum", docs = "https://geckwiki.com/index.php/GetSpellUsageNum", owner, unimplemented, blocked = combat, parameters = [(11, 0, "Magic Item")])]
struct GetSpellUsageNum {}

/// Blocked 'DisableAllMines' declaration for the combat subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x22f, name = "DisableAllMines", docs = "https://geckwiki.com/index.php/DisableAllMines", unimplemented, blocked = combat)]
struct DisableAllMines {}

/// Blocked 'DetonatePlacedExplosives' declaration for the combat subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x24d, name = "DetonatePlacedExplosives", alias = "dpe", docs = "https://geckwiki.com/index.php/DetonatePlacedExplosives", owner, unimplemented, blocked = combat)]
struct DetonatePlacedExplosives {}

/// Blocked 'GetForceHitReaction' declaration for the combat subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x259, name = "GetForceHitReaction", docs = "https://geckwiki.com/index.php/GetForceHitReaction", unimplemented, blocked = combat)]
struct GetForceHitReaction {}

/// Blocked 'IsNoHumanGoreExe' declaration for the combat subsystem. Is this exe build with no gore
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x274, name = "IsNoHumanGoreExe", description = "Is this exe build with no gore", docs = "https://geckwiki.com/index.php/IsNoHumanGoreExe", unimplemented, blocked = combat)]
struct IsNoHumanGoreExe {}
