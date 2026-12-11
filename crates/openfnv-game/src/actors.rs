//! The placed-actor handoff between the cell loader and combat.

use bevy::prelude::*;
use openfnv_formats::FormId;
use openfnv_formats::esm::Creature;

/// A placed creature reference waiting for combat to attach its actor state.
#[derive(Debug, Clone, Component)]
pub(crate) struct ActorAnchor {
    /// The reference FormID.
    pub(crate) reference: FormId,

    /// The resolved creature base.
    pub(crate) creature: Creature,
}
