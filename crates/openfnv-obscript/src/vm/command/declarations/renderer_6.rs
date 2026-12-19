//! Non-runnable `renderer` declarations (part 6).

use crate::ObscriptCommand;

/// Blocked 'PlayGroup' declaration for the renderer subsystem. IE: PlayGroup SEQNAME 1
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x013, name = "PlayGroup", description = "IE: PlayGroup SEQNAME 1", docs = "https://geckwiki.com/index.php/PlayGroup", owner, unimplemented, blocked = renderer, parameters = [(10, 0, "Animation Group"), (1, 0, "Flags")])]
struct PlayGroup {}

/// Blocked 'LoopGroup' declaration for the renderer subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x014, name = "LoopGroup", docs = "https://geckwiki.com/index.php/LoopGroup", owner, unimplemented, blocked = renderer, parameters = [(10, 0, "Animation Group"), (1, 0, "Integer"), (1, 0, "Flags")])]
struct LoopGroup {}

/// Blocked 'SkipAnim' declaration for the renderer subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x015, name = "SkipAnim", docs = "https://geckwiki.com/index.php/SkipAnim", owner, unimplemented, blocked = renderer)]
struct SkipAnim {}

/// Blocked 'IsTorchOut' declaration for the renderer subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x066, name = "IsTorchOut", docs = "https://geckwiki.com/index.php/IsTorchOut", owner, unimplemented, blocked = renderer)]
struct IsTorchOut {}

/// Blocked 'IsShieldOut' declaration for the renderer subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x067, name = "IsShieldOut", docs = "https://geckwiki.com/index.php/IsShieldOut", owner, unimplemented, blocked = renderer)]
struct IsShieldOut {}

/// Blocked 'IsFacingUp' declaration for the renderer subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x06a, name = "IsFacingUp", docs = "https://geckwiki.com/index.php/IsFacingUp", owner, unimplemented, blocked = renderer)]
struct IsFacingUp {}

/// Blocked 'GetWindSpeed' declaration for the renderer subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x093, name = "GetWindSpeed", docs = "https://geckwiki.com/index.php/GetWindSpeed", unimplemented, blocked = renderer)]
struct GetWindSpeed {}

/// Blocked 'CanHaveFlames' declaration for the renderer subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x099, name = "CanHaveFlames", docs = "https://geckwiki.com/index.php/CanHaveFlames", owner, unimplemented, blocked = renderer)]
struct CanHaveFlames {}

/// Blocked 'HasFlames' declaration for the renderer subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x09a, name = "HasFlames", docs = "https://geckwiki.com/index.php/HasFlames", owner, unimplemented, blocked = renderer)]
struct HasFlames {}

/// Blocked 'AddFlames' declaration for the renderer subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x09b, name = "AddFlames", docs = "https://geckwiki.com/index.php/AddFlames", owner, unimplemented, blocked = renderer)]
struct AddFlames {}

/// Blocked 'RemoveFlames' declaration for the renderer subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x09c, name = "RemoveFlames", docs = "https://geckwiki.com/index.php/RemoveFlames", owner, unimplemented, blocked = renderer)]
struct RemoveFlames {}

/// Blocked 'GetAnimAction' declaration for the renderer subsystem. Return the actors current anim action.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x0db, name = "GetAnimAction", description = "Return the actors current anim action.", docs = "https://geckwiki.com/index.php/GetAnimAction", owner, unimplemented, blocked = renderer)]
struct GetAnimAction {}

/// Blocked 'IsTimePassing' declaration for the renderer subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x109, name = "IsTimePassing", docs = "https://geckwiki.com/index.php/IsTimePassing", unimplemented, blocked = renderer)]
struct IsTimePassing {}

/// Blocked 'IsPleasant' declaration for the renderer subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x10a, name = "IsPleasant", docs = "https://geckwiki.com/index.php/IsPleasant", unimplemented, blocked = renderer)]
struct IsPleasant {}

/// Blocked 'IsCloudy' declaration for the renderer subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x10b, name = "IsCloudy", docs = "https://geckwiki.com/index.php/IsCloudy", unimplemented, blocked = renderer)]
struct IsCloudy {}

/// Blocked 'PlayBink' declaration for the renderer subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x114, name = "PlayBink", docs = "https://geckwiki.com/index.php/PlayBink", unimplemented, blocked = renderer, parameters = [(0, 0, "String"), (1, 1, "Integer"), (1, 1, "Integer"), (1, 1, "Integer"), (1, 1, "Integer")])]
struct PlayBink {}
