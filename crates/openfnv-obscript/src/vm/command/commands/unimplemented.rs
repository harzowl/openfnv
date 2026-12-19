//! Declarations for commands whose implementation is blocked.

use crate::ObscriptCommand;

/// Advances animation playback; declared until the renderer owns animation state.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x15, name = "SkipAnim", owner, unimplemented)]
struct SkipAnim {}
