//! Non-runnable `ui` declarations (part 5).

use crate::ObscriptCommand;

/// Blocked 'ShowLoveTesterMenu' declaration for the ui subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x244, name = "ShowLoveTesterMenu", alias = "sltm", docs = "https://geckwiki.com/index.php/ShowLoveTesterMenu", unimplemented, blocked = ui)]
struct ShowLoveTesterMenu {}

/// Blocked 'ShowLoveTesterMenuParams' declaration for the ui subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x245, name = "ShowLoveTesterMenuParams", alias = "sltmp", docs = "https://geckwiki.com/index.php/ShowLoveTesterMenuParams", unimplemented, blocked = ui, parameters = [(1, 0, "Integer")])]
struct ShowLoveTesterMenuParams {}

/// Blocked 'ShowTraitSelectMenu' declaration for the ui subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x247, name = "ShowTraitSelectMenu", alias = "stsm", docs = "https://geckwiki.com/index.php/ShowTraitSelectMenu", unimplemented, blocked = ui)]
struct ShowTraitSelectMenu {}

/// Blocked 'ShowRecipeMenu' declaration for the ui subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x250, name = "ShowRecipeMenu", alias = "craft", docs = "https://geckwiki.com/index.php/ShowRecipeMenu", owner, unimplemented, blocked = ui, parameters = [(61, 1, "Form")])]
struct ShowRecipeMenu {}

/// Blocked 'ShowSlotMachineMenu' declaration for the ui subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x251, name = "ShowSlotMachineMenu", alias = "sslm", docs = "https://geckwiki.com/index.php/ShowSlotMachineMenu", unimplemented, blocked = ui)]
struct ShowSlotMachineMenu {}

/// Blocked 'ShowSlotMachineMenuParams' declaration for the ui subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x252, name = "ShowSlotMachineMenuParams", alias = "sslmp", docs = "https://geckwiki.com/index.php/ShowSlotMachineMenuParams", unimplemented, blocked = ui, parameters = [(63, 0, "Casino"), (1, 0, "Min Bet"), (1, 0, "Max Bet"), (1, 0, "Max Winnings")])]
struct ShowSlotMachineMenuParams {}

/// Blocked 'ShowBlackJackMenu' declaration for the ui subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x253, name = "ShowBlackJackMenu", alias = "sbjm", docs = "https://geckwiki.com/index.php/ShowBlackJackMenu", unimplemented, blocked = ui)]
struct ShowBlackJackMenu {}

/// Blocked 'ShowBlackJackMenuParams' declaration for the ui subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x254, name = "ShowBlackJackMenuParams", alias = "sbjmp", docs = "https://geckwiki.com/index.php/ShowBlackJackMenuParams", unimplemented, blocked = ui, parameters = [(63, 0, "Casino"), (1, 0, "Min Bet"), (1, 0, "Max Bet"), (1, 0, "Max Winnings")])]
struct ShowBlackJackMenuParams {}

/// Blocked 'ShowRouletteMenu' declaration for the ui subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x255, name = "ShowRouletteMenu", alias = "srm", docs = "https://geckwiki.com/index.php/ShowRouletteMenu", unimplemented, blocked = ui)]
struct ShowRouletteMenu {}

/// Blocked 'ShowRouletteMenuParams' declaration for the ui subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x256, name = "ShowRouletteMenuParams", alias = "srmp", docs = "https://geckwiki.com/index.php/ShowRouletteMenuParams", unimplemented, blocked = ui, parameters = [(63, 0, "Casino"), (1, 0, "Min Bet"), (1, 0, "Max Bet"), (1, 0, "Max Winnings")])]
struct ShowRouletteMenuParams {}

/// Blocked 'ShowCaravanMenu' declaration for the ui subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x25a, name = "ShowCaravanMenu", alias = "crvn", docs = "https://geckwiki.com/index.php/ShowCaravanMenu", owner, unimplemented, blocked = ui, parameters = [(68, 0, "Caravan Deck"), (1, 0, "AI TYPE"), (2, 0, "BET PERCENTAGE")])]
struct ShowCaravanMenu {}

/// Blocked 'AddCardToPlayer' declaration for the ui subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x25b, name = "AddCardToPlayer", alias = "addcard", docs = "https://geckwiki.com/index.php/AddCardToPlayer", owner, unimplemented, blocked = ui)]
struct AddCardToPlayer {}

/// Blocked 'GetCasinoWinningsLevel' declaration for the ui subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x25c, name = "GetCasinoWinningsLevel", docs = "https://geckwiki.com/index.php/GetCasinoWinningsLevel", unimplemented, blocked = ui, parameters = [(63, 0, "Casino")])]
struct GetCasinoWinningsLevel {}

/// Blocked 'SetCasinoWinningsLevel' declaration for the ui subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x25d, name = "SetCasinoWinningsLevel", docs = "https://geckwiki.com/index.php/SetCasinoWinningsLevel", unimplemented, blocked = ui, parameters = [(63, 0, "Casino"), (1, 0, "Winning Level")])]
struct SetCasinoWinningsLevel {}

/// Blocked 'SetCasinoCheatLevel' declaration for the ui subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x261, name = "SetCasinoCheatLevel", alias = "casinocheat", docs = "https://geckwiki.com/index.php/SetCasinoCheatLevel", unimplemented, blocked = ui, parameters = [(1, 0, "Integer")])]
struct SetCasinoCheatLevel {}

/// Blocked 'ShowTraitMenu' declaration for the ui subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x268, name = "ShowTraitMenu", alias = "traitmenu", docs = "https://geckwiki.com/index.php/ShowTraitMenu", unimplemented, blocked = ui)]
struct ShowTraitMenu {}
