//! Non-runnable `combat` declarations (part 5).

use crate::ObscriptCommand;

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
