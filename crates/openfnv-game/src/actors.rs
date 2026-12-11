//! The placed-actor handoff between the cell loader and combat.

use std::collections::BTreeMap;

use bevy::prelude::*;
use openfnv_formats::FormId;
use openfnv_formats::esm::Creature;
use serde::{Deserialize, Serialize};

/// A placed creature reference waiting for combat to attach its actor state.
#[derive(Debug, Clone, Component)]
pub(crate) struct ActorAnchor {
    /// The reference FormID.
    pub(crate) reference: FormId,

    /// The resolved creature base.
    pub(crate) creature: Creature,
}

/// Saved state for one placed actor.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ActorSnapshot {
    /// The reference FormID.
    pub reference: FormId,

    /// World position.
    pub position: Vec3,

    /// Yaw around world Y, in radians.
    pub yaw: f32,

    /// Remaining health.
    pub health: f32,

    /// Maximum health.
    pub max_health: f32,

    /// Whether the actor has died.
    pub dead: bool,
}

/// Saved actor states waiting for their actors to attach.
#[derive(Debug, Default, Resource)]
pub struct PendingActorStates {
    /// States keyed by reference FormID.
    pub states: BTreeMap<FormId, ActorSnapshot>,
}
