//! Non-runnable `physics` declarations (part 2).

use crate::ObscriptCommand;

/// Blocked 'IsWaterObject' declaration for the physics subsystem. Water condition used for drinking animation.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x130, name = "IsWaterObject", description = "Water condition used for drinking animation.", docs = "https://geckwiki.com/index.php/IsWaterObject", owner, unimplemented, blocked = physics)]
struct IsWaterObject {}

/// Blocked 'IsRidingHorse' declaration for the physics subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x147, name = "IsRidingHorse", docs = "https://geckwiki.com/index.php/IsRidingHorse", owner, unimplemented, blocked = physics)]
struct IsRidingHorse {}

/// Blocked 'IsInDangerousWater' declaration for the physics subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x14c, name = "IsInDangerousWater", docs = "https://geckwiki.com/index.php/IsInDangerousWater", owner, unimplemented, blocked = physics)]
struct IsInDangerousWater {}

/// Blocked 'IsPlayersLastRiddenHorse' declaration for the physics subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x153, name = "IsPlayersLastRiddenHorse", docs = "https://geckwiki.com/index.php/IsPlayersLastRiddenHorse", owner, unimplemented, blocked = physics)]
struct IsPlayersLastRiddenHorse {}

/// Blocked 'SetRigidBodyMass' declaration for the physics subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x156, name = "SetRigidBodyMass", docs = "https://geckwiki.com/index.php/SetRigidBodyMass", unimplemented, blocked = physics, parameters = [(2, 0, "Float")])]
struct SetRigidBodyMass {}

/// Blocked 'GetPlayerHasLastRiddenHorse' declaration for the physics subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x16a, name = "GetPlayerHasLastRiddenHorse", docs = "https://geckwiki.com/index.php/GetPlayerHasLastRiddenHorse", unimplemented, blocked = physics)]
struct GetPlayerHasLastRiddenHorse {}

/// Blocked 'PushActorAway' declaration for the physics subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x18a, name = "PushActorAway", docs = "https://geckwiki.com/index.php/PushActorAway", owner, unimplemented, blocked = physics, parameters = [(4, 0, "ObjectReferenceID"), (1, 0, "Integer")])]
struct PushActorAway {}

/// Blocked 'GetPlayerGrabbedRef' declaration for the physics subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x1cf, name = "GetPlayerGrabbedRef", docs = "https://geckwiki.com/index.php/GetPlayerGrabbedRef", unimplemented, blocked = physics)]
struct GetPlayerGrabbedRef {}

/// Blocked 'IsPlayerGrabbedRef' declaration for the physics subsystem.
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x1d0, name = "IsPlayerGrabbedRef", docs = "https://geckwiki.com/index.php/IsPlayerGrabbedRef", unimplemented, blocked = physics, parameters = [(4, 0, "TESObjectREFR")])]
struct IsPlayerGrabbedRef {}

/// Blocked 'SetRumble' declaration for the physics subsystem. Creates rumble in the controller (left motor) (right motor) (duration)
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x1fb, name = "SetRumble", description = "Creates rumble in the controller (left motor) (right motor) (duration)", docs = "https://geckwiki.com/index.php/SetRumble", unimplemented, blocked = physics, parameters = [(2, 0, "Float"), (2, 0, "Float"), (2, 0, "Float")])]
struct SetRumble {}

/// Blocked 'PlaceAtReticle' declaration for the physics subsystem. Put an object at the reticle location
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x263, name = "PlaceAtReticle", description = "Put an object at the reticle location", docs = "https://geckwiki.com/index.php/PlaceAtReticle", unimplemented, blocked = physics, parameters = [(21, 0, "ObjectID"), (1, 1, "Count"), (2, 1, "MinDistance"), (2, 1, "MaxDistance")])]
struct PlaceAtReticle {}

/// Blocked 'ObjectUnderReticle' declaration for the physics subsystem. return the object under the reticle
#[derive(Debug, ObscriptCommand)]
#[command(index = 0x265, name = "ObjectUnderReticle", description = "return the object under the reticle", docs = "https://geckwiki.com/index.php/ObjectUnderReticle", unimplemented, blocked = physics, parameters = [(2, 1, "MinDistance"), (2, 1, "MaxDistance")])]
struct ObjectUnderReticle {}
