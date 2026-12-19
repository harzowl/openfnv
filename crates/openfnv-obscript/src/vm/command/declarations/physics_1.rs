//! Non-runnable `physics` declarations (part 1).

use crate::ObscriptCommand;

/// Blocked 'ToggleCharControllerShape' declaration for the physics subsystem. Toggle char controller shape type.
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 355, name = "ToggleCharControllerShape", alias = "TCCS", description = "Toggle char controller shape type.", docs = "https://geckwiki.com/index.php?search=ToggleCharControllerShape", unimplemented, blocked = physics)]
struct ToggleCharControllerShape {}

/// Blocked 'ToggleFlyCam' declaration for the physics subsystem. Toggles the Free Fly camera (UFO cam).
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 374, name = "ToggleFlyCam", alias = "tfc", description = "Toggles the Free Fly camera (UFO cam).", docs = "https://geckwiki.com/index.php?search=ToggleFlyCam", unimplemented, blocked = physics, parameters = [(1, 1, "Integer")])]
struct ToggleFlyCam {}

/// Blocked 'ToggleFootIK' declaration for the physics subsystem. Toggles Foot IK system
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 404, name = "ToggleFootIK", alias = "tfik", description = "Toggles Foot IK system", docs = "https://geckwiki.com/index.php?search=ToggleFootIK", unimplemented, blocked = physics)]
struct ToggleFootIK {}

/// Blocked 'SetVel' declaration for the physics subsystem. Sets Velocity on a reference
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 405, name = "SetVel", description = "Sets Velocity on a reference", docs = "https://geckwiki.com/index.php?search=SetVel", owner, unimplemented, blocked = physics, parameters = [(8, 0, "Axis"), (2, 0, "Float")])]
struct SetVel {}

/// Blocked 'SetUFOCamSpeedMult' declaration for the physics subsystem. Set speed mult for UFO cam.
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 416, name = "SetUFOCamSpeedMult", alias = "sucsm", description = "Set speed mult for UFO cam.", docs = "https://geckwiki.com/index.php?search=SetUFOCamSpeedMult", unimplemented, blocked = physics, parameters = [(2, 0, "Float")])]
struct SetUFOCamSpeedMult {}

/// Blocked 'ToggleGrabIK' declaration for the physics subsystem. Toggles Grab IK system
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 422, name = "ToggleGrabIK", alias = "tgik", description = "Toggles Grab IK system", docs = "https://geckwiki.com/index.php?search=ToggleGrabIK", unimplemented, blocked = physics)]
struct ToggleGrabIK {}

/// Blocked 'ToggleLookIK' declaration for the physics subsystem. Toggles Look IK system
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 423, name = "ToggleLookIK", alias = "tlik", description = "Toggles Look IK system", docs = "https://geckwiki.com/index.php?search=ToggleLookIK", unimplemented, blocked = physics)]
struct ToggleLookIK {}

/// Blocked 'ToggleRagdollAnim' declaration for the physics subsystem. Toggles Ragdoll Anim system
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 424, name = "ToggleRagdollAnim", alias = "tra", description = "Toggles Ragdoll Anim system", docs = "https://geckwiki.com/index.php?search=ToggleRagdollAnim", unimplemented, blocked = physics)]
struct ToggleRagdollAnim {}

/// Blocked 'ToggleActorMover' declaration for the physics subsystem. Toggles actor movement through pathing system
#[derive(Debug, ObscriptCommand)]
#[command(console, opcode = 442, name = "ToggleActorMover", alias = "tam", description = "Toggles actor movement through pathing system", docs = "https://geckwiki.com/index.php?search=ToggleActorMover", unimplemented, blocked = physics)]
struct ToggleActorMover {}

/// Blocked 'IsMoving' declaration for the physics subsystem. Is the actor moving?
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x019, name = "IsMoving", description = "Is the actor moving?", docs = "https://geckwiki.com/index.php/IsMoving", owner, unimplemented, blocked = physics)]
struct IsMoving {}

/// Blocked 'IsTurning' declaration for the physics subsystem. Is the actor turning?
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x01a, name = "IsTurning", description = "Is the actor turning?", docs = "https://geckwiki.com/index.php/IsTurning", owner, unimplemented, blocked = physics)]
struct IsTurning {}

/// Blocked 'GetLineOfSight' declaration for the physics subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x01b, name = "GetLineOfSight", alias = "GetLOS", docs = "https://geckwiki.com/index.php/GetLineOfSight", owner, unimplemented, blocked = physics, parameters = [(4, 0, "ObjectReferenceID")])]
struct GetLineOfSight {}

/// Blocked 'GetWalkSpeed' declaration for the physics subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x08e, name = "GetWalkSpeed", alias = "GetWalk", docs = "https://geckwiki.com/index.php/GetWalkSpeed", owner, unimplemented, blocked = physics)]
struct GetWalkSpeed {}

/// Blocked 'SetSize' declaration for the physics subsystem. Shrink/Grow an actor. [player.shrink 0.0 or radius]
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x0a4, name = "SetSize", alias = "CSize", description = "Shrink/Grow an actor. [player.shrink 0.0 or radius]", docs = "https://geckwiki.com/index.php/SetSize", owner, unimplemented, blocked = physics, parameters = [(2, 0, "Float")])]
struct SetSize {}

/// Blocked 'IsSwimming' declaration for the physics subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x0b9, name = "IsSwimming", docs = "https://geckwiki.com/index.php/IsSwimming", owner, unimplemented, blocked = physics)]
struct IsSwimming {}

/// Blocked 'IsRunning' declaration for the physics subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x11f, name = "IsRunning", docs = "https://geckwiki.com/index.php/IsRunning", owner, unimplemented, blocked = physics)]
struct IsRunning {}
