//! Non-runnable `unused` declarations (part 5).

use crate::ObscriptCommand;

/// Unused 'ShowLockpickMenuDebug' declaration outside gameplay parity.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x216, name = "ShowLockpickMenuDebug", alias = "slpmd", docs = "https://geckwiki.com/index.php/ShowLockpickMenuDebug", unimplemented, unused, parameters = [(1, 1, "Integer")])]
struct ShowLockpickMenuDebug {}

/// Unused 'PrintTrackedCells' declaration outside gameplay parity. Prints cell load and unload counts
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x27c, name = "PrintTrackedCells", description = "Prints cell load and unload counts", docs = "https://geckwiki.com/index.php/PrintTrackedCells", unimplemented, unused, parameters = [(1, 1, "Integer")])]
struct PrintTrackedCells {}

/// Unused 'ClearTrackedCells' declaration outside gameplay parity. Clears all cell tracking data
#[derive(Debug, ObscriptCommand)]
#[command(
    index = 0x27d,
    name = "ClearTrackedCells",
    description = "Clears all cell tracking data",
    docs = "https://geckwiki.com/index.php/ClearTrackedCells",
    unimplemented,
    unused
)]
struct ClearTrackedCells {}

/// Unused 'EnableCellTracking' declaration outside gameplay parity. Enables or disables cell tracking
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x27e, name = "EnableCellTracking", description = "Enables or disables cell tracking", docs = "https://geckwiki.com/index.php/EnableCellTracking", unimplemented, unused, parameters = [(1, 0, "Integer")])]
struct EnableCellTracking {}
