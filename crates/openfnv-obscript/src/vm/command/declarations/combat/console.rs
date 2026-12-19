//! Blocked or non-runnable `combat` console declarations.

use crate::ObscriptCommand;

/// Blocked 'ToggleCombatStats' declaration for the combat subsystem. Toggle combat stats display.
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 260, name = "ToggleCombatStats", alias = "TCS", description = "Toggle combat stats display.", docs = "https://geckwiki.com/index.php?search=ToggleCombatStats", unimplemented, blocked = combat)]
struct ToggleCombatStats {}

/// Blocked 'PlayerSpellBook' declaration for the combat subsystem. Add all spells to player.
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 329, name = "PlayerSpellBook", alias = "psb", description = "Add all spells to player.", docs = "https://geckwiki.com/index.php?search=PlayerSpellBook", unimplemented, blocked = combat)]
struct PlayerSpellBook {}

/// Blocked 'DamageWeapon' declaration for the combat subsystem. Damage the equipped weapon.
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 395, name = "DamageWeapon", description = "Damage the equipped weapon.", docs = "https://geckwiki.com/index.php?search=DamageWeapon", owner, unimplemented, blocked = combat, parameters = [(2, 0, "Float")])]
struct DamageWeapon {}

/// Blocked 'GetWeaponHealth' declaration for the combat subsystem. Get equipped weapon health.
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 396, name = "GetWeaponHealth", description = "Get equipped weapon health.", docs = "https://geckwiki.com/index.php?search=GetWeaponHealth", owner, unimplemented, blocked = combat)]
struct GetWeaponHealth {}

/// Blocked 'PlayExplosion' declaration for the combat subsystem. Plays explosion seq in selected obj
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 398, name = "PlayExplosion", description = "Plays explosion seq in selected obj", docs = "https://geckwiki.com/index.php?search=PlayExplosion", unimplemented, blocked = combat)]
struct PlayExplosion {}

/// Blocked 'SetCombatActionCost' declaration for the combat subsystem. Sets the cost on a combat action
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 407, name = "SetCombatActionCost", alias = "scc", description = "Sets the cost on a combat action", docs = "https://geckwiki.com/index.php?search=SetCombatActionCost", unimplemented, blocked = combat, parameters = [(0, 0, "String"), (2, 1, "Float")])]
struct SetCombatActionCost {}

/// Blocked 'ToggleVATSLight' declaration for the combat subsystem. Toggle VATS Light
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 428, name = "ToggleVATSLight", alias = "TVL", description = "Toggle VATS Light", docs = "https://geckwiki.com/index.php?search=ToggleVATSLight", unimplemented, blocked = combat)]
struct ToggleVATSLight {}

/// Blocked 'PlayVATSCameras' declaration for the combat subsystem. Play this set of VATS cameras for the next VATS playback.
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 440, name = "PlayVATSCameras", alias = "pvc", description = "Play this set of VATS cameras for the next VATS playback.", docs = "https://geckwiki.com/index.php?search=PlayVATSCameras", unimplemented, blocked = combat, parameters = [(0, 0, "String")])]
struct PlayVATSCameras {}

/// Blocked 'EnableWeaponMod' declaration for the combat subsystem. Mods the current weapon with the slot
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 459, name = "EnableWeaponMod", description = "Mods the current weapon with the slot", docs = "https://geckwiki.com/index.php?search=EnableWeaponMod", owner, unimplemented, blocked = combat, parameters = [(21, 0, "Weapon"), (1, 1, "Mod Slot")])]
struct EnableWeaponMod {}

/// Blocked 'ToggleProjectileDebug' declaration for the combat subsystem. Show debug lines/shapes for projectiles.
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 460, name = "ToggleProjectileDebug", alias = "TP", description = "Show debug lines/shapes for projectiles.", docs = "https://geckwiki.com/index.php?search=ToggleProjectileDebug", unimplemented, blocked = combat)]
struct ToggleProjectileDebug {}
