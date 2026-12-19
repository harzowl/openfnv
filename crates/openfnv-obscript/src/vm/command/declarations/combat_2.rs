//! Non-runnable `combat` declarations (part 2).

use crate::ObscriptCommand;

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
