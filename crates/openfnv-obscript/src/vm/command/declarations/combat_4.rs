//! Non-runnable `combat` declarations (part 4).

use crate::ObscriptCommand;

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
